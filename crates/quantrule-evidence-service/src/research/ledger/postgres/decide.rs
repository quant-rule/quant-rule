//! Baseline decision and registry writes for the Postgres research ledger.
//!
//! The decision path is separated from the row reads and lifecycle writes so the
//! transaction-scoped baseline lock and the registry validation stay one
//! cohesive unit.

use super::*;

impl PgImprovementStore {
    pub(super) fn decide_with_registry_impl(
        &self,
        profile: ProfileId,
        improvement_id: String,
        write: DecisionWrite,
    ) -> BoxFuture<Result<ImprovementRunDetail, ImprovementStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let DecisionWrite {
                decision,
                note,
                decided_at,
                mut baseline,
                invalidation,
            } = write;
            if note.trim().is_empty() {
                return Err(ImprovementStoreError(
                    "a decision needs a non-empty note".to_owned(),
                ));
            }
            validate_decision_registry(decision, baseline.as_ref(), invalidation.as_ref())?;
            let profile_id = profile.as_str().to_owned();
            let mut tx = pool
                .begin()
                .await
                .map_err(|error| ImprovementStoreError(error.to_string()))?;
            let row: Option<(String, Option<String>, String)> = sqlx::query_as(
                "SELECT state, canonical_digest, manifest::text FROM research.improvement_runs
                  WHERE profile_id = $1 AND improvement_id = $2 FOR UPDATE",
            )
            .bind(&profile_id)
            .bind(&improvement_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|error| ImprovementStoreError(error.to_string()))?;
            let Some((state, digest, manifest_body)) = row else {
                return Err(ImprovementStoreError(
                    "the improvement record is unknown".to_owned(),
                ));
            };
            if state == ImprovementRunState::Created.as_str() {
                return Err(ImprovementStoreError(
                    "a decision needs a submitted pipeline run".to_owned(),
                ));
            }
            if state == ImprovementRunState::Decided.as_str() {
                return Err(ImprovementStoreError(
                    "the decision is already recorded".to_owned(),
                ));
            }
            if decision == ImprovementDecision::Accepted && digest.is_none() {
                return Err(ImprovementStoreError(
                    "an accepted decision needs the canonical digest".to_owned(),
                ));
            }
            // Serialize the head read and insert for one profile/tier. A missing
            // baseline row locks nothing, so the row lock below alone cannot
            // exclude a concurrent first acceptance.
            let manifest: ImprovementManifest =
                serde_json::from_str(&manifest_body).map_err(|error| {
                    ImprovementStoreError(format!(
                        "the stored research manifest is malformed: {error}"
                    ))
                })?;
            let lock_key = baseline_lock_key(&profile_id, manifest.tier);
            sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
                .bind(&lock_key)
                .execute(&mut *tx)
                .await
                .map_err(|error| ImprovementStoreError(error.to_string()))?;
            if let Some(baseline) = &baseline {
                let existing: Option<(i32,)> = sqlx::query_as(
                    "SELECT 1 FROM research.baselines
                      WHERE profile_id = $1 AND baseline_id = $2",
                )
                .bind(&profile_id)
                .bind(&baseline.baseline_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| ImprovementStoreError(error.to_string()))?;
                if existing.is_some() {
                    return Err(ImprovementStoreError(
                        "the baseline id already exists".to_owned(),
                    ));
                }
            }
            if let Some(invalidation) = &invalidation {
                let existing: Option<(i32,)> = sqlx::query_as(
                    "SELECT 1 FROM research.invalidations
                      WHERE profile_id = $1 AND invalidation_id = $2",
                )
                .bind(&profile_id)
                .bind(&invalidation.invalidation_id)
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| ImprovementStoreError(error.to_string()))?;
                if existing.is_some() {
                    return Err(ImprovementStoreError(
                        "the invalidation id already exists".to_owned(),
                    ));
                }
            }
            if let Some(record) = baseline.as_mut() {
                let current: Option<(String,)> = sqlx::query_as(
                    "SELECT b.baseline_id
                       FROM research.baselines b
                      WHERE b.profile_id = $1 AND b.tier = $2
                        AND NOT EXISTS (
                            SELECT 1 FROM research.baselines later
                             WHERE later.profile_id = b.profile_id
                               AND later.tier = b.tier
                               AND later.supersedes = b.baseline_id
                        )
                      ORDER BY b.accepted_on DESC, b.created_at DESC, b.baseline_id
                      LIMIT 1
                      FOR UPDATE",
                )
                .bind(&profile_id)
                .bind(record.tier.as_str())
                .fetch_optional(&mut *tx)
                .await
                .map_err(|error| ImprovementStoreError(error.to_string()))?;
                record.supersedes = current.map(|(id,)| id);
            }
            let changed = sqlx::query(
                "UPDATE research.improvement_runs
                    SET state = 'decided', decision = $3, decision_note = $4,
                        decided_at = $5::timestamptz
                  WHERE profile_id = $1 AND improvement_id = $2 AND state = 'submitted'",
            )
            .bind(&profile_id)
            .bind(&improvement_id)
            .bind(decision.as_str())
            .bind(&note)
            .bind(&decided_at)
            .execute(&mut *tx)
            .await
            .map_err(|error| ImprovementStoreError(error.to_string()))?
            .rows_affected();
            if changed != 1 {
                return Err(ImprovementStoreError(
                    "the decision was not recorded".to_owned(),
                ));
            }
            if let Some(baseline) = baseline {
                sqlx::query(
                    "INSERT INTO research.baselines
                         (profile_id, baseline_id, tier, model_version, run_id, improvement_id,
                          accepted_by, accepted_on, scope, supersedes, created_at)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8::date, $9, $10, $11::timestamptz)",
                )
                .bind(&profile_id)
                .bind(&baseline.baseline_id)
                .bind(baseline.tier.as_str())
                .bind(baseline.model_version.as_deref())
                .bind(baseline.run_id.as_deref())
                .bind(baseline.improvement_id.as_deref())
                .bind(&baseline.accepted_by)
                .bind(&baseline.accepted_on)
                .bind(&baseline.scope)
                .bind(baseline.supersedes.as_deref())
                .bind(&baseline.created_at)
                .execute(&mut *tx)
                .await
                .map_err(baseline_write_error)?;
            }
            if let Some(invalidation) = invalidation {
                sqlx::query(
                    "INSERT INTO research.invalidations
                         (profile_id, invalidation_id, date, \"commit\", removed,
                          reason, superseded_by, created_at)
                     VALUES ($1, $2, $3::date, $4, $5, $6, $7, $8::timestamptz)",
                )
                .bind(&profile_id)
                .bind(&invalidation.invalidation_id)
                .bind(&invalidation.date)
                .bind(&invalidation.commit)
                .bind(&invalidation.removed)
                .bind(&invalidation.reason)
                .bind(invalidation.superseded_by.as_deref())
                .bind(&invalidation.created_at)
                .execute(&mut *tx)
                .await
                .map_err(|error| ImprovementStoreError(error.to_string()))?;
            }
            if decision == ImprovementDecision::NewHypothesis {
                access::grant_reset(
                    &mut tx,
                    &profile_id,
                    &improvement_id,
                    &manifest_body,
                    &decided_at,
                )
                .await?;
            }
            sqlx::query(
                "INSERT INTO research.outbox
                     (profile_id, improvement_id, decision, created_at)
                 VALUES ($1, $2, $3, $4::timestamptz)
                 ON CONFLICT (profile_id, improvement_id) DO NOTHING",
            )
            .bind(&profile_id)
            .bind(&improvement_id)
            .bind(decision.as_str())
            .bind(&decided_at)
            .execute(&mut *tx)
            .await
            .map_err(|error| ImprovementStoreError(error.to_string()))?;
            tx.commit()
                .await
                .map_err(|error| ImprovementStoreError(error.to_string()))?;
            load_detail(&pool, &profile_id, &improvement_id)
                .await?
                .ok_or_else(|| {
                    ImprovementStoreError("the improvement record is unknown".to_owned())
                })
        })
    }
}
