//! The gateway's Postgres account repository.
//!
//! Every credential is stored as a hash. A login and session row are written in
//! separate transactions when the flow requires it; the one-time consume is a
//! single conditional update so two clicks cannot both win.

use quantrule_api::{NotificationPreferences, SessionKind};
use quantrule_runtime::adapters::BoxFuture;
use sqlx::PgPool;

use crate::auth::model::{
    LoginGrant, LoginRecord, MAX_EMAIL_ATTEMPTS, MAX_LOGIN_ATTEMPTS, SessionGrant, SessionRecord,
    UserRecord, attempt_limit_i32,
};
use crate::auth::store::{
    AuthStore, AuthStoreError, AuthSweep, EmailClaimOutcome, LoginRequestOutcome,
};

/// An account store backed by Postgres.
#[derive(Debug, Clone)]
pub struct PgAuthStore {
    pool: PgPool,
}

impl PgAuthStore {
    /// Build the store over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

type UserRow = (String, String, String, String, Option<String>);
type SessionRow = (
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    String,
    Option<String>,
);
type LoginRow = (String, String, Option<String>);

fn user_record(row: UserRow) -> UserRecord {
    UserRecord {
        user_id: row.0,
        email: row.1,
        status: row.2,
        created_at: row.3,
        email_verified_at: row.4,
    }
}

fn session_record(row: SessionRow) -> Result<SessionRecord, AuthStoreError> {
    Ok(SessionRecord {
        session_id: row.0,
        user_id: row.1,
        token_hash: row.2,
        kind: SessionKind::parse(&row.3).unwrap_or(SessionKind::Browser),
        label: row.4,
        created_at: row.5,
        last_used_at: row.6,
        expires_at: row.7,
        revoked_at: row.8,
    })
}

fn store_error(error: sqlx::Error) -> AuthStoreError {
    AuthStoreError(error.to_string())
}

impl AuthStore for PgAuthStore {
    fn find_user_by_email(
        &self,
        email: &str,
    ) -> BoxFuture<Result<Option<UserRecord>, AuthStoreError>> {
        let pool = self.pool.clone();
        let email = email.to_owned();
        Box::pin(async move {
            let row: Option<UserRow> = sqlx::query_as(
                "SELECT user_id, email, status,
                        to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        to_char(email_verified_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                   FROM gateway.users WHERE email_normalized = $1",
            )
            .bind(email)
            .fetch_optional(&pool)
            .await
            .map_err(store_error)?;
            Ok(row.map(user_record))
        })
    }

    fn find_user_by_id(
        &self,
        user_id: &str,
    ) -> BoxFuture<Result<Option<UserRecord>, AuthStoreError>> {
        let pool = self.pool.clone();
        let user_id = user_id.to_owned();
        Box::pin(async move {
            let row: Option<UserRow> = sqlx::query_as(
                "SELECT user_id, email, status,
                        to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        to_char(email_verified_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                   FROM gateway.users WHERE user_id = $1",
            )
            .bind(user_id)
            .fetch_optional(&pool)
            .await
            .map_err(store_error)?;
            Ok(row.map(user_record))
        })
    }

    fn create_user(&self, user: UserRecord) -> BoxFuture<Result<(), AuthStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            sqlx::query(
                "INSERT INTO gateway.users
                    (user_id, email, email_normalized, status, created_at, email_verified_at)
                 VALUES ($1, $2, $2, $3, $4::timestamptz, $5::timestamptz)",
            )
            .bind(&user.user_id)
            .bind(&user.email)
            .bind(&user.status)
            .bind(&user.created_at)
            .bind(&user.email_verified_at)
            .execute(&pool)
            .await
            .map_err(store_error)?;
            Ok(())
        })
    }

    fn verify_user(
        &self,
        user_id: &str,
        verified_at: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>> {
        let pool = self.pool.clone();
        let user_id = user_id.to_owned();
        let verified_at = verified_at.to_owned();
        Box::pin(async move {
            sqlx::query(
                "UPDATE gateway.users
                    SET email_verified_at = COALESCE(email_verified_at, $2::timestamptz)
                  WHERE user_id = $1",
            )
            .bind(user_id)
            .bind(verified_at)
            .execute(&pool)
            .await
            .map_err(store_error)?;
            Ok(())
        })
    }

    fn create_login(&self, login: LoginRecord) -> BoxFuture<Result<(), AuthStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            sqlx::query(
                "INSERT INTO gateway.login_tokens
                    (login_id, email, user_id, link_hash, code_hash, purpose,
                     created_at, expires_at, consumed_at, attempts)
                 VALUES ($1, $2, $3, $4, $5, $6, $7::timestamptz, $8::timestamptz,
                         $9::timestamptz, $10)",
            )
            .bind(&login.login_id)
            .bind(&login.email)
            .bind(&login.user_id)
            .bind(&login.link_hash)
            .bind(&login.code_hash)
            .bind(&login.purpose)
            .bind(&login.created_at)
            .bind(&login.expires_at)
            .bind(&login.consumed_at)
            .bind(i32::try_from(login.attempts).unwrap_or(i32::MAX))
            .execute(&pool)
            .await
            .map_err(store_error)?;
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
        let pool = self.pool.clone();
        let email = email.map(str::to_owned);
        let link_hash = link_hash.map(str::to_owned);
        let code_hash = code_hash.map(str::to_owned);
        let now = now.to_owned();
        Box::pin(async move {
            if link_hash.is_some() && code_hash.is_some() {
                return Ok(None);
            }
            let mut transaction = pool.begin().await.map_err(store_error)?;
            let limit = attempt_limit_i32(MAX_LOGIN_ATTEMPTS);
            // A link token identifies one row. A short code is looked up under
            // the address the request named, and every wrong guess increments
            // that row; the fifth failure consumes it.
            if let Some(hash) = code_hash.as_deref()
                && let Some(address) = email.as_deref()
            {
                let row: Option<(String, String, Option<String>, String, i32)> = sqlx::query_as(
                    "SELECT login_id, email, user_id, code_hash, attempts
                       FROM gateway.login_tokens
                      WHERE email = $1
                        AND consumed_at IS NULL
                        AND expires_at > $2::timestamptz
                        AND attempts < $3
                      ORDER BY created_at DESC
                      LIMIT 1
                      FOR UPDATE",
                )
                .bind(address)
                .bind(&now)
                .bind(limit)
                .fetch_optional(&mut *transaction)
                .await
                .map_err(store_error)?;
                let Some((login_id, email, user_id, stored_hash, attempts)) = row else {
                    transaction.commit().await.map_err(store_error)?;
                    return Ok(None);
                };
                let attempts = attempts.saturating_add(1);
                let matches = stored_hash == hash;
                if matches && attempts <= limit {
                    sqlx::query(
                        "UPDATE gateway.login_tokens
                            SET consumed_at = $2::timestamptz, attempts = $3
                          WHERE login_id = $1",
                    )
                    .bind(&login_id)
                    .bind(&now)
                    .bind(attempts)
                    .execute(&mut *transaction)
                    .await
                    .map_err(store_error)?;
                    transaction.commit().await.map_err(store_error)?;
                    return Ok(Some(LoginGrant {
                        login_id,
                        email,
                        user_id,
                    }));
                }
                sqlx::query(
                    "UPDATE gateway.login_tokens
                        SET attempts = $2,
                            consumed_at = CASE WHEN $2 >= $4 THEN $3::timestamptz
                                               ELSE consumed_at END
                      WHERE login_id = $1",
                )
                .bind(&login_id)
                .bind(attempts)
                .bind(&now)
                .bind(limit)
                .execute(&mut *transaction)
                .await
                .map_err(store_error)?;
                transaction.commit().await.map_err(store_error)?;
                return Ok(None);
            }
            let row: Option<LoginRow> = if let Some(hash) = link_hash.as_deref() {
                sqlx::query_as(
                    "SELECT login_id, email, user_id
                       FROM gateway.login_tokens
                      WHERE link_hash = $1
                        AND consumed_at IS NULL
                        AND expires_at > $2::timestamptz
                      FOR UPDATE",
                )
                .bind(hash)
                .bind(&now)
                .fetch_optional(&mut *transaction)
                .await
                .map_err(store_error)?
            } else if let Some(hash) = code_hash.as_deref() {
                sqlx::query_as(
                    "SELECT login_id, email, user_id
                       FROM gateway.login_tokens
                      WHERE code_hash = $1
                        AND consumed_at IS NULL
                        AND expires_at > $2::timestamptz
                        AND attempts < $3
                      FOR UPDATE",
                )
                .bind(hash)
                .bind(&now)
                .bind(limit)
                .fetch_optional(&mut *transaction)
                .await
                .map_err(store_error)?
            } else {
                None
            };
            let Some((login_id, email, user_id)) = row else {
                transaction.commit().await.map_err(store_error)?;
                return Ok(None);
            };
            sqlx::query(
                "UPDATE gateway.login_tokens
                    SET consumed_at = $2::timestamptz
                  WHERE login_id = $1",
            )
            .bind(&login_id)
            .bind(&now)
            .execute(&mut *transaction)
            .await
            .map_err(store_error)?;
            transaction.commit().await.map_err(store_error)?;
            Ok(Some(LoginGrant {
                login_id,
                email,
                user_id,
            }))
        })
    }

    fn count_requests_since(
        &self,
        email: &str,
        since: &str,
    ) -> BoxFuture<Result<u64, AuthStoreError>> {
        let pool = self.pool.clone();
        let email = email.to_owned();
        let since = since.to_owned();
        Box::pin(async move {
            let (count,): (i64,) = sqlx::query_as(
                "SELECT count(*) FROM gateway.login_requests
                  WHERE email_normalized = $1 AND requested_at >= $2::timestamptz",
            )
            .bind(email)
            .bind(since)
            .fetch_one(&pool)
            .await
            .map_err(store_error)?;
            Ok(u64::try_from(count).unwrap_or(u64::MAX))
        })
    }

    fn count_all_requests_since(&self, since: &str) -> BoxFuture<Result<u64, AuthStoreError>> {
        let pool = self.pool.clone();
        let since = since.to_owned();
        Box::pin(async move {
            let (count,): (i64,) = sqlx::query_as(
                "SELECT count(*) FROM gateway.login_requests
                  WHERE requested_at >= $1::timestamptz",
            )
            .bind(since)
            .fetch_one(&pool)
            .await
            .map_err(store_error)?;
            Ok(u64::try_from(count).unwrap_or(u64::MAX))
        })
    }

    fn record_request(&self, email: &str, at: &str) -> BoxFuture<Result<(), AuthStoreError>> {
        let pool = self.pool.clone();
        let email = email.to_owned();
        let at = at.to_owned();
        Box::pin(async move {
            sqlx::query(
                "INSERT INTO gateway.login_requests (email_normalized, requested_at)
                 VALUES ($1, $2::timestamptz)",
            )
            .bind(email)
            .bind(at)
            .execute(&pool)
            .await
            .map_err(store_error)?;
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
        let pool = self.pool.clone();
        let email = email.to_owned();
        let at = at.to_owned();
        let global_since = global_since.to_owned();
        let recent_since = recent_since.to_owned();
        let limit = i64::try_from(global_limit).unwrap_or(i64::MAX);
        Box::pin(async move {
            let mut transaction = pool.begin().await.map_err(store_error)?;
            sqlx::query(
                "SELECT pg_advisory_xact_lock(hashtextextended('gateway.login_requests', 0))",
            )
            .execute(&mut *transaction)
            .await
            .map_err(store_error)?;
            let global: (i64,) = sqlx::query_as(
                "SELECT count(*) FROM gateway.login_requests
                  WHERE requested_at >= $1::timestamptz",
            )
            .bind(&global_since)
            .fetch_one(&mut *transaction)
            .await
            .map_err(store_error)?;
            if global.0 >= limit {
                let _ = transaction.rollback().await;
                return Ok(LoginRequestOutcome::RateLimited);
            }
            let recent: (i64,) = sqlx::query_as(
                "SELECT count(*) FROM gateway.login_requests
                  WHERE email_normalized = $1 AND requested_at >= $2::timestamptz",
            )
            .bind(&email)
            .bind(&recent_since)
            .fetch_one(&mut *transaction)
            .await
            .map_err(store_error)?;
            if recent.0 > 0 {
                let _ = transaction.rollback().await;
                return Ok(LoginRequestOutcome::RateLimited);
            }
            sqlx::query(
                "INSERT INTO gateway.login_requests (email_normalized, requested_at)
                 VALUES ($1, $2::timestamptz)",
            )
            .bind(email)
            .bind(at)
            .execute(&mut *transaction)
            .await
            .map_err(store_error)?;
            transaction.commit().await.map_err(store_error)?;
            Ok(LoginRequestOutcome::Recorded)
        })
    }

    fn sweep_expired(
        &self,
        request_before: &str,
        token_before: &str,
        session_before: &str,
        user_before: &str,
        email_before: &str,
    ) -> BoxFuture<Result<AuthSweep, AuthStoreError>> {
        let pool = self.pool.clone();
        let request_before = request_before.to_owned();
        let token_before = token_before.to_owned();
        let session_before = session_before.to_owned();
        let user_before = user_before.to_owned();
        let email_before = email_before.to_owned();
        Box::pin(async move {
            let mut transaction = pool.begin().await.map_err(store_error)?;
            let requests = sqlx::query(
                "DELETE FROM gateway.login_requests
                  WHERE requested_at < $1::timestamptz",
            )
            .bind(&request_before)
            .execute(&mut *transaction)
            .await
            .map_err(store_error)?;
            let tokens = sqlx::query(
                "DELETE FROM gateway.login_tokens
                  WHERE expires_at < $1::timestamptz
                     OR (consumed_at IS NOT NULL AND consumed_at < $1::timestamptz)",
            )
            .bind(&token_before)
            .execute(&mut *transaction)
            .await
            .map_err(store_error)?;
            let sessions = sqlx::query(
                "DELETE FROM gateway.sessions
                  WHERE expires_at < $1::timestamptz
                     OR (revoked_at IS NOT NULL AND revoked_at < $1::timestamptz)",
            )
            .bind(&session_before)
            .execute(&mut *transaction)
            .await
            .map_err(store_error)?;
            let emails = sqlx::query(
                "DELETE FROM gateway.email_log
                  WHERE created_at < $1::timestamptz",
            )
            .bind(&email_before)
            .execute(&mut *transaction)
            .await
            .map_err(store_error)?;
            let users = sqlx::query(
                "DELETE FROM gateway.users u
                  WHERE u.email_verified_at IS NULL
                    AND u.created_at < $2::timestamptz
                    AND NOT EXISTS (
                        SELECT 1 FROM gateway.sessions s WHERE s.user_id = u.user_id
                    )
                    AND NOT EXISTS (
                        SELECT 1 FROM gateway.login_tokens t
                         WHERE t.user_id = u.user_id
                           AND t.expires_at >= $1::timestamptz
                    )",
            )
            .bind(&token_before)
            .bind(&user_before)
            .execute(&mut *transaction)
            .await
            .map_err(store_error)?;
            transaction.commit().await.map_err(store_error)?;
            Ok(AuthSweep {
                login_requests: requests.rows_affected(),
                login_tokens: tokens.rows_affected(),
                sessions: sessions.rows_affected(),
                users: users.rows_affected(),
                emails: emails.rows_affected(),
            })
        })
    }

    fn create_session(&self, session: SessionRecord) -> BoxFuture<Result<(), AuthStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            sqlx::query(
                "INSERT INTO gateway.sessions
                    (session_id, user_id, token_hash, kind, label, created_at,
                     last_used_at, expires_at, revoked_at)
                 VALUES ($1, $2, $3, $4, $5, $6::timestamptz, $7::timestamptz,
                         $8::timestamptz, $9::timestamptz)",
            )
            .bind(&session.session_id)
            .bind(&session.user_id)
            .bind(&session.token_hash)
            .bind(session.kind.as_str())
            .bind(&session.label)
            .bind(&session.created_at)
            .bind(&session.last_used_at)
            .bind(&session.expires_at)
            .bind(&session.revoked_at)
            .execute(&pool)
            .await
            .map_err(store_error)?;
            Ok(())
        })
    }

    fn session_for_token(
        &self,
        token_hash: &str,
        now: &str,
    ) -> BoxFuture<Result<Option<SessionGrant>, AuthStoreError>> {
        let pool = self.pool.clone();
        let token_hash = token_hash.to_owned();
        let now = now.to_owned();
        Box::pin(async move {
            let row: Option<SessionRow> = sqlx::query_as(
                "SELECT session_id, user_id, token_hash, kind, label,
                        to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        to_char(last_used_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        to_char(expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        to_char(revoked_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                   FROM gateway.sessions
                  WHERE token_hash = $1 AND revoked_at IS NULL AND expires_at > $2::timestamptz",
            )
            .bind(&token_hash)
            .bind(&now)
            .fetch_optional(&pool)
            .await
            .map_err(store_error)?;
            let Some(mut session) = row.map(session_record).transpose()? else {
                return Ok(None);
            };
            let user: Option<UserRow> = sqlx::query_as(
                "SELECT user_id, email, status,
                        to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        to_char(email_verified_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                   FROM gateway.users
                  WHERE user_id = $1 AND status = 'active'",
            )
            .bind(&session.user_id)
            .fetch_optional(&pool)
            .await
            .map_err(store_error)?;
            let Some(user) = user.map(user_record) else {
                return Ok(None);
            };
            if session.last_used_at.as_deref() != Some(now.as_str()) {
                // Refresh at most once per second; the stored value has second
                // precision, so a request burst does not add writes. The
                // refresh is display metadata, not part of authorization: a
                // failed write must not reject a valid session.
                if let Err(error) = sqlx::query(
                    "UPDATE gateway.sessions SET last_used_at = $2::timestamptz
                      WHERE session_id = $1",
                )
                .bind(&session.session_id)
                .bind(&now)
                .execute(&pool)
                .await
                {
                    tracing::warn!(%error, "the session last-used time was not refreshed");
                }
            }
            session.last_used_at = Some(now);
            Ok(Some(SessionGrant { user, session }))
        })
    }

    fn list_sessions(
        &self,
        user_id: &str,
    ) -> BoxFuture<Result<Vec<SessionRecord>, AuthStoreError>> {
        let pool = self.pool.clone();
        let user_id = user_id.to_owned();
        Box::pin(async move {
            let rows: Vec<SessionRow> = sqlx::query_as(
                "SELECT session_id, user_id, token_hash, kind, label,
                        to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        to_char(last_used_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        to_char(expires_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        to_char(revoked_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                   FROM gateway.sessions
                  WHERE user_id = $1 ORDER BY created_at DESC",
            )
            .bind(user_id)
            .fetch_all(&pool)
            .await
            .map_err(store_error)?;
            rows.into_iter().map(session_record).collect()
        })
    }

    fn revoke_session(
        &self,
        session_id: &str,
        user_id: &str,
        now: &str,
    ) -> BoxFuture<Result<bool, AuthStoreError>> {
        let pool = self.pool.clone();
        let session_id = session_id.to_owned();
        let user_id = user_id.to_owned();
        let now = now.to_owned();
        Box::pin(async move {
            let result = sqlx::query(
                "UPDATE gateway.sessions
                    SET revoked_at = COALESCE(revoked_at, $3::timestamptz)
                  WHERE session_id = $1 AND user_id = $2",
            )
            .bind(session_id)
            .bind(user_id)
            .bind(now)
            .execute(&pool)
            .await
            .map_err(store_error)?;
            Ok(result.rows_affected() > 0)
        })
    }

    fn preferences(
        &self,
        user_id: &str,
    ) -> BoxFuture<Result<NotificationPreferences, AuthStoreError>> {
        let pool = self.pool.clone();
        let user_id = user_id.to_owned();
        Box::pin(async move {
            let rows: Vec<(String, bool)> = sqlx::query_as(
                "SELECT kind, enabled FROM gateway.email_preferences WHERE user_id = $1",
            )
            .bind(user_id)
            .fetch_all(&pool)
            .await
            .map_err(store_error)?;
            let mut preferences = NotificationPreferences::default();
            for (kind, enabled) in rows {
                match kind.as_str() {
                    "run_succeeded" => preferences.run_succeeded = enabled,
                    "run_failed" => preferences.run_failed = enabled,
                    "research_decided" => preferences.research_decided = enabled,
                    _ => {}
                }
            }
            Ok(preferences)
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
        let pool = self.pool.clone();
        let email_id = email_id.to_owned();
        let user_id = user_id.to_owned();
        let kind = kind.to_owned();
        let subject_id = subject_id.to_owned();
        let now = now.to_owned();
        let stale_before = stale_before.to_owned();
        Box::pin(async move {
            let result = sqlx::query(
                "INSERT INTO gateway.email_log
                    (email_id, user_id, kind, subject_id, status, attempts, claimed_at, created_at)
                 VALUES ($1, $2, $3, $4, 'pending', 1, $5::timestamptz, $5::timestamptz)
                 ON CONFLICT (user_id, kind, subject_id) DO UPDATE
                    SET status = 'pending',
                        email_id = EXCLUDED.email_id,
                        attempts = gateway.email_log.attempts + 1,
                        claimed_at = EXCLUDED.claimed_at
                  WHERE gateway.email_log.attempts < $7
                    AND (gateway.email_log.status = 'failed'
                         OR (gateway.email_log.status = 'pending'
                             AND (gateway.email_log.claimed_at IS NULL
                                  OR gateway.email_log.claimed_at < $6::timestamptz)))",
            )
            .bind(email_id)
            .bind(user_id)
            .bind(kind)
            .bind(subject_id)
            .bind(now)
            .bind(stale_before)
            .bind(attempt_limit_i32(MAX_EMAIL_ATTEMPTS))
            .execute(&pool)
            .await
            .map_err(store_error)?;
            Ok(result.rows_affected() > 0)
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
        let pool = self.pool.clone();
        let email_id = email_id.to_owned();
        let user_id = user_id.to_owned();
        let kind = kind.to_owned();
        let subject_id = subject_id.to_owned();
        let now = now.to_owned();
        let stale_before = stale_before.to_owned();
        let since = since.to_owned();
        Box::pin(async move {
            let mut transaction = pool.begin().await.map_err(store_error)?;
            // Serialize the count and claim for one user and kind across
            // replicas; the advisory lock is transaction-scoped and released on
            // commit or rollback.
            let lock_key = format!("gateway.email_log:{user_id}:{kind}");
            sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
                .bind(&lock_key)
                .execute(&mut *transaction)
                .await
                .map_err(store_error)?;
            let recent: i64 = sqlx::query_scalar(
                "SELECT COUNT(*)
                   FROM gateway.email_log
                  WHERE user_id = $1 AND kind = $2 AND created_at >= $3::timestamptz
                    AND subject_id <> $4",
            )
            .bind(&user_id)
            .bind(&kind)
            .bind(&since)
            .bind(&subject_id)
            .fetch_one(&mut *transaction)
            .await
            .map_err(store_error)?;
            let recent = u64::try_from(recent).unwrap_or(u64::MAX);
            if recent >= max_per_hour {
                transaction.rollback().await.map_err(store_error)?;
                return Ok(EmailClaimOutcome::RateLimited);
            }
            let result = sqlx::query(
                "INSERT INTO gateway.email_log
                    (email_id, user_id, kind, subject_id, status, attempts, claimed_at, created_at)
                 VALUES ($1, $2, $3, $4, 'pending', 1, $5::timestamptz, $5::timestamptz)
                 ON CONFLICT (user_id, kind, subject_id) DO UPDATE
                    SET status = 'pending',
                        email_id = EXCLUDED.email_id,
                        attempts = gateway.email_log.attempts + 1,
                        claimed_at = EXCLUDED.claimed_at
                  WHERE gateway.email_log.attempts < $7
                    AND (gateway.email_log.status = 'failed'
                         OR (gateway.email_log.status = 'pending'
                             AND (gateway.email_log.claimed_at IS NULL
                                  OR gateway.email_log.claimed_at < $6::timestamptz)))",
            )
            .bind(&email_id)
            .bind(&user_id)
            .bind(&kind)
            .bind(&subject_id)
            .bind(&now)
            .bind(&stale_before)
            .bind(attempt_limit_i32(MAX_EMAIL_ATTEMPTS))
            .execute(&mut *transaction)
            .await
            .map_err(store_error)?;
            let claimed = result.rows_affected() > 0;
            transaction.commit().await.map_err(store_error)?;
            Ok(if claimed {
                EmailClaimOutcome::Claimed
            } else {
                EmailClaimOutcome::AlreadyClaimed
            })
        })
    }

    fn finish_email(
        &self,
        email_id: &str,
        status: &str,
        error: Option<&str>,
        now: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>> {
        let pool = self.pool.clone();
        let email_id = email_id.to_owned();
        let status = status.to_owned();
        let error = error.map(str::to_owned);
        let now = now.to_owned();
        Box::pin(async move {
            sqlx::query(
                "UPDATE gateway.email_log
                    SET status = $2, last_error = $3,
                        sent_at = CASE WHEN $2 = 'sent' THEN $4::timestamptz ELSE sent_at END
                  WHERE email_id = $1",
            )
            .bind(email_id)
            .bind(status)
            .bind(error)
            .bind(now)
            .execute(&pool)
            .await
            .map_err(store_error)?;
            Ok(())
        })
    }

    fn email_accepted(
        &self,
        user_id: &str,
        kind: &str,
        subject_id: &str,
    ) -> BoxFuture<Result<bool, AuthStoreError>> {
        let pool = self.pool.clone();
        let user_id = user_id.to_owned();
        let kind = kind.to_owned();
        let subject_id = subject_id.to_owned();
        Box::pin(async move {
            let status: Option<String> = sqlx::query_scalar(
                "SELECT status FROM gateway.email_log
                  WHERE user_id = $1 AND kind = $2 AND subject_id = $3",
            )
            .bind(user_id)
            .bind(kind)
            .bind(subject_id)
            .fetch_optional(&pool)
            .await
            .map_err(store_error)?;
            Ok(status.as_deref() == Some("sent"))
        })
    }

    fn count_recent_emails(
        &self,
        user_id: &str,
        kind: &str,
        since: &str,
        exclude_subject: Option<&str>,
    ) -> BoxFuture<Result<u64, AuthStoreError>> {
        let pool = self.pool.clone();
        let user_id = user_id.to_owned();
        let kind = kind.to_owned();
        let since = since.to_owned();
        let exclude = exclude_subject.map(str::to_owned);
        Box::pin(async move {
            let count: i64 = sqlx::query_scalar(
                "SELECT COUNT(*)
                   FROM gateway.email_log
                  WHERE user_id = $1 AND kind = $2 AND created_at >= $3::timestamptz
                    AND ($4::text IS NULL OR subject_id <> $4)",
            )
            .bind(user_id)
            .bind(kind)
            .bind(since)
            .bind(exclude)
            .fetch_one(&pool)
            .await
            .map_err(store_error)?;
            Ok(u64::try_from(count).unwrap_or(u64::MAX))
        })
    }

    fn set_preferences(
        &self,
        user_id: &str,
        preferences: NotificationPreferences,
        now: &str,
    ) -> BoxFuture<Result<(), AuthStoreError>> {
        let pool = self.pool.clone();
        let user_id = user_id.to_owned();
        let now = now.to_owned();
        Box::pin(async move {
            let mut transaction = pool.begin().await.map_err(store_error)?;
            for (kind, enabled) in [
                ("run_succeeded", preferences.run_succeeded),
                ("run_failed", preferences.run_failed),
                ("research_decided", preferences.research_decided),
            ] {
                sqlx::query(
                    "INSERT INTO gateway.email_preferences (user_id, kind, enabled, updated_at)
                     VALUES ($1, $2, $3, $4::timestamptz)
                     ON CONFLICT (user_id, kind)
                     DO UPDATE SET enabled = EXCLUDED.enabled, updated_at = EXCLUDED.updated_at",
                )
                .bind(&user_id)
                .bind(kind)
                .bind(enabled)
                .bind(&now)
                .execute(&mut *transaction)
                .await
                .map_err(store_error)?;
            }
            transaction.commit().await.map_err(store_error)?;
            Ok(())
        })
    }
}
