//! The Postgres stage-artifact reference store.
//!
//! A computed signal or a promoted run cites the model stage artifact it read.
//! The row lives beside the stage schema, so stage delete and retention can
//! decide whether the artifact is still promised without reading another
//! service's schema.

use quantrule_api::{Digest, ProfileId};
use quantrule_runtime::adapters::BoxFuture;

use super::postgres::PgStageStore;
use super::store::{StageArtifactReferenceKind, StageStoreError};

impl PgStageStore {
    pub(crate) fn pg_add_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
        kind: StageArtifactReferenceKind,
    ) -> BoxFuture<Result<u64, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            sqlx::query(
                "INSERT INTO stage.artifact_references
                     (profile_id, artifact_id, reference_id, kind)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (profile_id, artifact_id, reference_id) DO NOTHING",
            )
            .bind(profile.as_str())
            .bind(artifact_id.to_string())
            .bind(reference_id)
            .bind(kind.as_str())
            .execute(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let count: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM stage.artifact_references
                  WHERE profile_id = $1 AND artifact_id = $2",
            )
            .bind(profile.as_str())
            .bind(artifact_id.to_string())
            .fetch_one(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            Ok(u64::try_from(count).unwrap_or(u64::MAX))
        })
    }

    pub(crate) fn pg_release_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<u64, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            sqlx::query(
                "DELETE FROM stage.artifact_references
                  WHERE profile_id = $1 AND artifact_id = $2 AND reference_id = $3",
            )
            .bind(profile.as_str())
            .bind(artifact_id.to_string())
            .bind(reference_id)
            .execute(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let count: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM stage.artifact_references
                  WHERE profile_id = $1 AND artifact_id = $2",
            )
            .bind(profile.as_str())
            .bind(artifact_id.to_string())
            .fetch_one(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            Ok(u64::try_from(count).unwrap_or(u64::MAX))
        })
    }
}
