//! Archive and cancel operations for the Postgres run store.

use quantrule_runtime::adapters::BoxFuture;

use crate::postgres::{PgRunStore, load_run, run_state};
use crate::runs::RunArchiveOutcome;

impl PgRunStore {
    pub(super) fn pg_archive(
        &self,
        profile: quantrule_api::ProfileId,
        run_id: String,
        archived_at: String,
    ) -> BoxFuture<Result<RunArchiveOutcome, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let updated = sqlx::query(
                "UPDATE runs.submissions SET archived_at = $3::timestamptz
                  WHERE profile_id = $1 AND run_id = $2 AND archived_at IS NULL",
            )
            .bind(profile.as_str())
            .bind(&run_id)
            .bind(&archived_at)
            .execute(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            if updated.rows_affected() == 0 {
                let exists: Option<(String,)> = sqlx::query_as(
                    "SELECT 1::text FROM runs.submissions
                      WHERE profile_id = $1 AND run_id = $2",
                )
                .bind(profile.as_str())
                .bind(&run_id)
                .fetch_optional(&mut *transaction)
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                transaction
                    .rollback()
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                return Ok(if exists.is_some() {
                    RunArchiveOutcome::AlreadyArchived
                } else {
                    RunArchiveOutcome::Missing
                });
            }
            sqlx::query(
                "INSERT INTO runs.retention_events
                     (profile_id, kind, record_id, action, reason, bytes)
                 VALUES ($1, 'run', $2, 'archive', 'operator.archive', 0)",
            )
            .bind(profile.as_str())
            .bind(&run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            transaction
                .commit()
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let row: Option<(String, String, String, String, String, Option<String>)> =
                sqlx::query_as(
                    "SELECT r.run_id, r.status, r.config_id, r.data_version,
                            to_char(r.submitted_at AT TIME ZONE 'UTC',
                                    'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                            to_char(s.archived_at AT TIME ZONE 'UTC',
                                    'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                     FROM runs.runs r
                     JOIN runs.submissions s ON s.run_id = r.run_id
                     WHERE s.profile_id = $1 AND r.run_id = $2",
                )
                .bind(profile.as_str())
                .bind(&run_id)
                .fetch_optional(&pool)
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let row = row.ok_or_else(|| {
                crate::runs::RunStoreError("the run vanished after archive".to_owned())
            })?;
            Ok(RunArchiveOutcome::Archived(quantrule_api::RunSummary {
                run_id: quantrule_api::RunId(quantrule_api::Digest::parse(&row.0).map_err(
                    |error| {
                        crate::runs::RunStoreError(format!("a stored run id is malformed: {error}"))
                    },
                )?),
                status: run_state(&row.1)?,
                config_id: row.2,
                data_version: quantrule_api::Digest::parse(&row.3).map_err(|error| {
                    crate::runs::RunStoreError(format!(
                        "a stored data version is malformed: {error}"
                    ))
                })?,
                submitted_at: row.4,
                elapsed_ms: None,
                archived_at: row.5,
            }))
        })
    }

    pub(super) fn pg_cancel(
        &self,
        profile: quantrule_api::ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<crate::runs::CancelOutcome, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let Some(record) = load_run(&pool, profile.as_str(), &run_id).await? else {
                return Ok(crate::runs::CancelOutcome::Missing);
            };
            if record.owner != profile.as_str() {
                // A shared run is one job. Only the first submitter may cancel
                // it; another submitter cannot stop someone else's work.
                return Ok(crate::runs::CancelOutcome::Conflict(record));
            }
            if !record.status.is_cancellable() {
                return Ok(crate::runs::CancelOutcome::Conflict(record));
            }
            // The status predicate is the compare-and-swap: a complete that
            // committed after the read above must win, and a second concurrent
            // cancel must be a conflict, not a second 202.
            let updated = sqlx::query(
                "UPDATE runs.runs
                    SET status = 'cancelled', digest = NULL, finished_at = now(),
                        lease_holder = NULL, lease_expires_at = NULL,
                        lease_term = lease_term + 1
                  WHERE run_id = $1 AND status IN ('queued', 'running')",
            )
            .bind(&run_id)
            .execute(&pool)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            if updated.rows_affected() == 1 {
                sqlx::query("DELETE FROM runs.outbox WHERE run_id = $1")
                    .bind(&run_id)
                    .execute(&pool)
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            }
            let record = load_run(&pool, profile.as_str(), &run_id)
                .await?
                .ok_or_else(|| {
                    crate::runs::RunStoreError("the run vanished after cancel".to_owned())
                })?;
            if updated.rows_affected() == 1 {
                Ok(crate::runs::CancelOutcome::Cancelled(record))
            } else {
                Ok(crate::runs::CancelOutcome::Conflict(record))
            }
        })
    }
}
