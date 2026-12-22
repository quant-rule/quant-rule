//! The cross-replica artifact object gate.
//!
//! Artifact registration writes bytes and then a catalog row; collection
//! deletes the row and then the bytes. A process-local mutex orders those two
//! paths inside one replica. This gate adds a PostgreSQL session advisory lock
//! around both, so a second data replica waits instead of deleting an object
//! that a concurrent registration has just decided to keep. The memory gate
//! preserves the same contract for tests and a database-less instance.

use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::adapters::postgres::{
    Acquisition, AdvisoryGate, AdvisoryGateError, AdvisoryGateGuard, MemoryGate,
};
use sqlx::PgPool;

/// The advisory-lock key for artifact registration and collection.
const ARTIFACT_OBJECT_LOCK_KEY: i64 = 0x5152_4154_4946_4143;

/// Why the artifact object gate could not be taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactGateError(pub String);

impl From<AdvisoryGateError> for ArtifactGateError {
    fn from(error: AdvisoryGateError) -> Self {
        Self(error.0)
    }
}

impl std::fmt::Display for ArtifactGateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ArtifactGateError {}

/// The exclusive artifact object gate.
pub trait ArtifactObjectGate: Send + Sync {
    /// Wait for the gate, or fail when the backing lock is unavailable.
    fn lock(&self) -> BoxFuture<Result<ArtifactGateGuard, ArtifactGateError>>;
}

/// One held artifact object gate.
pub struct ArtifactGateGuard(AdvisoryGateGuard);

impl ArtifactGateGuard {
    /// Release the backing lock before the guard is dropped.
    ///
    /// # Errors
    ///
    /// Returns the database error when the advisory unlock fails. Dropping the
    /// connection releases the session lock in every case.
    pub async fn release(self) -> Result<(), ArtifactGateError> {
        self.0.release().await.map_err(ArtifactGateError::from)
    }
}

/// The in-process gate, used by tests and a database-less instance.
#[derive(Debug, Clone, Default)]
pub struct MemoryArtifactGate {
    inner: MemoryGate,
}

impl ArtifactObjectGate for MemoryArtifactGate {
    fn lock(&self) -> BoxFuture<Result<ArtifactGateGuard, ArtifactGateError>> {
        let inner = self.inner.clone();
        Box::pin(async move { Ok(ArtifactGateGuard(inner.lock().await)) })
    }
}

/// The PostgreSQL advisory gate, used by every data replica.
#[derive(Debug, Clone)]
pub struct PgArtifactGate {
    inner: AdvisoryGate,
}

impl PgArtifactGate {
    /// Build the gate over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self {
            inner: AdvisoryGate::new(pool, ARTIFACT_OBJECT_LOCK_KEY, Acquisition::Blocking),
        }
    }
}

impl ArtifactObjectGate for PgArtifactGate {
    fn lock(&self) -> BoxFuture<Result<ArtifactGateGuard, ArtifactGateError>> {
        let inner = self.inner.clone();
        Box::pin(async move {
            inner
                .lock()
                .await
                .map(ArtifactGateGuard)
                .map_err(ArtifactGateError::from)
        })
    }
}
