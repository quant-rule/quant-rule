//! Stage deletion and retention checks for the Postgres stage store.

use quantrule_api::{DatasetReferenceKind, Digest, ProfileId};
use quantrule_runtime::adapters::BoxFuture;

use super::super::store::{StageDeleteOutcome, StageDeletion, StageStoreError};
use super::{PgStageStore, load_stage};
use crate::runs::DatasetReferenceRelease;

impl PgStageStore {
    pub(super) fn pg_delete(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<StageDeleteOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            // Lock the stage row for the whole check-and-delete. A concurrent
            // citation insert locks the same row in `pg_add_artifact_reference`,
            // so the two transactions order: either the citation is visible to
            // the check or the insert sees the stage is gone.
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let locked: Option<(String,)> = sqlx::query_as(
                "SELECT r.stage_run_id
                   FROM stage.runs r
                   JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                  WHERE s.profile_id = $1 AND r.stage_run_id = $2
                  FOR UPDATE OF r",
            )
            .bind(profile.as_str())
            .bind(&stage_run_id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if locked.is_none() {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                return Ok(StageDeleteOutcome::Missing);
            }
            let Some(record) = load_stage(&pool, Some(profile.as_str()), &stage_run_id).await?
            else {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                return Ok(StageDeleteOutcome::Missing);
            };
            if let Some(artifact) = record.artifact.as_ref() {
                let cited: bool = sqlx::query_scalar(
                    "SELECT EXISTS(
                         SELECT 1 FROM stage.artifact_references
                          WHERE artifact_id = $1
                     )",
                )
                .bind(artifact.artifact_id.to_string())
                .fetch_one(&pool)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
                if cited {
                    transaction
                        .rollback()
                        .await
                        .map_err(|error| StageStoreError(error.to_string()))?;
                    return Ok(StageDeleteOutcome::Protected);
                }
            }
            let hashes: Vec<String> = sqlx::query_scalar(
                "SELECT sha256 FROM stage.artifacts
                  WHERE stage_run_id = $1 ORDER BY sha256",
            )
            .bind(&stage_run_id)
            .fetch_all(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let profiles: Vec<String> = sqlx::query_scalar(
                "SELECT profile_id FROM stage.submissions
                  WHERE stage_run_id = $1 ORDER BY profile_id",
            )
            .bind(&stage_run_id)
            .fetch_all(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let data_version = record.provenance.data_version.clone();
            let reference_id = format!("stage:{stage_run_id}");
            let object_keys = super::super::objects::stage_object_keys(
                &record.stage_run_id,
                record.lease_term,
                &hashes,
            );
            sqlx::query("DELETE FROM stage.runs WHERE stage_run_id = $1")
                .bind(&stage_run_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            sqlx::query(
                "INSERT INTO stage.retention_events
                     (profile_id, kind, record_id, action, reason, bytes, object_keys)
                 VALUES ($1, 'stage', $2, 'erase', 'operator.erase', 0, $3)",
            )
            .bind(profile.as_str())
            .bind(&stage_run_id)
            .bind(&object_keys)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            for owner in &profiles {
                sqlx::query(
                    "INSERT INTO runs.dataset_reference_releases
                         (profile_id, data_version, reference_id, kind)
                     VALUES ($1, $2, $3, 'stage')
                     ON CONFLICT (profile_id, data_version, reference_id) DO NOTHING",
                )
                .bind(owner)
                .bind(data_version.to_string())
                .bind(&reference_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            }
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let artifact_hashes = hashes
                .into_iter()
                .map(|hash| {
                    Digest::parse(&hash).map_err(|error| {
                        StageStoreError(format!(
                            "a stored stage artifact hash is malformed: {error}"
                        ))
                    })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let releases = profiles
                .into_iter()
                .map(|owner| {
                    Ok(DatasetReferenceRelease {
                        profile: ProfileId::parse(&owner).map_err(|error| {
                            StageStoreError(format!("a stored stage profile is malformed: {error}"))
                        })?,
                        data_version: data_version.clone(),
                        reference_id: reference_id.clone(),
                        kind: DatasetReferenceKind::Stage,
                    })
                })
                .collect::<Result<Vec<_>, StageStoreError>>()?;
            Ok(StageDeleteOutcome::Deleted(StageDeletion {
                lease_term: record.lease_term,
                stage_run_id: record.stage_run_id,
                artifact_hashes,
                releases,
            }))
        })
    }

    pub(super) fn pg_artifact_referenced(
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
}
