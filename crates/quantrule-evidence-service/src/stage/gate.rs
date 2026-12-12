//! The cross-replica stage gate.
//!
//! The in-process mutex serialised recording, explicit delete, and retention
//! inside one evidence process. That is not enough when the evidence service
//! runs two replicas: the purger can delete a blob after the recorder's
//! reference check and before its row commits. This gate adds a PostgreSQL
//! session advisory lock around the same three critical sections, so a second
//! replica waits instead of interleaving. The memory gate preserves the same
//! contract for tests and a local instance.

use std::sync::Arc;
use std::time::Duration;

use quantrule_runtime::adapters::BoxFuture;
use sqlx::PgPool;
use sqlx::pool::PoolConnection;
use sqlx::postgres::Postgres;

/// The advisory-lock key for stage recording and retention.
const STAGE_RETENTION_LOCK_KEY: i64 = 0x5152_5354_4147_4531;

/// How long a waiter sleeps before trying the gate again.
///
/// The waiter releases its pooled connection before sleeping, so a blocked
/// gate never pins the connection the lock holder needs for gated DB work.
const GATE_RETRY: Duration = Duration::from_millis(25);

/// Why the cross-replica stage gate could not be taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageGateError(pub String);

impl std::fmt::Display for StageGateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for StageGateError {}

/// The exclusive stage gate shared by the record, delete, and retention paths.
pub trait StageGate: Send + Sync {
    /// Wait for the gate, or fail when the backing lock is unavailable.
    fn lock(&self) -> BoxFuture<Result<StageGateGuard, StageGateError>>;
}

enum GuardInner {
    Memory(tokio::sync::OwnedMutexGuard<()>),
    Postgres(PoolConnection<Postgres>),
}

/// One held stage gate.
pub struct StageGateGuard {
    inner: Option<GuardInner>,
}

impl StageGateGuard {
    fn memory(guard: tokio::sync::OwnedMutexGuard<()>) -> Self {
        Self {
            inner: Some(GuardInner::Memory(guard)),
        }
    }

    fn postgres(connection: PoolConnection<Postgres>) -> Self {
        Self {
            inner: Some(GuardInner::Postgres(connection)),
        }
    }

    /// Release the backing lock before the guard is dropped.
    ///
    /// # Errors
    ///
    /// Returns the database error when the advisory unlock fails. Dropping the
    /// connection releases the session lock in every case.
    pub async fn release(mut self) -> Result<(), StageGateError> {
        match self.inner.take() {
            Some(GuardInner::Memory(guard)) => {
                drop(guard);
                Ok(())
            }
            Some(GuardInner::Postgres(mut connection)) => {
                sqlx::query("SELECT pg_advisory_unlock($1)")
                    .bind(STAGE_RETENTION_LOCK_KEY)
                    .execute(&mut *connection)
                    .await
                    .map_err(|error| StageGateError(error.to_string()))?;
                Ok(())
            }
            None => Ok(()),
        }
    }
}

impl Drop for StageGateGuard {
    fn drop(&mut self) {
        if let Some(GuardInner::Postgres(mut connection)) = self.inner.take() {
            // A dropped guard still releases the lock. The unlock runs on the
            // same session; closing the connection is the fallback.
            std::mem::drop(tokio::spawn(async move {
                let _ = sqlx::query("SELECT pg_advisory_unlock($1)")
                    .bind(STAGE_RETENTION_LOCK_KEY)
                    .execute(&mut *connection)
                    .await;
            }));
        }
    }
}

/// The in-process gate, used by tests and a database-less instance.
#[derive(Debug, Clone, Default)]
pub struct MemoryStageGate {
    inner: Arc<tokio::sync::Mutex<()>>,
}

impl StageGate for MemoryStageGate {
    fn lock(&self) -> BoxFuture<Result<StageGateGuard, StageGateError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move { Ok(StageGateGuard::memory(inner.lock_owned().await)) })
    }
}

/// The PostgreSQL advisory gate, used by every evidence replica.
#[derive(Debug, Clone)]
pub struct PgStageGate {
    pool: PgPool,
}

impl PgStageGate {
    /// Build the gate over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl StageGate for PgStageGate {
    fn lock(&self) -> BoxFuture<Result<StageGateGuard, StageGateError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            loop {
                let mut connection = pool
                    .acquire()
                    .await
                    .map_err(|error| StageGateError(error.to_string()))?;
                // Try the lock without waiting on the server. A waiter must not
                // hold a pooled connection while the holder needs one for its
                // own gated work (the pool is capped at eight).
                let acquired: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
                    .bind(STAGE_RETENTION_LOCK_KEY)
                    .fetch_one(&mut *connection)
                    .await
                    .map_err(|error| StageGateError(error.to_string()))?;
                if acquired {
                    return Ok(StageGateGuard::postgres(connection));
                }
                drop(connection);
                tokio::time::sleep(GATE_RETRY).await;
            }
        })
    }
}
