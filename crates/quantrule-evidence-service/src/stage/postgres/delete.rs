//! Stage deletion and retention checks for the Postgres stage store.
//!
//! Deletion is per profile: one profile removes only its own submission. The
//! shared row, artifact rows, and object keys are removed only when the last
//! submission leaves, and every statement of the transaction runs on its one
//! connection so a small pool cannot deadlock on a second acquisition.

use quantrule_api::{DatasetReferenceKind, Digest, ProfileId};
use quantrule_runtime::adapters::BoxFuture;

use super::super::store::{StageDeleteOutcome, StageDeletion, StageStoreError};
use super::{PgStageStore, digest};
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
            let locked: Option<(String, i64, String, Option<String>, i64)> = sqlx::query_as(
                "SELECT r.owner, r.lease_term, r.data_version, r.artifact_id,
                        (SELECT count(*)
                           FROM stage.submissions s2
                          WHERE s2.stage_run_id = r.stage_run_id)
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
            let Some((_owner, lease_term, data_version, artifact_id, submissions)) = locked else {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                return Ok(StageDeleteOutcome::Missing);
            };
            let lease_term = u64::try_from(lease_term).map_err(|error| {
                StageStoreError(format!("a stored stage lease term is malformed: {error}"))
            })?;
            if let Some(artifact_id) = artifact_id.as_deref() {
                let cited: bool = sqlx::query_scalar(
                    "SELECT EXISTS(
                         SELECT 1 FROM stage.artifact_references
                          WHERE artifact_id = $1
                     )",
                )
                .bind(artifact_id)
                .fetch_one(&mut *transaction)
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
            let reference_id = format!("stage:{stage_run_id}");
            sqlx::query(
                "DELETE FROM stage.submissions
                  WHERE profile_id = $1 AND stage_run_id = $2",
            )
            .bind(profile.as_str())
            .bind(&stage_run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let shared = submissions > 1;
            let mut hashes = Vec::new();
            let object_keys = if shared {
                // The shared row and its objects stay for the remaining
                // submitters. Only this profile's submission is gone.
                Vec::new()
            } else {
                hashes = sqlx::query_scalar(
                    "SELECT sha256 FROM stage.artifacts
                      WHERE stage_run_id = $1 ORDER BY sha256",
                )
                .bind(&stage_run_id)
                .fetch_all(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
                let stage_id = quantrule_api::StageRunId(digest(&stage_run_id, "id")?);
                super::super::objects::stage_object_keys(&stage_id, lease_term, &hashes)
            };
            if !shared {
                sqlx::query("DELETE FROM stage.runs WHERE stage_run_id = $1")
                    .bind(&stage_run_id)
                    .execute(&mut *transaction)
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
            }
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
            sqlx::query(
                "INSERT INTO runs.dataset_reference_releases
                     (profile_id, data_version, reference_id, kind)
                 VALUES ($1, $2, $3, 'stage')
                 ON CONFLICT (profile_id, data_version, reference_id)
                 DO UPDATE SET released_at = NULL, attempts = 0, last_error = NULL",
            )
            .bind(profile.as_str())
            .bind(&data_version)
            .bind(&reference_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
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
            let data_version = Digest::parse(&data_version).map_err(|error| {
                StageStoreError(format!("a stored stage data version is malformed: {error}"))
            })?;
            let releases = vec![DatasetReferenceRelease {
                profile,
                data_version,
                reference_id,
                kind: DatasetReferenceKind::Stage,
            }];
            Ok(StageDeleteOutcome::Deleted(StageDeletion {
                lease_term,
                stage_run_id: quantrule_api::StageRunId(digest(&stage_run_id, "id")?),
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
