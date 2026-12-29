//! Account storage behind one trait.
//!
//! The gateway binary supplies the Postgres store. Tests and a local probe use
//! the memory store. A route never names a database type, so the same handlers
//! exercise both implementations.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use quantrule_api::{NotificationPreferences, SessionKind};
use quantrule_runtime::adapters::BoxFuture;

use super::model::{
    LoginGrant, LoginRecord, MAX_EMAIL_ATTEMPTS, MAX_LOGIN_ATTEMPTS, SessionGrant, SessionRecord,
    UserRecord,
};

/// Why an account store operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthStoreError(pub String);

/// The result of an atomic sign-in request check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginRequestOutcome {
    /// The request was recorded.
    Recorded,
    /// The global or per-email limit was reached.
    RateLimited,
}

/// The result of an atomic capped email claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailClaimOutcome {
    /// The row was claimed and the caller may send the message.
    Claimed,
    /// The subject is already sent, in flight, or out of attempts.
    AlreadyClaimed,
    /// The hourly cap for this user and kind was reached.
    RateLimited,
}

/// What one authentication-retention sweep removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AuthSweep {
    /// Login-request rows deleted.
    pub login_requests: u64,
    /// Login-token rows deleted.
    pub login_tokens: u64,
    /// Session rows deleted.
    pub sessions: u64,
    /// Never-verified user rows deleted.
    pub users: u64,
    /// Result-email log rows deleted.
    pub emails: u64,
}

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

    /// Atomically check the global and per-email sign-in limits and record the
    /// request when both pass.
    ///
    /// The implementation uses one transaction or one lock, so concurrent
    /// requests cannot all pass the same check.
    fn record_request_if_allowed(
        &self,
        email: &str,
        at: &str,
        global_since: &str,
        recent_since: &str,
        global_limit: u64,
    ) -> BoxFuture<Result<LoginRequestOutcome, AuthStoreError>>;

    /// Delete expired authentication rows older than the supplied cutoffs.
    ///
    /// Login requests and consumed or expired login tokens are removed before
    /// `request_before` and `token_before`; expired or revoked sessions before
    /// `session_before`; never-verified users created before `user_before` when
    /// they have no live session and no live login token. The cutoff is an
    /// explicit parameter so the caller reads the clock once and a test needs
    /// no sleep.
    fn sweep_expired(
        &self,
        request_before: &str,
        token_before: &str,
        session_before: &str,
        user_before: &str,
        email_before: &str,
    ) -> BoxFuture<Result<AuthSweep, AuthStoreError>>;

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

    /// Atomically check the per-user hourly cap and claim one email key.
    ///
    /// The recent-row count excludes `subject_id`, so an idempotent retry of
    /// an already counted subject stays a duplicate rather than a new slot. The
    /// count and the claim happen under one lock or transaction, so concurrent
    /// distinct subjects cannot all pass the cap.
    // The window and cap extend the existing six claim arguments because the
    // route's count and claim must cross one trait boundary atomically.
    #[allow(clippy::too_many_arguments)]
    fn claim_email_limited(
        &self,
        email_id: &str,
        user_id: &str,
        kind: &str,
        subject_id: &str,
        now: &str,
        stale_before: &str,
        since: &str,
        max_per_hour: u64,
    ) -> BoxFuture<Result<EmailClaimOutcome, AuthStoreError>>;

    /// Read the email-log status for one `(user, kind, subject)` without
    /// creating or mutating a claim.
    fn email_accepted(
        &self,
        user_id: &str,
        kind: &str,
        subject_id: &str,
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
            if link_hash.is_some() && code_hash.is_some() {
                return Ok(None);
            }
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
                if matches && login.attempts <= MAX_LOGIN_ATTEMPTS {
                    login.consumed_at = Some(now.clone());
                    let grant = LoginGrant {
                        login_id: id.clone(),
                        email: login.email.clone(),
                        user_id: login.user_id.clone(),
                    };
                    inner.logins.insert(id, login);
                    return Ok(Some(grant));
                }
                if login.attempts >= MAX_LOGIN_ATTEMPTS {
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

    fn record_request_if_allowed(
        &self,
        email: &str,
        at: &str,
        global_since: &str,
        recent_since: &str,
        global_limit: u64,
    ) -> BoxFuture<Result<LoginRequestOutcome, AuthStoreError>> {
        let email = email.to_owned();
        let at = at.to_owned();
        let global_since = global_since.to_owned();
        let recent_since = recent_since.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            let global = inner
                .requests
                .iter()
                .filter(|(_, requested_at)| requested_at.as_str() >= global_since.as_str())
                .count();
            if u64::try_from(global).unwrap_or(u64::MAX) >= global_limit {
                return Ok(LoginRequestOutcome::RateLimited);
            }
            let recent = inner.requests.iter().any(|(requested, requested_at)| {
                requested == &email && requested_at.as_str() >= recent_since.as_str()
            });
            if recent {
                return Ok(LoginRequestOutcome::RateLimited);
            }
            inner.requests.push((email, at));
            Ok(LoginRequestOutcome::Recorded)
        })
    }

    fn sweep_expired(
        &self,
        request_before: &str,
        token_before: &str,
        session_before: &str,
        user_before: &str,
        _email_before: &str,
    ) -> BoxFuture<Result<AuthSweep, AuthStoreError>> {
        let request_before = request_before.to_owned();
        let token_before = token_before.to_owned();
        let session_before = session_before.to_owned();
        let user_before = user_before.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            let requests_before = inner.requests.len();
            inner
                .requests
                .retain(|(_, at)| at.as_str() >= request_before.as_str());
            let login_requests = requests_before.saturating_sub(inner.requests.len());

            let tokens_before = inner.logins.len();
            inner.logins.retain(|_, login| {
                let expired = login.expires_at.as_str() < token_before.as_str();
                let consumed = login
                    .consumed_at
                    .as_deref()
                    .is_some_and(|at| at < token_before.as_str());
                !(expired || consumed)
            });
            let login_tokens = tokens_before.saturating_sub(inner.logins.len());

            let sessions_before = inner.sessions.len();
            inner.sessions.retain(|_, session| {
                let expired = session.expires_at.as_str() < session_before.as_str();
                let revoked = session
                    .revoked_at
                    .as_deref()
                    .is_some_and(|at| at < session_before.as_str());
                !(expired || revoked)
            });
            let sessions = sessions_before.saturating_sub(inner.sessions.len());

            let users: Vec<String> = inner
                .users_by_id
                .values()
                .filter(|user| {
                    user.email_verified_at.is_none()
                        && user.created_at.as_str() < user_before.as_str()
                        && !inner
                            .sessions
                            .values()
                            .any(|session| session.user_id == user.user_id)
                        && !inner.logins.values().any(|login| {
                            login.user_id.as_deref() == Some(user.user_id.as_str())
                                && login.expires_at.as_str() >= token_before.as_str()
                        })
                })
                .map(|user| user.user_id.clone())
                .collect();
            for user_id in &users {
                if let Some(user) = inner.users_by_id.remove(user_id) {
                    inner.users_by_email.remove(&user.email);
                }
                inner.preferences.remove(user_id);
            }
            Ok(AuthSweep {
                login_requests: u64::try_from(login_requests).unwrap_or(u64::MAX),
                login_tokens: u64::try_from(login_tokens).unwrap_or(u64::MAX),
                sessions: u64::try_from(sessions).unwrap_or(u64::MAX),
                users: u64::try_from(users.len()).unwrap_or(u64::MAX),
                emails: 0,
            })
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
        let email_id = email_id.to_owned();
        let user_id = user_id.to_owned();
        let kind = kind.to_owned();
        let subject_id = subject_id.to_owned();
        let now = now.to_owned();
        let stale_before = stale_before.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            Ok(claim_email_locked(
                &mut inner,
                &email_id,
                &user_id,
                &kind,
                &subject_id,
                &now,
                &stale_before,
            ))
        })
    }

    fn claim_email_limited(
        &self,
        email_id: &str,
        user_id: &str,
        kind: &str,
        subject_id: &str,
        now: &str,
        stale_before: &str,
        since: &str,
        max_per_hour: u64,
    ) -> BoxFuture<Result<EmailClaimOutcome, AuthStoreError>> {
        let email_id = email_id.to_owned();
        let user_id = user_id.to_owned();
        let kind = kind.to_owned();
        let subject_id = subject_id.to_owned();
        let now = now.to_owned();
        let stale_before = stale_before.to_owned();
        let since = since.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock()?;
            let recent = recent_email_count(&inner, &user_id, &kind, &since, Some(&subject_id));
            if recent >= max_per_hour {
                return Ok(EmailClaimOutcome::RateLimited);
            }
            let claimed = claim_email_locked(
                &mut inner,
                &email_id,
                &user_id,
                &kind,
                &subject_id,
                &now,
                &stale_before,
            );
            Ok(if claimed {
                EmailClaimOutcome::Claimed
            } else {
                EmailClaimOutcome::AlreadyClaimed
            })
        })
    }

    fn email_accepted(
        &self,
        user_id: &str,
        kind: &str,
        subject_id: &str,
    ) -> BoxFuture<Result<bool, AuthStoreError>> {
        let key = format!("{user_id}\u{1f}{kind}\u{1f}{subject_id}");
        let store = self.clone();
        Box::pin(async move {
            Ok(store
                .lock()?
                .claimed_emails
                .get(&key)
                .is_some_and(|row| row.status == "sent"))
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
            Ok(recent_email_count(
                &inner,
                &user_id,
                &kind,
                &since,
                exclude.as_deref(),
            ))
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

fn claim_email_locked(
    inner: &mut MemoryInner,
    email_id: &str,
    user_id: &str,
    kind: &str,
    subject_id: &str,
    now: &str,
    stale_before: &str,
) -> bool {
    let key = format!("{user_id}\u{1f}{kind}\u{1f}{subject_id}");
    if let Some(row) = inner.claimed_emails.get_mut(&key) {
        let stale_pending = row.status == "pending"
            && row
                .claimed_at
                .as_deref()
                .is_none_or(|claimed| claimed < stale_before);
        if row.attempts < MAX_EMAIL_ATTEMPTS && (row.status == "failed" || stale_pending) {
            row.email_id = email_id.to_owned();
            row.status = "pending".to_owned();
            row.attempts = row.attempts.saturating_add(1);
            row.claimed_at = Some(now.to_owned());
            return true;
        }
        return false;
    }
    inner.claimed_emails.insert(
        key,
        MemoryEmail {
            email_id: email_id.to_owned(),
            status: "pending".to_owned(),
            attempts: 1,
            claimed_at: Some(now.to_owned()),
            created_at: now.to_owned(),
        },
    );
    true
}

fn recent_email_count(
    inner: &MemoryInner,
    user_id: &str,
    kind: &str,
    since: &str,
    exclude_subject: Option<&str>,
) -> u64 {
    let prefix = format!("{user_id}\u{1f}{kind}\u{1f}");
    let count = inner
        .claimed_emails
        .iter()
        .filter(|(key, row)| {
            key.starts_with(&prefix)
                && row.created_at.as_str() >= since
                && exclude_subject.is_none_or(|subject| key.strip_prefix(&prefix) != Some(subject))
        })
        .count();
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// A session's kind from a stored string.
#[must_use]
pub fn parse_session_kind(value: &str) -> SessionKind {
    SessionKind::parse(value).unwrap_or(SessionKind::Browser)
}

#[cfg(test)]
mod tests;
