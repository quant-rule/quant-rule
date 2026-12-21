//! Run submission for the Postgres run store.

use quantrule_runtime::adapters::BoxFuture;

use crate::postgres::{PgRunStore, load_run};

impl PgRunStore {
    pub(super) fn pg_submit(
        &self,
        profile: quantrule_api::ProfileId,
        run: crate::runs::NewRun,
    ) -> BoxFuture<Result<crate::runs::SubmitOutcome, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let lineage = crate::lineage::normalize(run.lineage.clone())
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let inserted = sqlx::query(
                "INSERT INTO runs.runs
                     (run_id, config_id, data_version, owner, status, submitted_at,
                      config_hash, model_version, image_digest, model_artifact_id)
                 VALUES ($1, $2, $3, $4, 'queued', $5::timestamptz, $6, $7, $8, $9)
                 ON CONFLICT (run_id) DO NOTHING",
            )
            .bind(run.run_id.to_string())
            .bind(&run.config_id)
            .bind(run.data_version.to_string())
            .bind(&run.owner)
            .bind(&run.submitted_at)
            .bind(run.config_hash.to_string())
            .bind(&run.model_version)
            .bind(run.image_digest.to_string())
            .bind(run.model_artifact_id.as_ref().map(ToString::to_string))
            .execute(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let created = inserted.rows_affected() == 1;
            // Serialise concurrent submissions for this run on the run row, so
            // compare-and-insert lineage cannot race another submitter.
            sqlx::query("SELECT run_id FROM runs.runs WHERE run_id = $1 FOR UPDATE")
                .bind(run.run_id.to_string())
                .fetch_one(&mut *transaction)
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let header: Option<(String,)> = sqlx::query_as(
                "SELECT recorded_at::text FROM runs.run_lineage
                  WHERE run_id = $1 FOR UPDATE",
            )
            .bind(run.run_id.to_string())
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            if header.is_some() {
                let stored = crate::lineage::postgres::references_for_connection(
                    &mut transaction,
                    &run.run_id,
                )
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                if stored != lineage {
                    return Err(crate::runs::RunStoreError(
                        crate::lineage::LineageError::Conflict.to_string(),
                    ));
                }
            } else if !lineage.is_empty() {
                let inserted_header = sqlx::query(
                    "INSERT INTO runs.run_lineage (run_id, recorded_at)
                     VALUES ($1, $2::timestamptz) ON CONFLICT (run_id) DO NOTHING",
                )
                .bind(run.run_id.to_string())
                .bind(&run.submitted_at)
                .execute(&mut *transaction)
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                if inserted_header.rows_affected() == 1 {
                    for reference in &lineage {
                        let pack = reference
                            .pack
                            .as_ref()
                            .map(serde_json::to_string)
                            .transpose()
                            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                        sqlx::query(
                            "INSERT INTO runs.run_lineage_references
                                 (run_id, reference_kind, reference_id, reference_hash, pack)
                             VALUES ($1, $2, $3, $4, $5::jsonb)
                             ON CONFLICT DO NOTHING",
                        )
                        .bind(run.run_id.to_string())
                        .bind(reference.kind.code())
                        .bind(reference.id.to_string())
                        .bind(reference.hash.to_string())
                        .bind(pack)
                        .execute(&mut *transaction)
                        .await
                        .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                    }
                } else {
                    let stored = crate::lineage::postgres::references_for_connection(
                        &mut transaction,
                        &run.run_id,
                    )
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                    if stored != lineage {
                        return Err(crate::runs::RunStoreError(
                            crate::lineage::LineageError::Conflict.to_string(),
                        ));
                    }
                }
            }
            if created {
                for name in ["data", "model", "backtest", "evidence"] {
                    sqlx::query(
                        "INSERT INTO runs.stages (run_id, name, state)
                         VALUES ($1, $2, 'pending') ON CONFLICT DO NOTHING",
                    )
                    .bind(run.run_id.to_string())
                    .bind(name)
                    .execute(&mut *transaction)
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                }
            }
            sqlx::query(
                "INSERT INTO runs.submissions (profile_id, run_id, submitted_at)
                 VALUES ($1, $2, $3::timestamptz) ON CONFLICT DO NOTHING",
            )
            .bind(profile.as_str())
            .bind(run.run_id.to_string())
            .bind(&run.submitted_at)
            .execute(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            // The notification commits with the run row. A crash after this
            // commit leaves a durable intent, not a queued run nobody sees.
            sqlx::query(
                "INSERT INTO runs.outbox (run_id, routing_key)
                 SELECT $1, 'run.requested'
                  WHERE EXISTS (SELECT 1 FROM runs.runs
                                 WHERE run_id = $1 AND status = 'queued')
                 ON CONFLICT (run_id, routing_key) DO UPDATE
                     SET published_at = NULL, last_error = NULL
                     WHERE runs.outbox.published_at IS NOT NULL",
            )
            .bind(run.run_id.to_string())
            .execute(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            transaction
                .commit()
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let record = load_run(&pool, profile.as_str(), &run.run_id.to_string())
                .await?
                .ok_or_else(|| {
                    crate::runs::RunStoreError("the run vanished after submission".to_owned())
                })?;
            Ok(if created {
                crate::runs::SubmitOutcome::Created(record)
            } else {
                crate::runs::SubmitOutcome::Existing(record)
            })
        })
    }
}
