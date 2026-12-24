//! Stage claim and lease renewal operations for the Postgres stage store.

use quantrule_api::StageState;
use quantrule_runtime::adapters::BoxFuture;

use super::super::store::{
    MAX_ATTEMPTS, StageClaimOutcome, StageHeartbeatOutcome, StageStoreError,
};
use super::{PgStageStore, load_stage};

impl PgStageStore {
    pub(super) fn pg_claim(
        &self,
        stage_run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<StageClaimOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let continuation = continuation
                .map(i64::try_from)
                .transpose()
                .map_err(|_| StageStoreError("a stage claim term does not fit".to_owned()))?;
            // The run row lock serializes claims for one stage. The lease epoch
            // tombstone is seeded and locked in the same transaction so a
            // re-created content identity starts above every earlier term.
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let exists: Option<(String,)> = sqlx::query_as(
                "SELECT stage_run_id FROM stage.runs
                  WHERE stage_run_id = $1
                  FOR UPDATE",
            )
            .bind(&stage_run_id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if exists.is_none() {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                return Ok(StageClaimOutcome::Missing);
            }
            sqlx::query(
                "INSERT INTO stage.lease_epochs (stage_run_id, last_term)
                 SELECT stage_run_id, lease_term
                   FROM stage.runs
                  WHERE stage_run_id = $1
                 ON CONFLICT (stage_run_id) DO UPDATE
                    SET last_term = GREATEST(
                            stage.lease_epochs.last_term,
                            EXCLUDED.last_term
                        )",
            )
            .bind(&stage_run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let (prior,): (i64,) = sqlx::query_as(
                "SELECT GREATEST(r.lease_term, e.last_term)
                   FROM stage.runs r
                   JOIN stage.lease_epochs e ON e.stage_run_id = r.stage_run_id
                  WHERE r.stage_run_id = $1
                  FOR UPDATE OF e",
            )
            .bind(&stage_run_id)
            .fetch_one(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let prior = u64::try_from(prior).map_err(|error| {
                StageStoreError(format!("a stored stage lease term is malformed: {error}"))
            })?;
            let next_term = prior
                .checked_add(1)
                .and_then(|term| i64::try_from(term).ok())
                .ok_or_else(|| StageStoreError("a stage lease term does not fit".to_owned()))?;
            // One conditional statement is the claim. The lease is the claim
            // right: a queued stage, an absent/expired lease, or the same
            // holder's own live continuation. A live lease held by another
            // attempt matches no branch and is never stolen.
            let claimed = sqlx::query(
                "UPDATE stage.runs
                    SET status = 'running', started_at = now(), attempts = attempts + 1,
                        lease_holder = $2, lease_term = $6,
                        lease_expires_at = now() + make_interval(secs => $3)
                  WHERE stage_run_id = $1
                    AND attempts < $4
                    AND (
                        status = 'queued'
                        OR (status = 'running' AND artifact_id IS NULL
                            AND (lease_expires_at IS NULL
                                 OR lease_expires_at < now()
                                 OR (lease_holder = $2 AND lease_term = $5)))
                    )",
            )
            .bind(&stage_run_id)
            .bind(&holder)
            .bind(quantrule_service_api::STAGE_LEASE_TTL_SECONDS as f64)
            .bind(i64::from(MAX_ATTEMPTS))
            .bind(continuation)
            .bind(next_term)
            .execute(&mut *transaction)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if claimed.rows_affected() == 1 {
                sqlx::query(
                    "UPDATE stage.lease_epochs
                        SET last_term = GREATEST(last_term, $2)
                      WHERE stage_run_id = $1",
                )
                .bind(&stage_run_id)
                .bind(next_term)
                .execute(&mut *transaction)
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
                transaction
                    .commit()
                    .await
                    .map_err(|error| StageStoreError(error.to_string()))?;
                let record = load_stage(&pool, None, &stage_run_id)
                    .await?
                    .ok_or_else(|| StageStoreError("the stage vanished".to_owned()))?;
                return Ok(StageClaimOutcome::Claimed(record));
            }
            transaction
                .rollback()
                .await
                .map_err(|error| StageStoreError(error.to_string()))?;
            let Some(record) = load_stage(&pool, None, &stage_run_id).await? else {
                return Ok(StageClaimOutcome::Missing);
            };
            if record.state != StageState::Running {
                return Ok(StageClaimOutcome::Terminal(record));
            }
            let (live, spent): (bool, bool) = sqlx::query_as(
                "SELECT lease_expires_at IS NOT NULL AND lease_expires_at >= now(),
                        attempts >= $2
                   FROM stage.runs WHERE stage_run_id = $1",
            )
            .bind(&stage_run_id)
            .bind(i64::from(MAX_ATTEMPTS))
            .fetch_one(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            if live || !spent {
                Ok(StageClaimOutcome::Running(record))
            } else {
                Ok(StageClaimOutcome::Exhausted(record))
            }
        })
    }

    pub(super) fn pg_renew(
        &self,
        stage_run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<StageHeartbeatOutcome, StageStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let term = i64::try_from(term)
                .map_err(|_| StageStoreError("a stage lease term does not fit".to_owned()))?;
            let renewed = sqlx::query(
                "UPDATE stage.runs
                    SET lease_expires_at = now() + make_interval(secs => $4)
                  WHERE stage_run_id = $1 AND status = 'running'
                    AND lease_holder = $2 AND lease_term = $3
                    AND lease_expires_at IS NOT NULL
                    AND lease_expires_at >= now()",
            )
            .bind(&stage_run_id)
            .bind(&holder)
            .bind(term)
            .bind(quantrule_service_api::STAGE_LEASE_TTL_SECONDS as f64)
            .execute(&pool)
            .await
            .map_err(|error| StageStoreError(error.to_string()))?;
            let Some(record) = load_stage(&pool, None, &stage_run_id).await? else {
                return Ok(StageHeartbeatOutcome::Missing);
            };
            if renewed.rows_affected() == 1 {
                Ok(StageHeartbeatOutcome::Renewed(Box::new(record)))
            } else {
                Ok(StageHeartbeatOutcome::Stale)
            }
        })
    }
}
