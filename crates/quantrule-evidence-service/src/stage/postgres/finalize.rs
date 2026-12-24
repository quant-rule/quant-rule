//! Stage completion, failure, and cancellation operations for the Postgres stage store.

use quantrule_api::{ProfileId, StageArtifact};
use quantrule_runtime::adapters::BoxFuture;

use super::super::store::{StageCancelOutcome, StageRecord, StageStoreError, validate_artifact};
use super::{PgStageStore, insert_artifacts, load_stage};

impl PgStageStore {
    pub(super) fn pg_complete(
        &self,
        stage_run_id: String,
        term: u64,
        artifact: StageArtifact,
    ) -> BoxFuture<Result<StageRecord, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_artifact(&artifact)?;
            let term = i64::try_from(term)
                .map_err(|_| StageStoreError("a stage lease term does not fit".to_owned()))?;
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            // The term is the fence: a stale worker cannot write the artifact
            // set of a later attempt.
            let updated = sqlx::query(
                "UPDATE stage.runs
                    SET status = 'succeeded', artifact_id = $2, finished_at = now(),
                        lease_holder = NULL, lease_expires_at = NULL
                  WHERE stage_run_id = $1 AND status = 'running' AND lease_term = $3",
            )
            .bind(&stage_run_id)
            .bind(artifact.artifact_id.to_string())
            .bind(term)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if updated.rows_affected() == 0 {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                return load_stage(&pool, None, &stage_run_id)
                    .await?
                    .ok_or_else(|| StageStoreError(format!("stage {stage_run_id} is unknown")));
            }
            insert_artifacts(&mut transaction, &stage_run_id, &artifact).await?;
            sqlx::query("DELETE FROM stage.outbox WHERE stage_run_id = $1")
                .bind(&stage_run_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            load_stage(&pool, None, &stage_run_id)
                .await?
                .ok_or_else(|| StageStoreError(format!("stage {stage_run_id} is unknown")))
        })
    }

    pub(super) fn pg_fail(
        &self,
        stage_run_id: String,
        term: u64,
        error: String,
    ) -> BoxFuture<Result<StageRecord, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let term = i64::try_from(term)
                .map_err(|_| StageStoreError("a stage lease term does not fit".to_owned()))?;
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let updated = sqlx::query(
                "UPDATE stage.runs
                    SET status = 'failed', error = $2, finished_at = now(),
                        lease_holder = NULL, lease_expires_at = NULL
                  WHERE stage_run_id = $1 AND status = 'running' AND lease_term = $3",
            )
            .bind(&stage_run_id)
            .bind(&error)
            .bind(term)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if updated.rows_affected() == 1 {
                sqlx::query("DELETE FROM stage.outbox WHERE stage_run_id = $1")
                    .bind(&stage_run_id)
                    .execute(&mut *transaction)
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
            }
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            load_stage(&pool, None, &stage_run_id)
                .await?
                .ok_or_else(|| StageStoreError(format!("stage {stage_run_id} is unknown")))
        })
    }

    pub(super) fn pg_cancel(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<StageCancelOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let Some(record) = load_stage(&pool, Some(profile.as_str()), &stage_run_id).await?
            else {
                return Ok(StageCancelOutcome::Missing);
            };
            // Only the stage owner may cancel a shared stage. A co-submitter
            // receives a conflict just like a run co-submitter.
            if record.owner != profile.as_str() || !record.state.is_cancellable() {
                return Ok(StageCancelOutcome::Conflict(record));
            }
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let updated = sqlx::query(
                "UPDATE stage.runs
                    SET status = 'cancelled', finished_at = now(),
                        lease_holder = NULL, lease_expires_at = NULL
                  WHERE stage_run_id = $1 AND status IN ('queued', 'running')",
            )
            .bind(&stage_run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if updated.rows_affected() == 1 {
                sqlx::query("DELETE FROM stage.outbox WHERE stage_run_id = $1")
                    .bind(&stage_run_id)
                    .execute(&mut *transaction)
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
            }
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let record = load_stage(&pool, Some(profile.as_str()), &stage_run_id)
                .await?
                .ok_or_else(|| {
                    StageStoreError("the stage vanished after cancellation".to_owned())
                })?;
            if updated.rows_affected() == 1 {
                Ok(StageCancelOutcome::Cancelled(record))
            } else {
                Ok(StageCancelOutcome::Conflict(record))
            }
        })
    }
}
