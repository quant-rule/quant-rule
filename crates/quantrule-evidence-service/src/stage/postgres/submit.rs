//! Stage submission and lookup operations for the Postgres stage store.

use quantrule_api::{Digest, ProfileId, StageInput, StageKind, StageRunSummary, StageState};
use quantrule_runtime::adapters::BoxFuture;

use super::super::store::{
    NewStageRun, StageCreateOutcome, StageRecord, StageStoreError, validate_new_stage,
};
use super::{PgStageStore, digest, kind, load_stage, state};

impl PgStageStore {
    pub(super) fn pg_create(
        &self,
        profile: ProfileId,
        run: NewStageRun,
    ) -> BoxFuture<Result<StageCreateOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_new_stage(&run)?;
            let stage_run_id = run.stage_run_id.to_string();
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let inserted = sqlx::query(
                "INSERT INTO stage.runs
                     (stage_run_id, kind, status, owner, config_id, input_kind,
                      input_digest, data_version, config_hash, model_version,
                      image_digest, submitted_at)
                 VALUES ($1, $2, 'queued', $3, $4, $5, $6, $7, $8, $9, $10,
                         $11::timestamptz)
                 ON CONFLICT (stage_run_id) DO NOTHING",
            )
            .bind(&stage_run_id)
            .bind(run.kind.as_str())
            .bind(&run.owner)
            .bind(&run.config_id)
            .bind(run.input.label())
            .bind(run.input.digest().to_string())
            .bind(run.provenance.data_version.to_string())
            .bind(run.provenance.config_hash.to_string())
            .bind(&run.provenance.model_version)
            .bind(run.provenance.image_digest.to_string())
            .bind(&run.submitted_at)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let created = inserted.rows_affected() == 1;
            if let StageInput::ModelArtifacts {
                model_artifact_ids, ..
            } = &run.input
            {
                for (ordinal, artifact_id) in model_artifact_ids.iter().enumerate() {
                    sqlx::query(
                        "INSERT INTO stage.selection_artifacts
                             (stage_run_id, ordinal, model_artifact_id)
                         VALUES ($1, $2, $3)
                         ON CONFLICT (stage_run_id, ordinal) DO NOTHING",
                    )
                    .bind(&stage_run_id)
                    .bind(i32::try_from(ordinal).map_err(|_| {
                        StageStoreError("the model selection is too large".to_owned())
                    })?)
                    .bind(artifact_id.to_string())
                    .execute(&mut *transaction)
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                }
            }
            sqlx::query(
                "INSERT INTO stage.submissions (profile_id, stage_run_id, submitted_at)
                 VALUES ($1, $2, $3::timestamptz) ON CONFLICT DO NOTHING",
            )
            .bind(profile.as_str())
            .bind(&stage_run_id)
            .bind(&run.submitted_at)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            // The request intent commits with the stage row. A repeated
            // submission re-arms an unfinished stage so a lost publish is
            // recovered without a second execution; a terminal stage is never
            // re-armed.
            sqlx::query(
                "INSERT INTO stage.outbox (stage_run_id, routing_key)
                 SELECT $1, 'stage.requested'
                  WHERE EXISTS (
                      SELECT 1 FROM stage.runs
                       WHERE stage_run_id = $1
                         AND status IN ('queued', 'running')
                  )
                 ON CONFLICT (stage_run_id, routing_key) DO NOTHING",
            )
            .bind(&stage_run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            sqlx::query(
                "UPDATE stage.outbox SET published_at = NULL, last_error = NULL
                  WHERE stage_run_id = $1 AND routing_key = 'stage.requested'
                    AND published_at IS NOT NULL
                    AND EXISTS (
                        SELECT 1 FROM stage.runs
                         WHERE stage_run_id = $1
                           AND status IN ('queued', 'running')
                    )",
            )
            .bind(&stage_run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            transaction
                .commit()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let record = load_stage(&pool, Some(profile.as_str()), &stage_run_id)
                .await?
                .ok_or_else(|| StageStoreError("the stage vanished after submission".to_owned()))?;
            Ok(if created {
                StageCreateOutcome::Created(record)
            } else {
                StageCreateOutcome::Existing(record)
            })
        })
    }

    pub(super) fn pg_list(
        &self,
        profile: ProfileId,
        kind_filter: Option<StageKind>,
        status: Option<StageState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<StageRunSummary>, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit).unwrap_or(i64::MAX);
            let kind_filter = kind_filter.map(|kind| kind.as_str().to_owned());
            let status = status.map(|status| status.as_str().to_owned());
            let rows: Vec<(String, String, String, String, String, Option<String>, bool)> =
                sqlx::query_as(
                    "SELECT r.stage_run_id, r.kind, r.status, r.config_id,
                            to_char(r.submitted_at AT TIME ZONE 'UTC',
                                    'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                            r.artifact_id,
                            EXISTS(SELECT 1 FROM stage.artifact_references ref
                                    WHERE ref.artifact_id = r.artifact_id)
                       FROM stage.runs r
                       JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                      WHERE s.profile_id = $1
                        AND ($2::text IS NULL OR r.kind = $2)
                        AND ($3::text IS NULL OR r.status = $3)
                      ORDER BY r.submitted_at DESC, r.stage_run_id ASC LIMIT $4",
                )
                .bind(profile.as_str())
                .bind(kind_filter)
                .bind(status)
                .bind(limit)
                .fetch_all(&pool)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            rows.into_iter()
                .map(
                    |(
                        stage_run_id,
                        kind_value,
                        state_value,
                        config_id,
                        submitted_at,
                        artifact_id,
                        cited,
                    )| {
                        Ok(StageRunSummary {
                            stage_run_id: quantrule_api::StageRunId(digest(&stage_run_id, "id")?),
                            kind: kind(&kind_value)?,
                            state: state(&state_value)?,
                            config_id,
                            submitted_at,
                            artifact_id: artifact_id
                                .map(|value| digest(&value, "artifact id"))
                                .transpose()?,
                            cited,
                            evidence: false,
                        })
                    },
                )
                .collect()
        })
    }

    pub(super) fn pg_get(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move { load_stage(&pool, Some(profile.as_str()), &stage_run_id).await })
    }

    pub(super) fn pg_get_any(
        &self,
        stage_run_id: String,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move { load_stage(&pool, None, &stage_run_id).await })
    }

    pub(super) fn pg_find_by_artifact(
        &self,
        profile: ProfileId,
        kind: StageKind,
        artifact_id: Digest,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let id: Option<String> = sqlx::query_scalar(
                "SELECT r.stage_run_id
                   FROM stage.runs r
                   JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
                  WHERE s.profile_id = $1
                    AND r.kind = $2
                    AND r.status = 'succeeded'
                    AND r.artifact_id = $3
                  ORDER BY r.submitted_at DESC, r.stage_run_id ASC
                  LIMIT 1",
            )
            .bind(profile.as_str())
            .bind(kind.as_str())
            .bind(artifact_id.to_string())
            .fetch_optional(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            match id {
                Some(id) => load_stage(&pool, Some(profile.as_str()), &id).await,
                None => Ok(None),
            }
        })
    }
}
