//! Account storage behind one trait.
//!
//! The gateway binary supplies the Postgres store. Tests and a local probe use
//! the memory store. A route never names a database type, so the same handlers
//! exercise both implementations.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use quantrule_api::{NotificationPreferences, SessionKind};
use quantrule_runtime::adapters::BoxFuture;

use super::model::{LoginGrant, LoginRecord, SessionGrant, SessionRecord, UserRecord};

/// Why an account store operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthStoreError(pub String);

impl std::fmt::Display for AuthStoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for AuthStoreError {}

/// Where users, sessions, login tokens, and preferences live.
pub trait AuthStore: Send + Sync {
    /// Find one user by normalized email.
    fn find_user_by_email(
        &self,
        email: &str,
    ) -> BoxFuture<Result<Option<UserRecord>, AuthStoreError>>;

    /// Find one user by id.
    fn find_user_by_id(
        &self,
        user_id: &str,
    ) -> BoxFuture<Result<Option<UserRecord>, AuthStoreError>>;

    /// Insert a user. A duplicate email is a store error, not a second row.
    fn create_user(&self, user: UserRecord) -> BoxFuture<Result<(), AuthStoreError>>;

    /// Mark the email verified.
    fn verify_user(
        &self,
        user_id: &str,
        verified_at: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>>;

    /// Insert one login row.
    fn create_login(&self, login: LoginRecord) -> BoxFuture<Result<(), AuthStoreError>>;

    /// Consume one link or code. A wrong code increments the latest live row
    /// for `email`; the fifth failed attempt consumes it so a short-code probe
    /// cannot continue.
    fn consume_login(
        &self,
        email: Option<&str>,
        link_hash: Option<&str>,
        code_hash: Option<&str>,
        now: &str,
    ) -> BoxFuture<Result<Option<LoginGrant>, AuthStoreError>>;

    /// Count sign-in requests for one email since an RFC 3339 instant.
    fn count_requests_since(
        &self,
        email: &str,
        since: &str,
    ) -> BoxFuture<Result<u64, AuthStoreError>>;

    /// Count every sign-in request since an RFC 3339 instant.
    fn count_all_requests_since(&self, since: &str) -> BoxFuture<Result<u64, AuthStoreError>>;

    /// Record one sign-in request.
    fn record_request(&self, email: &str, at: &str) -> BoxFuture<Result<(), AuthStoreError>>;

    /// Insert one session.
    fn create_session(&self, session: SessionRecord) -> BoxFuture<Result<(), AuthStoreError>>;

    /// Resolve a raw token hash to a live session and an active user.
    fn session_for_token(
        &self,
        token_hash: &str,
        now: &str,
    ) -> BoxFuture<Result<Option<SessionGrant>, AuthStoreError>>;

    /// List a user's sessions, newest first.
    fn list_sessions(&self, user_id: &str)
    -> BoxFuture<Result<Vec<SessionRecord>, AuthStoreError>>;

    /// Revoke one session owned by the user.
    fn revoke_session(
        &self,
        session_id: &str,
        user_id: &str,
        now: &str,
    ) -> BoxFuture<Result<bool, AuthStoreError>>;

    /// Read one user's notification preferences.
    fn preferences(
        &self,
        user_id: &str,
    ) -> BoxFuture<Result<NotificationPreferences, AuthStoreError>>;

    /// Claim one result-email key. A failed row may be claimed again up to the
    /// fifth send; a sent row returns false. A pending row is in flight unless
    /// its claim is older than `stale_before`, in which case the previous
    /// consumer crashed and the delivery may be reclaimed.
    fn claim_email(
        &self,
        email_id: &str,
        user_id: &str,
        kind: &str,
        subject_id: &str,
        now: &str,
        stale_before: &str,
    ) -> BoxFuture<Result<bool, AuthStoreError>>;

    /// Count this user's email-log rows of one kind created at or after
    /// `since`, optionally excluding one subject.
    fn count_recent_emails(
        &self,
        user_id: &str,
        kind: &str,
        since: &str,
        exclude_subject: Option<&str>,
    ) -> BoxFuture<Result<u64, AuthStoreError>>;

    /// Record the final send outcome for one claimed email.
    fn finish_email(
        &self,
        email_id: &str,
        status: &str,
        error: Option<&str>,
        now: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>>;

    /// Replace one user's notification preferences.
    fn set_preferences(
        &self,
        user_id: &str,
        preferences: NotificationPreferences,
        now: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>>;
}

#[derive(Debug, Default)]
struct MemoryInner {
    users_by_email: BTreeMap<String, UserRecord>,
    users_by_id: BTreeMap<String, UserRecord>,
    logins: BTreeMap<String, LoginRecord>,
    sessions: BTreeMap<String, SessionRecord>,
    requests: Vec<(String, String)>,
    preferences: BTreeMap<String, NotificationPreferences>,
    claimed_emails: BTreeMap<String, MemoryEmail>,
}

#[derive(Debug, Clone)]
struct MemoryEmail {
    email_id: String,
    status: String,
    attempts: u32,
    claimed_at: Option<String>,
    created_at: String,
}

/// An in-memory account store for tests and a local probe.
#[derive(Debug, Clone, Default)]
pub struct MemoryAuthStore {
    inner: Arc<Mutex<MemoryInner>>,
}

impl MemoryAuthStore {
    fn lock(&self) -> Result<std::sync::MutexGuard<'_, MemoryInner>, AuthStoreError> {
        self.inner
            .lock()
            .map_err(|_| AuthStoreError("the account store lock is poisoned".to_owned()))
    }
}

impl AuthStore for MemoryAuthStore {
    fn find_user_by_email(
        &self,
        email: &str,
    ) -> BoxFuture<Result<Option<UserRecord>, AuthStoreError>> {
        let email = email.to_owned();
        let store = self.clone();
        Box::pin(async move { Ok(store.lock()?.users_by_email.get(&email).cloned()) })
    }

    fn find_user_by_id(
        &self,
        user_id: &str,
    ) -> BoxFuture<Result<Option<UserRecord>, AuthStoreError>> {
        let user_id = user_id.to_owned();
        let store = self.clone();
        Box::pin(async move { Ok(store.lock()?.users_by_id.get(&user_id).cloned()) })
    }

    fn create_user(&self, user: UserRecord) -> BoxFuture<Result<(), AuthStoreError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            if inner.users_by_email.contains_key(&user.email) {
                return Err(AuthStoreError("the email already exists".to_owned()));
            }
            inner
                .users_by_email
                .insert(user.email.clone(), user.clone());
            inner.users_by_id.insert(user.user_id.clone(), user);
            Ok(())
        })
    }

    fn verify_user(
        &self,
        user_id: &str,
        verified_at: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>> {
        let user_id = user_id.to_owned();
        let verified_at = verified_at.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            let user = inner
                .users_by_id
                .get_mut(&user_id)
                .ok_or_else(|| AuthStoreError("the user is unknown".to_owned()))?;
            if user.email_verified_at.is_none() {
                user.email_verified_at = Some(verified_at);
            }
            let updated = user.clone();
            inner.users_by_email.insert(updated.email.clone(), updated);
            Ok(())
        })
    }

    fn create_login(&self, login: LoginRecord) -> BoxFuture<Result<(), AuthStoreError>> {
        let store = self.clone();
        Box::pin(async move {
            store.lock()?.logins.insert(login.login_id.clone(), login);
            Ok(())
        })
    }

    fn consume_login(
        &self,
        email: Option<&str>,
        link_hash: Option<&str>,
        code_hash: Option<&str>,
        now: &str,
    ) -> BoxFuture<Result<Option<LoginGrant>, AuthStoreError>> {
        let email = email.map(str::to_owned);
        let link_hash = link_hash.map(str::to_owned);
        let code_hash = code_hash.map(str::to_owned);
        let now = now.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            // A link token is high entropy and identifies one row by itself.
            // A short code is not, so it is looked up under the address the
            // request named and every wrong guess is counted.
            let selected = if let Some(hash) = link_hash.as_deref() {
                inner
                    .logins
                    .iter()
                    .find(|(_, login)| login.link_hash == hash)
                    .map(|(id, login)| (id.clone(), login.clone()))
            } else if let Some(hash) = code_hash.as_deref() {
                let candidate = match email.as_deref() {
                    Some(email) => inner
                        .logins
                        .iter()
                        .filter(|(_, login)| login.email == email && login.is_live(&now))
                        .max_by(|(_, left), (_, right)| left.created_at.cmp(&right.created_at))
                        .map(|(id, login)| (id.clone(), login.clone())),
                    None => inner
                        .logins
                        .iter()
                        .find(|(_, login)| login.code_hash == hash && login.is_live(&now))
                        .map(|(id, login)| (id.clone(), login.clone())),
                };
                let Some((id, mut login)) = candidate else {
                    return Ok(None);
                };
                let matches = login.code_hash == hash;
                login.attempts = login.attempts.saturating_add(1);
                if matches && login.attempts <= 5 {
                    login.consumed_at = Some(now.clone());
                    let grant = LoginGrant {
                        login_id: id.clone(),
                        email: login.email.clone(),
                        user_id: login.user_id.clone(),
                    };
                    inner.logins.insert(id, login);
                    return Ok(Some(grant));
                }
                if login.attempts >= 5 {
                    login.consumed_at = Some(now.clone());
                }
                inner.logins.insert(id, login);
                return Ok(None);
            } else {
                None
            };
            let Some((login_id, mut login)) = selected else {
                return Ok(None);
            };
            if !login.is_live(&now) {
                return Ok(None);
            }
            login.consumed_at = Some(now.clone());
            let grant = LoginGrant {
                login_id: login_id.clone(),
                email: login.email.clone(),
                user_id: login.user_id.clone(),
            };
            inner.logins.insert(login_id, login);
            Ok(Some(grant))
        })
    }

    fn count_requests_since(
        &self,
        email: &str,
        since: &str,
    ) -> BoxFuture<Result<u64, AuthStoreError>> {
        let email = email.to_owned();
        let since = since.to_owned();
        let store = self.clone();
        Box::pin(async move {
            Ok(u64::try_from(
                store
                    .lock()?
                    .requests
                    .iter()
                    .filter(|(requested, at)| requested == &email && at.as_str() >= since.as_str())
                    .count(),
            )
            .unwrap_or(u64::MAX))
        })
    }

    fn count_all_requests_since(&self, since: &str) -> BoxFuture<Result<u64, AuthStoreError>> {
        let since = since.to_owned();
        let store = self.clone();
        Box::pin(async move {
            Ok(u64::try_from(
                store
                    .lock()?
                    .requests
                    .iter()
                    .filter(|(_, at)| at.as_str() >= since.as_str())
                    .count(),
            )
            .unwrap_or(u64::MAX))
        })
    }

    fn record_request(&self, email: &str, at: &str) -> BoxFuture<Result<(), AuthStoreError>> {
        let email = email.to_owned();
        let at = at.to_owned();
        let store = self.clone();
        Box::pin(async move {
            store.lock()?.requests.push((email, at));
            Ok(())
        })
    }

    fn create_session(&self, session: SessionRecord) -> BoxFuture<Result<(), AuthStoreError>> {
        let store = self.clone();
        Box::pin(async move {
            store
                .lock()?
                .sessions
                .insert(session.session_id.clone(), session);
            Ok(())
        })
    }

    fn session_for_token(
        &self,
        token_hash: &str,
        now: &str,
    ) -> BoxFuture<Result<Option<SessionGrant>, AuthStoreError>> {
        let token_hash = token_hash.to_owned();
        let now = now.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            let Some(mut session) = inner
                .sessions
                .values()
                .find(|session| session.token_hash == token_hash)
                .cloned()
            else {
                return Ok(None);
            };
            if !session.is_live(&now) {
                return Ok(None);
            }
            let Some(user) = inner.users_by_id.get(&session.user_id).cloned() else {
                return Ok(None);
            };
            if !user.is_active() {
                return Ok(None);
            }
            if let Some(row) = inner.sessions.get_mut(&session.session_id)
                && row.last_used_at.as_deref() != Some(now.as_str())
            {
                // Refresh at most once per second: the timestamp has second
                // precision, so a burst of requests does not add writes.
                row.last_used_at = Some(now.clone());
            }
            session.last_used_at = Some(now);
            Ok(Some(SessionGrant { user, session }))
        })
    }

    fn list_sessions(
        &self,
        user_id: &str,
    ) -> BoxFuture<Result<Vec<SessionRecord>, AuthStoreError>> {
        let user_id = user_id.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut rows: Vec<SessionRecord> = store
                .lock()?
                .sessions
                .values()
                .filter(|session| session.user_id == user_id)
                .cloned()
                .collect();
            rows.sort_by(|left, right| right.created_at.cmp(&left.created_at));
            Ok(rows)
        })
    }

    fn revoke_session(
        &self,
        session_id: &str,
        user_id: &str,
        now: &str,
    ) -> BoxFuture<Result<bool, AuthStoreError>> {
        let session_id = session_id.to_owned();
        let user_id = user_id.to_owned();
        let now = now.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            let Some(session) = inner.sessions.get_mut(&session_id) else {
                return Ok(false);
            };
            if session.user_id != user_id {
                return Ok(false);
            }
            if session.revoked_at.is_none() {
                session.revoked_at = Some(now);
            }
            Ok(true)
        })
    }

    fn preferences(
        &self,
        user_id: &str,
    ) -> BoxFuture<Result<NotificationPreferences, AuthStoreError>> {
        let user_id = user_id.to_owned();
        let store = self.clone();
        Box::pin(async move {
            Ok(store
                .lock()?
                .preferences
                .get(&user_id)
                .copied()
                .unwrap_or_default())
        })
    }

    fn claim_email(
        &self,
        email_id: &str,
        user_id: &str,
        kind: &str,
        subject_id: &str,
        now: &str,
        stale_before: &str,
    ) -> BoxFuture<Result<bool, AuthStoreError>> {
        let key = format!("{user_id}\u{1f}{kind}\u{1f}{subject_id}");
        let email_id = email_id.to_owned();
        let now = now.to_owned();
        let stale_before = stale_before.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            if let Some(row) = inner.claimed_emails.get_mut(&key) {
                let stale_pending = row.status == "pending"
                    && row
                        .claimed_at
                        .as_deref()
                        .is_none_or(|claimed| claimed < stale_before.as_str());
                if row.attempts < 5 && (row.status == "failed" || stale_pending) {
                    row.email_id = email_id;
                    row.status = "pending".to_owned();
                    row.attempts = row.attempts.saturating_add(1);
                    row.claimed_at = Some(now);
                    return Ok(true);
                }
                return Ok(false);
            }
            inner.claimed_emails.insert(
                key,
                MemoryEmail {
                    email_id,
                    status: "pending".to_owned(),
                    attempts: 1,
                    claimed_at: Some(now.clone()),
                    created_at: now,
                },
            );
            Ok(true)
        })
    }

    fn count_recent_emails(
        &self,
        user_id: &str,
        kind: &str,
        since: &str,
        exclude_subject: Option<&str>,
    ) -> BoxFuture<Result<u64, AuthStoreError>> {
        let user_id = user_id.to_owned();
        let kind = kind.to_owned();
        let since = since.to_owned();
        let exclude = exclude_subject.map(str::to_owned);
        let store = self.clone();
        Box::pin(async move {
            let inner = store.lock()?;
            let prefix = format!("{user_id}\u{1f}{kind}\u{1f}");
            let count = inner
                .claimed_emails
                .iter()
                .filter(|(key, row)| {
                    key.starts_with(&prefix)
                        && row.created_at.as_str() >= since.as_str()
                        && exclude.as_ref().is_none_or(|subject| {
                            key.strip_prefix(&prefix) != Some(subject.as_str())
                        })
                })
                .count();
            Ok(u64::try_from(count).unwrap_or(u64::MAX))
        })
    }

    fn finish_email(
        &self,
        email_id: &str,
        status: &str,
        _error: Option<&str>,
        _now: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>> {
        let email_id = email_id.to_owned();
        let status = status.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            if let Some(row) = inner
                .claimed_emails
                .values_mut()
                .find(|row| row.email_id == email_id)
            {
                row.status = status;
            }
            Ok(())
        })
    }

    fn set_preferences(
        &self,
        user_id: &str,
        preferences: NotificationPreferences,
        _now: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>> {
        let user_id = user_id.to_owned();
        let store = self.clone();
        Box::pin(async move {
            store.lock()?.preferences.insert(user_id, preferences);
            Ok(())
        })
    }
}

/// A session's kind from a stored string.
#[must_use]
pub fn parse_session_kind(value: &str) -> SessionKind {
    SessionKind::parse(value).unwrap_or(SessionKind::Browser)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::token::hash_secret;

    fn user(id: &str, email: &str) -> UserRecord {
        UserRecord {
            user_id: id.to_owned(),
            email: email.to_owned(),
            status: "active".to_owned(),
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            email_verified_at: None,
        }
    }

    #[tokio::test]
    async fn a_user_round_trips_and_duplicate_email_is_refused() {
        let store = MemoryAuthStore::default();
        store
            .create_user(user("u1", "a@quantrule.test"))
            .await
            .expect("create");
        assert_eq!(
            store
                .find_user_by_email("a@quantrule.test")
                .await
                .expect("find"),
            Some(user("u1", "a@quantrule.test"))
        );
        assert!(
            store
                .create_user(user("u2", "a@quantrule.test"))
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn a_code_is_consumed_once_and_expires_after_five_attempts() {
        let store = MemoryAuthStore::default();
        store
            .create_login(LoginRecord {
                login_id: "l1".to_owned(),
                email: "a@quantrule.test".to_owned(),
                user_id: Some("u1".to_owned()),
                link_hash: hash_secret("link"),
                code_hash: hash_secret("CODE"),
                purpose: "login".to_owned(),
                created_at: "2026-12-04T00:00:00Z".to_owned(),
                expires_at: "2026-12-04T00:15:00Z".to_owned(),
                consumed_at: None,
                attempts: 0,
            })
            .await
            .expect("login");
        let grant = store
            .consume_login(
                Some("a@quantrule.test"),
                None,
                Some(&hash_secret("CODE")),
                "2026-12-04T00:01:00Z",
            )
            .await
            .expect("consume")
            .expect("grant");
        assert_eq!(grant.email, "a@quantrule.test");
        assert!(
            store
                .consume_login(
                    Some("a@quantrule.test"),
                    None,
                    Some(&hash_secret("CODE")),
                    "2026-12-04T00:02:00Z",
                )
                .await
                .expect("second")
                .is_none()
        );
    }

    #[tokio::test]
    async fn a_failed_email_can_be_claimed_again_but_a_sent_one_cannot() {
        let store = MemoryAuthStore::default();
        assert!(
            store
                .claim_email(
                    "e1",
                    "u1",
                    "run_succeeded",
                    "r1",
                    "2026-12-04T00:00:00Z",
                    "2026-12-03T23:50:00Z",
                )
                .await
                .expect("claim")
        );
        store
            .finish_email("e1", "failed", Some("relay down"), "2026-12-04T00:01:00Z")
            .await
            .expect("finish");
        assert!(
            store
                .claim_email(
                    "e2",
                    "u1",
                    "run_succeeded",
                    "r1",
                    "2026-12-04T00:02:00Z",
                    "2026-12-03T23:52:00Z",
                )
                .await
                .expect("retry")
        );
        store
            .finish_email(
                "e2",
                "failed",
                Some("relay still down"),
                "2026-12-04T00:03:00Z",
            )
            .await
            .expect("second failure");
        assert!(
            store
                .claim_email(
                    "e3",
                    "u1",
                    "run_succeeded",
                    "r1",
                    "2026-12-04T00:04:00Z",
                    "2026-12-03T23:54:00Z",
                )
                .await
                .expect("third attempt")
        );
        store
            .finish_email("e3", "sent", None, "2026-12-04T00:05:00Z")
            .await
            .expect("finish");
        assert!(
            !store
                .claim_email(
                    "e4",
                    "u1",
                    "run_succeeded",
                    "r1",
                    "2026-12-04T00:06:00Z",
                    "2026-12-03T23:56:00Z",
                )
                .await
                .expect("duplicate")
        );
    }

    #[tokio::test]
    async fn a_live_pending_email_claim_is_not_reclaimed_but_a_stale_one_is() {
        let store = MemoryAuthStore::default();
        assert!(
            store
                .claim_email(
                    "e1",
                    "u1",
                    "run_succeeded",
                    "r1",
                    "2026-12-04T00:00:00Z",
                    "2026-12-03T23:50:00Z",
                )
                .await
                .expect("claim")
        );
        // A redelivery while the first consumer is still sending must not send
        // the same email twice.
        assert!(
            !store
                .claim_email(
                    "e2",
                    "u1",
                    "run_succeeded",
                    "r1",
                    "2026-12-04T00:05:00Z",
                    "2026-12-03T23:55:00Z",
                )
                .await
                .expect("live claim")
        );
        // Once the lease has expired, the row is a crashed claim and may be
        // reclaimed by the redelivery.
        assert!(
            store
                .claim_email(
                    "e3",
                    "u1",
                    "run_succeeded",
                    "r1",
                    "2026-12-04T00:10:01Z",
                    "2026-12-04T00:00:01Z",
                )
                .await
                .expect("stale claim")
        );
    }

    #[tokio::test]
    async fn an_email_claim_stops_at_five_attempts() {
        let store = MemoryAuthStore::default();
        for attempt in 0..5 {
            let now = format!("2026-12-04T00:0{attempt}:00Z");
            let stale_before = format!("2026-12-03T23:5{attempt}:00Z");
            assert!(
                store
                    .claim_email("e1", "u1", "run_succeeded", "r1", &now, &stale_before)
                    .await
                    .expect("claim")
            );
            store
                .finish_email("e1", "failed", Some("relay down"), &now)
                .await
                .expect("finish");
        }
        assert!(
            !store
                .claim_email(
                    "e6",
                    "u1",
                    "run_succeeded",
                    "r1",
                    "2026-12-04T01:00:00Z",
                    "2026-12-04T00:50:00Z",
                )
                .await
                .expect("sixth attempt")
        );
    }

    #[tokio::test]
    async fn a_session_refreshes_its_last_used_time() {
        let store = MemoryAuthStore::default();
        store
            .create_user(user("u1", "a@quantrule.test"))
            .await
            .expect("user");
        let token_hash = hash_secret("session-token");
        store
            .create_session(SessionRecord {
                session_id: "s1".to_owned(),
                user_id: "u1".to_owned(),
                token_hash: token_hash.clone(),
                kind: SessionKind::Cli,
                label: None,
                created_at: "2026-12-04T00:00:00Z".to_owned(),
                last_used_at: None,
                expires_at: "2026-12-05T00:00:00Z".to_owned(),
                revoked_at: None,
            })
            .await
            .expect("session");
        let first = store
            .session_for_token(&token_hash, "2026-12-04T00:00:10Z")
            .await
            .expect("first use")
            .expect("grant");
        assert_eq!(
            first.session.last_used_at.as_deref(),
            Some("2026-12-04T00:00:10Z")
        );
        let second = store
            .session_for_token(&token_hash, "2026-12-04T00:00:20Z")
            .await
            .expect("second use")
            .expect("grant");
        assert_eq!(
            second.session.last_used_at.as_deref(),
            Some("2026-12-04T00:00:20Z")
        );
        let listed = store.list_sessions("u1").await.expect("list");
        assert_eq!(
            listed[0].last_used_at.as_deref(),
            Some("2026-12-04T00:00:20Z")
        );
    }

    #[tokio::test]
    async fn five_wrong_codes_consume_the_row() {
        let store = MemoryAuthStore::default();
        store
            .create_login(LoginRecord {
                login_id: "l1".to_owned(),
                email: "a@quantrule.test".to_owned(),
                user_id: Some("u1".to_owned()),
                link_hash: hash_secret("link"),
                code_hash: hash_secret("CODE"),
                purpose: "login".to_owned(),
                created_at: "2026-12-04T00:00:00Z".to_owned(),
                expires_at: "2026-12-04T00:15:00Z".to_owned(),
                consumed_at: None,
                attempts: 0,
            })
            .await
            .expect("login");
        for attempt in 0..5 {
            let grant = store
                .consume_login(
                    Some("a@quantrule.test"),
                    None,
                    Some(&hash_secret(&format!("WRONG{attempt}"))),
                    "2026-12-04T00:01:00Z",
                )
                .await
                .expect("wrong code");
            assert!(grant.is_none());
        }
        let grant = store
            .consume_login(
                Some("a@quantrule.test"),
                None,
                Some(&hash_secret("CODE")),
                "2026-12-04T00:02:00Z",
            )
            .await
            .expect("correct code");
        assert!(grant.is_none(), "the fifth failure consumed the row");
    }
}
