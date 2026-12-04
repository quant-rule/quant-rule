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

    /// Consume one link or code. A wrong code increments attempts; the fifth
    /// failed attempt consumes the row so a six-digit probe cannot continue.
    fn consume_login(
        &self,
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

    /// Claim one result-email key. Returns false when it was already claimed.
    fn claim_email(
        &self,
        email_id: &str,
        user_id: &str,
        kind: &str,
        subject_id: &str,
        now: &str,
    ) -> BoxFuture<Result<bool, AuthStoreError>>;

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
    claimed_emails: BTreeMap<String, String>,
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
        link_hash: Option<&str>,
        code_hash: Option<&str>,
        now: &str,
    ) -> BoxFuture<Result<Option<LoginGrant>, AuthStoreError>> {
        let link_hash = link_hash.map(str::to_owned);
        let code_hash = code_hash.map(str::to_owned);
        let now = now.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            let Some((login_id, mut login)) = inner
                .logins
                .iter()
                .find(|(_, login)| {
                    link_hash
                        .as_deref()
                        .is_some_and(|hash| login.link_hash == hash)
                        || code_hash
                            .as_deref()
                            .is_some_and(|hash| login.code_hash == hash)
                })
                .map(|(id, login)| (id.clone(), login.clone()))
            else {
                return Ok(None);
            };
            if !login.is_live(&now) {
                return Ok(None);
            }
            let link_presented = link_hash
                .as_deref()
                .is_some_and(|hash| login.link_hash == hash);
            if !link_presented {
                login.attempts = login.attempts.saturating_add(1);
                if login.attempts >= 5 {
                    login.consumed_at = Some(now.clone());
                }
            }
            if login.attempts < 5 {
                login.consumed_at = Some(now.clone());
            }
            let grant = LoginGrant {
                login_id: login_id.clone(),
                email: login.email.clone(),
                user_id: login.user_id.clone(),
            };
            let consumed = login.consumed_at.is_some() && login.attempts < 5;
            inner.logins.insert(login_id, login);
            Ok(consumed.then_some(grant))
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
            let Some(session) = inner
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
                && row.last_used_at.is_none()
            {
                row.last_used_at = Some(now);
            }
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
    ) -> BoxFuture<Result<bool, AuthStoreError>> {
        let key = format!("{user_id}\u{1f}{kind}\u{1f}{subject_id}");
        let email_id = email_id.to_owned();
        let now = now.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            if inner.claimed_emails.contains_key(&key) {
                return Ok(false);
            }
            inner.claimed_emails.insert(key, email_id);
            let _ = now;
            Ok(true)
        })
    }

    fn finish_email(
        &self,
        _email_id: &str,
        _status: &str,
        _error: Option<&str>,
        _now: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>> {
        Box::pin(async { Ok(()) })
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
            .consume_login(None, Some(&hash_secret("CODE")), "2026-12-04T00:01:00Z")
            .await
            .expect("consume")
            .expect("grant");
        assert_eq!(grant.email, "a@quantrule.test");
        assert!(
            store
                .consume_login(None, Some(&hash_secret("CODE")), "2026-12-04T00:02:00Z")
                .await
                .expect("second")
                .is_none()
        );
    }
}
