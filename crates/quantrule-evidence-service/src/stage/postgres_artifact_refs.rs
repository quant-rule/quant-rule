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
    pub(crate) fn pg_artifact_referenced(
        &self,
        sha256: Digest,
    ) -> BoxFuture<Result<bool, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM stage.artifacts WHERE sha256 = $1)")
                .bind(sha256.as_hex())
                .fetch_one(&pool)
                .await
                .map_err(|error| StageStoreError(error.to_string()))
        })
    }

    pub(crate) fn pg_artifact_cited(
        &self,
        artifact_id: Digest,
    ) -> BoxFuture<Result<bool, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            sqlx::query_scalar(
                "SELECT EXISTS(SELECT 1 FROM stage.artifact_references WHERE artifact_id = $1)",
            )
            .bind(artifact_id.to_string())
            .fetch_one(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))
        })
    }

    pub(crate) fn pg_add_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
        kind: StageArtifactReferenceKind,
    ) -> BoxFuture<Result<u64, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            // Lock the stage row while the citation is inserted. A delete/TTL
            // waits on the same row, so either the citation exists before the
            // delete checks it or the insert sees that the stage is gone.
            let exists: Option<(String,)> = sqlx::query_as(
                "SELECT r.artifact_id
                   FROM stage.runs r
                   JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                  WHERE s.profile_id = $1 AND r.artifact_id = $2
                  FOR UPDATE OF r",
            )
            .bind(profile.as_str())
            .bind(artifact_id.to_string())
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if exists.is_none() {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                return Ok(0);
            }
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
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let count: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM stage.artifact_references
                  WHERE profile_id = $1 AND artifact_id = $2",
            )
            .bind(profile.as_str())
            .bind(artifact_id.to_string())
            .fetch_one(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            transaction
                .commit()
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
