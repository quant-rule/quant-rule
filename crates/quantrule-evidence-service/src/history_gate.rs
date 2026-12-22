//! The cross-replica history gate.
//!
//! Run submission, research create, archive, and erase read a row and then
//! write the evidence record plus a dataset reference. The in-process mutex
//! serialises those sections inside one evidence process. Two replicas can
//! still interleave, so this gate adds a PostgreSQL session advisory lock around
//! the same critical sections. The memory gate preserves the contract for tests
//! and a database-less instance.

use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::adapters::postgres::{
    Acquisition, AdvisoryGate, AdvisoryGateError, AdvisoryGateGuard, MemoryGate,
};
use sqlx::PgPool;

/// The advisory-lock key for run/research history changes.
const HISTORY_LOCK_KEY: i64 = 0x5152_4849_5354_4f31;

/// Why the cross-replica history gate could not be taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryGateError(pub String);

impl From<AdvisoryGateError> for HistoryGateError {
    fn from(error: AdvisoryGateError) -> Self {
        Self(error.0)
    }
}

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

/// One held history gate.
pub struct HistoryGateGuard(AdvisoryGateGuard);

impl HistoryGateGuard {
    /// Release the backing lock before the guard is dropped.
    ///
    /// # Errors
    ///
    /// Returns the database error when the advisory unlock fails.
    pub async fn release(self) -> Result<(), HistoryGateError> {
        self.0.release().await.map_err(HistoryGateError::from)
    }
}

/// The in-process gate, used by tests and a database-less instance.
#[derive(Debug, Clone, Default)]
pub struct MemoryHistoryGate {
    inner: MemoryGate,
}

impl HistoryGate for MemoryHistoryGate {
    fn lock(&self) -> BoxFuture<Result<HistoryGateGuard, HistoryGateError>> {
        let inner = self.inner.clone();
        Box::pin(async move { Ok(HistoryGateGuard(inner.lock().await)) })
    }
}

/// The PostgreSQL advisory gate, used by every evidence replica.
#[derive(Debug, Clone)]
pub struct PgHistoryGate {
    inner: AdvisoryGate,
}

impl PgHistoryGate {
    /// Build the gate over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self {
            inner: AdvisoryGate::new(pool, HISTORY_LOCK_KEY, Acquisition::TryWithRetry),
        }
    }
}

impl HistoryGate for PgHistoryGate {
    fn lock(&self) -> BoxFuture<Result<HistoryGateGuard, HistoryGateError>> {
        let inner = self.inner.clone();
        Box::pin(async move {
            inner
                .lock()
                .await
                .map(HistoryGateGuard)
                .map_err(HistoryGateError::from)
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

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
