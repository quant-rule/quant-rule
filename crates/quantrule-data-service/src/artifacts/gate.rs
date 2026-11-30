//! The cross-replica artifact object gate.
//!
//! Artifact registration writes bytes and then a catalog row; collection
//! deletes the row and then the bytes. A process-local mutex orders those two
//! paths inside one replica. This gate adds a PostgreSQL session advisory lock
//! around both, so a second data replica waits instead of deleting an object
//! that a concurrent registration has just decided to keep. The memory gate
//! preserves the same contract for tests and a database-less instance.

use std::sync::Arc;

use quantrule_runtime::adapters::BoxFuture;
use sqlx::PgPool;
use sqlx::pool::PoolConnection;
use sqlx::postgres::Postgres;

/// The advisory-lock key for artifact registration and collection.
const ARTIFACT_OBJECT_LOCK_KEY: i64 = 0x5152_4154_4946_4143;

/// Why the artifact object gate could not be taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactGateError(pub String);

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

enum GuardInner {
    Memory(tokio::sync::OwnedMutexGuard<()>),
    Postgres(PoolConnection<Postgres>),
}

/// One held artifact object gate.
pub struct ArtifactGateGuard {
    inner: Option<GuardInner>,
}

impl ArtifactGateGuard {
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
    pub async fn release(mut self) -> Result<(), ArtifactGateError> {
        match self.inner.take() {
            Some(GuardInner::Memory(guard)) => {
                drop(guard);
                Ok(())
            }
            Some(GuardInner::Postgres(mut connection)) => {
                sqlx::query("SELECT pg_advisory_unlock($1)")
                    .bind(ARTIFACT_OBJECT_LOCK_KEY)
                    .execute(&mut *connection)
                    .await
                    .map_err(|error| ArtifactGateError(error.to_string()))?;
                Ok(())
            }
            None => Ok(()),
        }
    }
}

impl Drop for ArtifactGateGuard {
    fn drop(&mut self) {
        if let Some(GuardInner::Postgres(mut connection)) = self.inner.take() {
            // A dropped guard still releases the lock. The unlock runs on the
            // same session; closing the connection is the fallback.
            std::mem::drop(tokio::spawn(async move {
                let _ = sqlx::query("SELECT pg_advisory_unlock($1)")
                    .bind(ARTIFACT_OBJECT_LOCK_KEY)
                    .execute(&mut *connection)
                    .await;
            }));
        }
    }
}

/// The in-process gate, used by tests and a database-less instance.
#[derive(Debug, Clone, Default)]
pub struct MemoryArtifactGate {
    inner: Arc<tokio::sync::Mutex<()>>,
}

impl ArtifactObjectGate for MemoryArtifactGate {
    fn lock(&self) -> BoxFuture<Result<ArtifactGateGuard, ArtifactGateError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move { Ok(ArtifactGateGuard::memory(inner.lock_owned().await)) })
    }
}

/// The PostgreSQL advisory gate, used by every data replica.
#[derive(Debug, Clone)]
pub struct PgArtifactGate {
    pool: PgPool,
}

impl PgArtifactGate {
    /// Build the gate over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ArtifactObjectGate for PgArtifactGate {
    fn lock(&self) -> BoxFuture<Result<ArtifactGateGuard, ArtifactGateError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let mut connection = pool
                .acquire()
                .await
                .map_err(|error| ArtifactGateError(error.to_string()))?;
            sqlx::query("SELECT pg_advisory_lock($1)")
                .bind(ARTIFACT_OBJECT_LOCK_KEY)
                .execute(&mut *connection)
                .await
                .map_err(|error| ArtifactGateError(error.to_string()))?;
            Ok(ArtifactGateGuard::postgres(connection))
        })
    }
}
