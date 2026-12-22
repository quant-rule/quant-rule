//! Fenced finalisation writes for the Postgres run store.
//!
//! A finalisation takes the leader lease row lock before it writes a terminal
//! state. Acquisition takes the same lock, so a new leader cannot increment the
//! term until this write commits, and a stale leader sees the new term and is
//! refused. Keeping this seam separate leaves the run store's claim, list, and
//! archive code readable.

use quantrule_api::{ArtifactRef, Digest, StageProgress};

use crate::postgres::{PgRunStore, load_run_rows};
use crate::runs::{RunRecord, RunStoreError};

use super::{insert_artifact, queue_finalized, update_stage};

impl PgRunStore {
    /// Finish a computed run under a live leader term.
    pub(super) async fn finalize_succeeded(
        &self,
        run_id: String,
        term: u64,
        leader_term: u64,
        digest: Digest,
        artifacts: Vec<ArtifactRef>,
        stages: Vec<StageProgress>,
    ) -> Result<RunRecord, RunStoreError> {
        let pool = self.pool.clone();
        let term = i64::try_from(term)
            .map_err(|_| RunStoreError("a lease term does not fit".to_owned()))?;
        let leader_term = i64::try_from(leader_term)
            .map_err(|_| RunStoreError("a leader term does not fit".to_owned()))?;
        let mut transaction = pool
            .begin()
            .await
            .map_err(|error| RunStoreError(error.to_string()))?;
        if !live_leader(&mut transaction, leader_term).await? {
            transaction
                .rollback()
                .await
                .map_err(|error| RunStoreError(error.to_string()))?;
            return load_run_rows(&pool, None, &run_id)
                .await?
                .ok_or_else(|| RunStoreError(format!("run {run_id} is unknown")));
        }
        let updated = sqlx::query(
            "UPDATE runs.runs
                SET status = 'succeeded', digest = $2, finished_at = now(),
                    lease_holder = NULL, lease_expires_at = NULL
              WHERE run_id = $1 AND status = 'running' AND lease_term = $3",
        )
        .bind(&run_id)
        .bind(digest.to_string())
        .bind(term)
        .execute(&mut *transaction)
        .await
        .map_err(|error| RunStoreError(error.to_string()))?;
        if updated.rows_affected() == 0 {
            transaction
                .rollback()
                .await
                .map_err(|error| RunStoreError(error.to_string()))?;
            return load_run_rows(&pool, None, &run_id)
                .await?
                .ok_or_else(|| RunStoreError(format!("run {run_id} is unknown")));
        }
        // A terminal run needs no worker message, but it does need the one
        // durable email intent. The same transaction writes the run state and
        // the intent, so a crash cannot lose the email or email a run twice.
        queue_finalized(&mut transaction, &run_id).await?;
        for stage in stages {
            update_stage(&mut transaction, &run_id, &stage).await?;
        }
        for artifact in &artifacts {
            insert_artifact(&mut transaction, &run_id, artifact).await?;
        }
        transaction
            .commit()
            .await
            .map_err(|error| RunStoreError(error.to_string()))?;
        load_run_rows(&pool, None, &run_id)
            .await?
            .ok_or_else(|| RunStoreError(format!("run {run_id} is unknown")))
    }

    /// Fail a computed run under a live leader term.
    pub(super) async fn finalize_failed(
        &self,
        run_id: String,
        term: u64,
        leader_term: u64,
        error: String,
        stages: Vec<StageProgress>,
    ) -> Result<RunRecord, RunStoreError> {
        let pool = self.pool.clone();
        let term = i64::try_from(term)
            .map_err(|_| RunStoreError("a lease term does not fit".to_owned()))?;
        let leader_term = i64::try_from(leader_term)
            .map_err(|_| RunStoreError("a leader term does not fit".to_owned()))?;
        let mut transaction = pool
            .begin()
            .await
            .map_err(|error| RunStoreError(error.to_string()))?;
        if !live_leader(&mut transaction, leader_term).await? {
            transaction
                .rollback()
                .await
                .map_err(|error| RunStoreError(error.to_string()))?;
            return load_run_rows(&pool, None, &run_id)
                .await?
                .ok_or_else(|| RunStoreError(format!("run {run_id} is unknown")));
        }
        let updated = sqlx::query(
            "UPDATE runs.runs
                SET status = 'failed', digest = NULL, error = $2, finished_at = now(),
                    lease_holder = NULL, lease_expires_at = NULL
              WHERE run_id = $1 AND status = 'running' AND lease_term = $3",
        )
        .bind(&run_id)
        .bind(&error)
        .bind(term)
        .execute(&mut *transaction)
        .await
        .map_err(|error| RunStoreError(error.to_string()))?;
        if updated.rows_affected() == 0 {
            transaction
                .rollback()
                .await
                .map_err(|error| RunStoreError(error.to_string()))?;
            return load_run_rows(&pool, None, &run_id)
                .await?
                .ok_or_else(|| RunStoreError(format!("run {run_id} is unknown")));
        }
        queue_finalized(&mut transaction, &run_id).await?;
        for stage in stages {
            update_stage(&mut transaction, &run_id, &stage).await?;
        }
        transaction
            .commit()
            .await
            .map_err(|error| RunStoreError(error.to_string()))?;
        load_run_rows(&pool, None, &run_id)
            .await?
            .ok_or_else(|| RunStoreError(format!("run {run_id} is unknown")))
    }
}

/// Lock the leader row and confirm the term is the live one.
async fn live_leader(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    leader_term: i64,
) -> Result<bool, RunStoreError> {
    let row: Option<(i64, bool)> = sqlx::query_as(
        "SELECT term, expires_at >= now()
           FROM runs.leader_lease WHERE singleton FOR UPDATE",
    )
    .fetch_optional(&mut **transaction)
    .await
    .map_err(|error| RunStoreError(error.to_string()))?;
    Ok(row.is_some_and(|(term, live)| term == leader_term && live))
}
