//! Authentication-record retention.
//!
//! The gateway keeps just enough identity history to complete a sign-in and to
//! show a live session. Older rows are deleted on a fixed schedule: login
//! requests and login tokens for one day past their use, sessions for one day
//! past expiry or revocation, and never-verified users after thirty days when
//! no live session or login token refers to them.
//!
//! The cutoff is an explicit RFC 3339 instant, so a test needs no sleep and the
//! background task reads the clock once per sweep. The sweep only deletes rows
//! the gateway owns; it never touches a profile, a run, or an artifact.

use std::sync::Arc;
use std::time::Duration;

use quantrule_runtime::Shutdown;

use super::store::{AuthStore, AuthStoreError, AuthSweep};
use super::{now_seconds, shifted};

/// How long a login request is kept past its window.
pub const REQUEST_RETENTION_SECONDS: i64 = 24 * 60 * 60;
/// How long an expired or consumed login token is kept.
pub const TOKEN_RETENTION_SECONDS: i64 = 24 * 60 * 60;
/// How long an expired or revoked session is kept.
pub const SESSION_RETENTION_SECONDS: i64 = 24 * 60 * 60;
/// How long a never-verified account is kept before it is removed.
pub const UNVERIFIED_USER_RETENTION_SECONDS: i64 = 30 * 24 * 60 * 60;
/// How long a result-email log row is kept.
///
/// The log only deduplicates a send and bounds the per-hour rate, so one day
/// past the longest rate window is enough history.
pub const EMAIL_LOG_RETENTION_SECONDS: i64 = 24 * 60 * 60;
/// The interval between retention sweeps.
pub const SWEEP_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// The four cutoffs one sweep applies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cutoffs {
    /// Requests recorded before this instant are removed.
    pub requests_before: String,
    /// Tokens expired or consumed before this instant are removed.
    pub tokens_before: String,
    /// Sessions expired or revoked before this instant are removed.
    pub sessions_before: String,
    /// Never-verified users created before this instant are removed.
    pub users_before: String,
    /// Result-email log rows created before this instant are removed.
    pub emails_before: String,
}

/// Build the cutoffs for one sweep.
#[must_use]
pub fn cutoffs(now: u64) -> Cutoffs {
    Cutoffs {
        requests_before: shifted(now, -REQUEST_RETENTION_SECONDS),
        tokens_before: shifted(now, -TOKEN_RETENTION_SECONDS),
        sessions_before: shifted(now, -SESSION_RETENTION_SECONDS),
        users_before: shifted(now, -UNVERIFIED_USER_RETENTION_SECONDS),
        emails_before: shifted(now, -EMAIL_LOG_RETENTION_SECONDS),
    }
}

/// Delete the rows older than the policy cutoffs.
///
/// # Errors
///
/// Returns [`AuthStoreError`] when the store refuses a statement.
pub async fn run(store: &dyn AuthStore, now: u64) -> Result<AuthSweep, AuthStoreError> {
    let cutoffs = cutoffs(now);
    store
        .sweep_expired(
            &cutoffs.requests_before,
            &cutoffs.tokens_before,
            &cutoffs.sessions_before,
            &cutoffs.users_before,
            &cutoffs.emails_before,
        )
        .await
}

/// Sweep now, then every [`SWEEP_INTERVAL`] until shutdown.
///
/// The first tick is immediate, so a restart still performs a startup pass. A
/// clock read failure is logged and skipped; it never stops the task.
pub async fn sweep(store: Arc<dyn AuthStore>, mut shutdown: Shutdown) {
    let mut interval = tokio::time::interval(SWEEP_INTERVAL);
    loop {
        tokio::select! {
            biased;
            () = shutdown.wait() => return,
            _ = interval.tick() => {}
        }
        let now = match now_seconds() {
            Ok(now) => now,
            Err(error) => {
                tracing::warn!(%error, "auth retention could not read the clock");
                continue;
            }
        };
        match run(store.as_ref(), now).await {
            Ok(report) => {
                if report != AuthSweep::default() {
                    tracing::info!(
                        login_requests = report.login_requests,
                        login_tokens = report.login_tokens,
                        sessions = report.sessions,
                        users = report.users,
                        emails = report.emails,
                        "expired authentication records removed"
                    );
                }
            }
            Err(error) => {
                tracing::warn!(%error, "auth retention did not finish");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SWEEP_INTERVAL, cutoffs, run};
    use crate::auth::model::{LoginRecord, SessionRecord, UserRecord};
    use crate::auth::store::{AuthStore, MemoryAuthStore};
    use quantrule_api::SessionKind;
    use std::time::Duration;

    fn user(id: &str, created_at: &str, verified: bool) -> UserRecord {
        UserRecord {
            user_id: id.to_owned(),
            email: format!("{id}@example.test"),
            status: "active".to_owned(),
            created_at: created_at.to_owned(),
            email_verified_at: verified.then(|| created_at.to_owned()),
        }
    }

    fn login(
        id: &str,
        user_id: Option<&str>,
        expires_at: &str,
        consumed_at: Option<&str>,
    ) -> LoginRecord {
        LoginRecord {
            login_id: id.to_owned(),
            email: "old@example.test".to_owned(),
            user_id: user_id.map(str::to_owned),
            link_hash: format!("link-{id}"),
            code_hash: format!("code-{id}"),
            purpose: "login".to_owned(),
            created_at: "2020-01-01T00:00:00Z".to_owned(),
            expires_at: expires_at.to_owned(),
            consumed_at: consumed_at.map(str::to_owned),
            attempts: 0,
        }
    }

    fn session(
        id: &str,
        user_id: &str,
        expires_at: &str,
        revoked_at: Option<&str>,
    ) -> SessionRecord {
        SessionRecord {
            session_id: id.to_owned(),
            user_id: user_id.to_owned(),
            token_hash: format!("hash-{id}"),
            kind: SessionKind::Browser,
            label: None,
            created_at: "2020-01-01T00:00:00Z".to_owned(),
            last_used_at: None,
            expires_at: expires_at.to_owned(),
            revoked_at: revoked_at.map(str::to_owned),
        }
    }

    #[test]
    fn the_email_log_cutoff_is_one_day() {
        let cutoffs = super::cutoffs(1_700_000_000);
        assert_eq!(
            cutoffs.emails_before,
            super::shifted(1_700_000_000, -super::EMAIL_LOG_RETENTION_SECONDS)
        );
    }

    #[tokio::test]
    async fn one_sweep_removes_only_rows_older_than_the_policy() {
        let store = MemoryAuthStore::default();
        store
            .create_user(user("old", "1970-01-01T00:00:00Z", false))
            .await
            .expect("old user");
        store
            .create_user(user("fresh", "2030-01-01T00:00:00Z", false))
            .await
            .expect("fresh user");
        store
            .record_request("old@example.test", "1970-01-02T00:00:00Z")
            .await
            .expect("old request");
        store
            .record_request("fresh@example.test", "2030-01-02T00:00:00Z")
            .await
            .expect("fresh request");
        store
            .create_login(login(
                "old",
                Some("old"),
                "1970-01-02T00:00:00Z",
                Some("1970-01-02T00:00:00Z"),
            ))
            .await
            .expect("old token");
        store
            .create_login(login("fresh", None, "2030-01-02T00:00:00Z", None))
            .await
            .expect("fresh token");
        store
            .create_session(session("old-session", "old", "1970-01-02T00:00:00Z", None))
            .await
            .expect("old session");
        store
            .create_session(session(
                "fresh-session",
                "fresh",
                "2030-01-02T00:00:00Z",
                None,
            ))
            .await
            .expect("fresh session");

        let now = 1_700_000_000_u64;
        let report = run(&store, now).await.expect("the sweep");
        assert_eq!(report.login_requests, 1);
        assert_eq!(report.login_tokens, 1);
        assert_eq!(report.sessions, 1);
        assert_eq!(report.users, 1);
        assert_eq!(report.emails, 0);
        assert!(store.find_user_by_id("old").await.unwrap().is_none());
        assert!(store.find_user_by_id("fresh").await.unwrap().is_some());

        // The second sweep has nothing left to remove.
        let report = run(&store, now).await.expect("the second sweep");
        assert_eq!(report, crate::auth::store::AuthSweep::default());
        assert_eq!(
            store
                .count_all_requests_since("1970-01-01T00:00:00Z")
                .await
                .unwrap(),
            1
        );
        let _ = cutoffs(now);
        assert_eq!(SWEEP_INTERVAL, Duration::from_secs(60 * 60));
    }
}
