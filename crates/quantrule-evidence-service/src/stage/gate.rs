//! The cross-replica stage gate.
//!
//! The in-process mutex serialised recording, explicit delete, and retention
//! inside one evidence process. That is not enough when the evidence service
//! runs two replicas: the purger can delete a blob after the recorder's
//! reference check and before its row commits. This gate adds a PostgreSQL
//! session advisory lock around the same three critical sections, so a second
//! replica waits instead of interleaving. The memory gate preserves the same
//! contract for tests and a local instance.

use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::adapters::postgres::{
    Acquisition, AdvisoryGate, AdvisoryGateError, AdvisoryGateGuard, MemoryGate,
};
use sqlx::PgPool;

/// The advisory-lock key for stage recording and retention.
const STAGE_RETENTION_LOCK_KEY: i64 = 0x5152_5354_4147_4531;

/// Why the cross-replica stage gate could not be taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageGateError(pub String);

impl From<AdvisoryGateError> for StageGateError {
    fn from(error: AdvisoryGateError) -> Self {
        Self(error.0)
    }
}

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

/// One held stage gate.
pub struct StageGateGuard(AdvisoryGateGuard);

impl StageGateGuard {
    /// Release the backing lock before the guard is dropped.
    ///
    /// # Errors
    ///
    /// Returns the database error when the advisory unlock fails. Dropping the
    /// connection releases the session lock in every case.
    pub async fn release(self) -> Result<(), StageGateError> {
        self.0.release().await.map_err(StageGateError::from)
    }
}

/// The in-process gate, used by tests and a database-less instance.
#[derive(Debug, Clone, Default)]
pub struct MemoryStageGate {
    inner: MemoryGate,
}

impl StageGate for MemoryStageGate {
    fn lock(&self) -> BoxFuture<Result<StageGateGuard, StageGateError>> {
        let inner = self.inner.clone();
        Box::pin(async move { Ok(StageGateGuard(inner.lock().await)) })
    }
}

/// The PostgreSQL advisory gate, used by every evidence replica.
#[derive(Debug, Clone)]
pub struct PgStageGate {
    inner: AdvisoryGate,
}

impl PgStageGate {
    /// Build the gate over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self {
            inner: AdvisoryGate::new(pool, STAGE_RETENTION_LOCK_KEY, Acquisition::TryWithRetry),
        }
    }
}

impl StageGate for PgStageGate {
    fn lock(&self) -> BoxFuture<Result<StageGateGuard, StageGateError>> {
        let inner = self.inner.clone();
        Box::pin(async move {
            inner
                .lock()
                .await
                .map(StageGateGuard)
                .map_err(StageGateError::from)
        })
    }
}
