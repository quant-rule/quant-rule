//! Lease claim and heartbeat operations for the Postgres run store.

use quantrule_runtime::adapters::BoxFuture;

use crate::postgres::{PgRunStore, load_run_rows};

impl PgRunStore {
    pub(super) fn pg_claim(
        &self,
        run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<crate::runs::ClaimOutcome, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        let lease_seconds = self.lease_seconds;
        Box::pin(async move {
            let continuation = continuation
                .map(i64::try_from)
                .transpose()
                .map_err(|_| crate::runs::RunStoreError("a claim term does not fit".to_owned()))?;
            let mut transaction = pool
                .begin()
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            // The epoch row survives an erase. Lock it before the run row so a
            // re-created content identity starts above every stale attempt.
            sqlx::query(
                "INSERT INTO runs.run_lease_epochs (run_id, last_term)
                 SELECT $1, 0
                  WHERE EXISTS (SELECT 1 FROM runs.runs WHERE run_id = $1)
                 ON CONFLICT (run_id) DO NOTHING",
            )
            .bind(&run_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let Some((last_term,)): Option<(i64,)> = sqlx::query_as(
                "SELECT last_term FROM runs.run_lease_epochs
                  WHERE run_id = $1 FOR UPDATE",
            )
            .bind(&run_id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?
            else {
                transaction
                    .rollback()
                    .await
                    .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
                return Ok(crate::runs::ClaimOutcome::Missing);
            };
            let claimed: Option<(i64,)> = sqlx::query_as(
                "UPDATE runs.runs
                 SET status = 'running', started_at = now(), attempts = attempts + 1,
                     lease_holder = $2, lease_term = GREATEST(lease_term, $6) + 1,
                     lease_expires_at = now() + make_interval(secs => $3)
                 WHERE run_id = $1
                   AND attempts < $4
                   AND (
                       status = 'queued'
                       OR (status = 'running' AND digest IS NULL
                           AND (lease_expires_at IS NULL
                                OR lease_expires_at < now()
                                OR (lease_holder = $2 AND lease_term = $5)))
                   )
                 RETURNING lease_term",
            )
            .bind(&run_id)
            .bind(&holder)
            .bind(lease_seconds as f64)
            .bind(i64::from(crate::runs::MAX_ATTEMPTS))
            .bind(continuation)
            .bind(last_term)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let claimed_some = claimed.is_some();
            if let Some((term,)) = claimed {
                sqlx::query(
                    "UPDATE runs.run_lease_epochs
                        SET last_term = $2 WHERE run_id = $1",
                )
                .bind(&run_id)
                .bind(term)
                .execute(&mut *transaction)
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            }
            transaction
                .commit()
                .await
                .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let Some(record) = load_run_rows(&pool, None, &run_id).await? else {
                return Ok(crate::runs::ClaimOutcome::Missing);
            };
            if claimed_some {
                return Ok(crate::runs::ClaimOutcome::Claimed(record));
            }
            if record.status != quantrule_api::RunState::Running {
                return Ok(crate::runs::ClaimOutcome::Terminal(record));
            }
            if record.digest.is_some() {
                return Ok(crate::runs::ClaimOutcome::Running(record));
            }
            let (live, spent): (bool, bool) = sqlx::query_as(
                "SELECT lease_expires_at IS NOT NULL AND lease_expires_at >= now(),
                        attempts >= $2
                   FROM runs.runs WHERE run_id = $1",
            )
            .bind(&run_id)
            .bind(i64::from(crate::runs::MAX_ATTEMPTS))
            .fetch_one(&pool)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            if live || !spent {
                Ok(crate::runs::ClaimOutcome::Running(record))
            } else {
                Ok(crate::runs::ClaimOutcome::Exhausted(record))
            }
        })
    }

    pub(super) fn pg_heartbeat(
        &self,
        run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<crate::runs::HeartbeatOutcome, crate::runs::RunStoreError>> {
        let pool = self.pool.clone();
        let lease_seconds = self.lease_seconds;
        Box::pin(async move {
            let term = i64::try_from(term)
                .map_err(|_| crate::runs::RunStoreError("a lease term does not fit".to_owned()))?;
            let renewed = sqlx::query(
                "UPDATE runs.runs
                 SET lease_expires_at = now() + make_interval(secs => $4)
                 WHERE run_id = $1 AND status = 'running'
                   AND lease_holder = $2 AND lease_term = $3
                   AND lease_expires_at IS NOT NULL
                   AND lease_expires_at >= now()",
            )
            .bind(&run_id)
            .bind(&holder)
            .bind(term)
            .bind(lease_seconds as f64)
            .execute(&pool)
            .await
            .map_err(|error| crate::runs::RunStoreError(error.to_string()))?;
            let Some(record) = load_run_rows(&pool, None, &run_id).await? else {
                return Ok(crate::runs::HeartbeatOutcome::Missing);
            };
            if renewed.rows_affected() == 1 {
                Ok(crate::runs::HeartbeatOutcome::Renewed(Box::new(record)))
            } else {
                Ok(crate::runs::HeartbeatOutcome::Stale)
            }
        })
    }
}
