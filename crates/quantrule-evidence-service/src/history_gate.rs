//! The cross-replica history gate.
//!
//! Run submission, research create, archive, and erase read a row and then
//! write the evidence record plus a dataset reference. The in-process mutex
//! serialises those sections inside one evidence process. Two replicas can
//! still interleave, so this gate adds a PostgreSQL session advisory lock around
//! the same critical sections. The memory gate preserves the contract for tests
//! and a database-less instance.

use std::sync::Arc;
use std::time::Duration;

use quantrule_runtime::adapters::BoxFuture;
use sqlx::PgPool;
use sqlx::pool::PoolConnection;
use sqlx::postgres::Postgres;

/// The advisory-lock key for run/research history changes.
const HISTORY_LOCK_KEY: i64 = 0x5152_4849_5354_4f31;

/// How long a waiter sleeps before trying the gate again.
const GATE_RETRY: Duration = Duration::from_millis(25);

/// Why the cross-replica history gate could not be taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryGateError(pub String);

impl std::fmt::Display for HistoryGateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for HistoryGateError {}

/// The exclusive gate shared by submission, create, archive, and erase.
pub trait HistoryGate: Send + Sync {
    /// Wait for the gate, or fail when the backing lock is unavailable.
    fn lock(&self) -> BoxFuture<Result<HistoryGateGuard, HistoryGateError>>;
}

enum GuardInner {
    Memory(tokio::sync::OwnedMutexGuard<()>),
    Postgres(PoolConnection<Postgres>),
}

/// One held history gate.
pub struct HistoryGateGuard {
    inner: Option<GuardInner>,
}

impl HistoryGateGuard {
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
}

impl Drop for HistoryGateGuard {
    fn drop(&mut self) {
        match self.inner.take() {
            Some(GuardInner::Memory(guard)) => drop(guard),
            Some(GuardInner::Postgres(mut connection)) => {
                // A dropped guard still releases the lock. The unlock runs on
                // the same session; closing the connection is the fallback.
                std::mem::drop(tokio::spawn(async move {
                    let _ = sqlx::query("SELECT pg_advisory_unlock($1)")
                        .bind(HISTORY_LOCK_KEY)
                        .execute(&mut *connection)
                        .await;
                }));
            }
            None => {}
        }
    }
}

/// The in-process gate, used by tests and a database-less instance.
#[derive(Debug, Clone, Default)]
pub struct MemoryHistoryGate {
    inner: Arc<tokio::sync::Mutex<()>>,
}

impl HistoryGate for MemoryHistoryGate {
    fn lock(&self) -> BoxFuture<Result<HistoryGateGuard, HistoryGateError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move { Ok(HistoryGateGuard::memory(inner.lock_owned().await)) })
    }
}

/// The PostgreSQL advisory gate, used by every evidence replica.
#[derive(Debug, Clone)]
pub struct PgHistoryGate {
    pool: PgPool,
}

impl PgHistoryGate {
    /// Build the gate over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl HistoryGate for PgHistoryGate {
    fn lock(&self) -> BoxFuture<Result<HistoryGateGuard, HistoryGateError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            loop {
                let mut connection = pool
                    .acquire()
                    .await
                    .map_err(|error| HistoryGateError(error.to_string()))?;
                // Try without waiting on the server: a waiter must not hold a
                // pooled connection while the holder needs one for gated work.
                let acquired: bool = sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
                    .bind(HISTORY_LOCK_KEY)
                    .fetch_one(&mut *connection)
                    .await
                    .map_err(|error| HistoryGateError(error.to_string()))?;
                if acquired {
                    return Ok(HistoryGateGuard::postgres(connection));
                }
                drop(connection);
                tokio::time::sleep(GATE_RETRY).await;
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_memory_gate_serializes_and_releases() {
        let gate = MemoryHistoryGate::default();
        let first = gate.lock().await.expect("the first lock");
        assert!(
            tokio::time::timeout(Duration::from_millis(10), gate.lock())
                .await
                .is_err(),
            "a second holder must wait"
        );
        drop(first);
        assert!(gate.lock().await.is_ok(), "the gate releases on drop");
    }
}
