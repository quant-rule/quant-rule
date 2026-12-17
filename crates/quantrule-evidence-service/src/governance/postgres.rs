//! The Postgres multi-model governance ledger.
//!
//! Every table is append-only or immutable at the database level as well; this
//! store still checks identity reuse and cross-record references inside one
//! transaction so a route returns a stable conflict instead of a raw SQL error.

use quantrule_api::{
    AcceptanceDecision, EvidenceContract, ExperimentLedgerEntry, ProfileId, ResearchProbeManifest,
    ResearchProgrammeVersion, ValidatorDecision,
};
use quantrule_runtime::adapters::BoxFuture;
use sqlx::PgPool;

use super::store::{GovernanceError, GovernanceStore, WriteOutcome};
use super::validate::{
    midnight_timestamp, parse_rfc3339_utc, validate_acceptance, validate_acceptance_chain,
    validate_evidence, validate_experiment, validate_probe, validate_programme_version,
    validate_validator_decision,
};

/// A governance ledger backed by Postgres.
#[derive(Debug, Clone)]
pub struct PgGovernanceStore {
    pool: PgPool,
}

impl PgGovernanceStore {
    /// Build the store over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

type ExperimentRow = (
    String,
    String,
    String,
    String,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
    String,
);

fn storage(error: impl std::fmt::Display) -> GovernanceError {
    GovernanceError(error.to_string())
}

fn parse<T: serde::de::DeserializeOwned>(text: &str, what: &str) -> Result<T, GovernanceError> {
    serde_json::from_str(text)
        .map_err(|error| GovernanceError(format!("the {what} is not JSON: {error}")))
}

async fn lock_key(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    key: &str,
) -> Result<(), GovernanceError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(key)
        .execute(&mut **tx)
        .await
        .map_err(storage)?;
    Ok(())
}

impl GovernanceStore for PgGovernanceStore {
    fn create_programme_version(
        &self,
        profile: ProfileId,
        version: ResearchProgrammeVersion,
    ) -> BoxFuture<Result<WriteOutcome<ResearchProgrammeVersion>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_programme_version(&version)?;
            let profile_id = profile.as_str().to_owned();
            let body = serde_json::to_string(&version).map_err(storage)?;
            let mut tx = pool.begin().await.map_err(storage)?;
            lock_key(
                &mut tx,
                &format!("programme:{}:{}", profile_id, version.programme_id),
            )
            .await?;
            let existing: Option<(String,)> = sqlx::query_as(
                "SELECT manifest::text FROM research.programme_versions
                  WHERE profile_id = $1 AND programme_id = $2 AND version = $3",
            )
            .bind(&profile_id)
            .bind(&version.programme_id)
            .bind(i32::try_from(version.version).map_err(storage)?)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            if let Some((text,)) = existing {
                let stored: ResearchProgrammeVersion = parse(&text, "programme version")?;
                tx.commit().await.map_err(storage)?;
                return if stored == version {
                    Ok(WriteOutcome::Existing(stored))
                } else {
                    Err(GovernanceError::conflict(
                        "the programme version already exists with different content",
                    ))
                };
            }
            let (previous,): (i32,) = sqlx::query_as(
                "SELECT COALESCE(max(version), 0) FROM research.programme_versions
                  WHERE profile_id = $1 AND programme_id = $2",
            )
            .bind(&profile_id)
            .bind(&version.programme_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(storage)?;
            let previous = u32::try_from(previous).map_err(storage)?;
            let expected = if previous == 0 { 1 } else { previous + 1 };
            if version.version != expected
                || version.parent_version != (previous > 0).then_some(previous)
            {
                return Err(GovernanceError::conflict(format!(
                    "the programme version must be {expected} with parent {}",
                    if previous == 0 {
                        "null".to_owned()
                    } else {
                        previous.to_string()
                    }
                )));
            }
            sqlx::query(
                "INSERT INTO research.programme_versions
                     (profile_id, programme_id, version, manifest, error_budget,
                      consumed_budget, confirmatory_access, frozen_at)
                 VALUES ($1, $2, $3, $4::jsonb, $5, $6, $7, $8::timestamptz)",
            )
            .bind(&profile_id)
            .bind(&version.programme_id)
            .bind(i32::try_from(version.version).map_err(storage)?)
            .bind(&body)
            .bind(version.error_budget)
            .bind(version.consumed_budget)
            .bind(version.confirmatory_access)
            .bind(midnight_timestamp(&version.frozen_date))
            .execute(&mut *tx)
            .await
            .map_err(storage)?;
            tx.commit().await.map_err(storage)?;
            Ok(WriteOutcome::Created(version))
        })
    }

    fn programme_versions(
        &self,
        profile: ProfileId,
        programme_id: String,
    ) -> BoxFuture<Result<Vec<ResearchProgrammeVersion>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let rows: Vec<(String,)> = sqlx::query_as(
                "SELECT manifest::text FROM research.programme_versions
                  WHERE profile_id = $1 AND programme_id = $2
                  ORDER BY version",
            )
            .bind(profile.as_str())
            .bind(&programme_id)
            .fetch_all(&pool)
            .await
            .map_err(storage)?;
            rows.iter()
                .map(|(text,)| parse(text, "programme version"))
                .collect()
        })
    }

    fn programme_version(
        &self,
        profile: ProfileId,
        programme_id: String,
        version: u32,
    ) -> BoxFuture<Result<Option<ResearchProgrammeVersion>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let row: Option<(String,)> = sqlx::query_as(
                "SELECT manifest::text FROM research.programme_versions
                  WHERE profile_id = $1 AND programme_id = $2 AND version = $3",
            )
            .bind(profile.as_str())
            .bind(&programme_id)
            .bind(i32::try_from(version).map_err(storage)?)
            .fetch_optional(&pool)
            .await
            .map_err(storage)?;
            row.as_ref()
                .map(|(text,)| parse(text, "programme version"))
                .transpose()
        })
    }

    fn append_experiment(
        &self,
        profile: ProfileId,
        entry: ExperimentLedgerEntry,
    ) -> BoxFuture<Result<WriteOutcome<ExperimentLedgerEntry>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_experiment(&entry)?;
            let timestamp = parse_rfc3339_utc(&entry.preregistered_at, "preregistered_at")?;
            let profile_id = profile.as_str().to_owned();
            let payload = serde_json::to_string(&entry.payload).map_err(storage)?;
            let mut tx = pool.begin().await.map_err(storage)?;
            lock_key(&mut tx, &format!("experiment:{profile_id}")).await?;
            let existing: Option<ExperimentRow> = sqlx::query_as(
                "SELECT experiment_id,
                        to_char(preregistered_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        config_hash, code_hash, parent_hypothesis, partition,
                        result_ref, amendment_of, payload::text
                   FROM research.experiment_ledger
                  WHERE profile_id = $1 AND experiment_id = $2",
            )
            .bind(&profile_id)
            .bind(&entry.experiment_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            if let Some((
                experiment_id,
                preregistered_at,
                config_hash,
                code_hash,
                parent_hypothesis,
                partition,
                result_ref,
                amendment_of,
                payload_text,
            )) = existing
            {
                let stored = ExperimentLedgerEntry {
                    schema: quantrule_api::EXPERIMENT_LEDGER_SCHEMA.to_owned(),
                    experiment_id,
                    preregistered_at,
                    config_hash,
                    code_hash,
                    parent_hypothesis,
                    partition,
                    result_ref,
                    amendment_of,
                    payload: parse(&payload_text, "experiment payload")?,
                };
                tx.commit().await.map_err(storage)?;
                return if stored == entry {
                    Ok(WriteOutcome::Existing(stored))
                } else {
                    Err(GovernanceError::conflict(
                        "the experiment id already names another immutable entry",
                    ))
                };
            }
            if let Some(parent) = &entry.amendment_of {
                let exists: Option<(String,)> = sqlx::query_as(
                    "SELECT experiment_id FROM research.experiment_ledger
                      WHERE profile_id = $1 AND experiment_id = $2",
                )
                .bind(&profile_id)
                .bind(parent)
                .fetch_optional(&mut *tx)
                .await
                .map_err(storage)?;
                if exists.is_none() {
                    return Err(GovernanceError::conflict(format!(
                        "the amended experiment {parent} is unknown"
                    )));
                }
            }
            let last: Option<(String,)> = sqlx::query_as(
                "SELECT to_char(preregistered_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"')
                   FROM research.experiment_ledger
                  WHERE profile_id = $1
                  ORDER BY preregistered_at DESC, created_at DESC, experiment_id DESC
                  LIMIT 1",
            )
            .bind(&profile_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            if let Some((previous,)) = last {
                let previous = parse_rfc3339_utc(&previous, "preregistered_at")?;
                if timestamp < previous {
                    return Err(GovernanceError::conflict(
                        "the experiment ledger is chronological; the timestamp is before the last entry",
                    ));
                }
            }
            sqlx::query(
                "INSERT INTO research.experiment_ledger
                     (profile_id, experiment_id, preregistered_at, config_hash, code_hash,
                      parent_hypothesis, partition, result_ref, amendment_of, payload, created_at)
                 VALUES ($1, $2, $3::timestamptz, $4, $5, $6, $7, $8, $9, $10::jsonb, $3::timestamptz)",
            )
            .bind(&profile_id)
            .bind(&entry.experiment_id)
            .bind(&entry.preregistered_at)
            .bind(&entry.config_hash)
            .bind(&entry.code_hash)
            .bind(&entry.parent_hypothesis)
            .bind(&entry.partition)
            .bind(&entry.result_ref)
            .bind(&entry.amendment_of)
            .bind(&payload)
            .execute(&mut *tx)
            .await
            .map_err(storage)?;
            tx.commit().await.map_err(storage)?;
            Ok(WriteOutcome::Created(entry))
        })
    }

    fn experiments(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ExperimentLedgerEntry>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit.max(1)).unwrap_or(i64::MAX);
            let rows: Vec<ExperimentRow> = sqlx::query_as(
                "SELECT experiment_id,
                        to_char(preregistered_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"'),
                        config_hash, code_hash, parent_hypothesis, partition,
                        result_ref, amendment_of, payload::text
                   FROM research.experiment_ledger
                  WHERE profile_id = $1
                  ORDER BY preregistered_at, created_at, experiment_id
                  LIMIT $2",
            )
            .bind(profile.as_str())
            .bind(limit)
            .fetch_all(&pool)
            .await
            .map_err(storage)?;
            rows.into_iter()
                .map(
                    |(
                        experiment_id,
                        preregistered_at,
                        config_hash,
                        code_hash,
                        parent_hypothesis,
                        partition,
                        result_ref,
                        amendment_of,
                        payload,
                    )| {
                        Ok(ExperimentLedgerEntry {
                            schema: quantrule_api::EXPERIMENT_LEDGER_SCHEMA.to_owned(),
                            experiment_id,
                            preregistered_at,
                            config_hash,
                            code_hash,
                            parent_hypothesis,
                            partition,
                            result_ref,
                            amendment_of,
                            payload: parse(&payload, "experiment payload")?,
                        })
                    },
                )
                .collect()
        })
    }

    fn append_evidence(
        &self,
        profile: ProfileId,
        record: EvidenceContract,
    ) -> BoxFuture<Result<WriteOutcome<EvidenceContract>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_evidence(&record)?;
            let profile_id = profile.as_str().to_owned();
            let body = serde_json::to_string(&record).map_err(storage)?;
            let mut tx = pool.begin().await.map_err(storage)?;
            lock_key(
                &mut tx,
                &format!("evidence:{}:{}", profile_id, record.evidence_id),
            )
            .await?;
            let existing: Option<(String,)> = sqlx::query_as(
                "SELECT record::text FROM research.evidence_records
                  WHERE profile_id = $1 AND evidence_id = $2",
            )
            .bind(&profile_id)
            .bind(&record.evidence_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            if let Some((text,)) = existing {
                let stored: EvidenceContract = parse(&text, "evidence record")?;
                tx.commit().await.map_err(storage)?;
                return if stored == record {
                    Ok(WriteOutcome::Existing(stored))
                } else {
                    Err(GovernanceError::conflict(
                        "the evidence id already names another immutable record",
                    ))
                };
            }
            sqlx::query(
                "INSERT INTO research.evidence_records
                     (profile_id, evidence_id, claim_id, record, created_at)
                 VALUES ($1, $2, $3, $4::jsonb, $5::timestamptz)",
            )
            .bind(&profile_id)
            .bind(&record.evidence_id)
            .bind(&record.claim_id)
            .bind(&body)
            .bind(midnight_timestamp(&record.envelope.created_date))
            .execute(&mut *tx)
            .await
            .map_err(storage)?;
            tx.commit().await.map_err(storage)?;
            Ok(WriteOutcome::Created(record))
        })
    }

    fn evidence(
        &self,
        profile: ProfileId,
        claim_id: Option<String>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<EvidenceContract>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit.max(1)).unwrap_or(i64::MAX);
            let rows: Vec<(String,)> = match claim_id {
                Some(claim) => sqlx::query_as(
                    "SELECT record::text FROM research.evidence_records
                      WHERE profile_id = $1 AND claim_id = $2
                      ORDER BY created_at, evidence_id
                      LIMIT $3",
                )
                .bind(profile.as_str())
                .bind(claim)
                .bind(limit)
                .fetch_all(&pool)
                .await
                .map_err(storage)?,
                None => sqlx::query_as(
                    "SELECT record::text FROM research.evidence_records
                      WHERE profile_id = $1
                      ORDER BY created_at, evidence_id
                      LIMIT $2",
                )
                .bind(profile.as_str())
                .bind(limit)
                .fetch_all(&pool)
                .await
                .map_err(storage)?,
            };
            rows.iter()
                .map(|(text,)| parse(text, "evidence record"))
                .collect()
        })
    }

    fn evidence_record(
        &self,
        profile: ProfileId,
        evidence_id: String,
    ) -> BoxFuture<Result<Option<EvidenceContract>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let row: Option<(String,)> = sqlx::query_as(
                "SELECT record::text FROM research.evidence_records
                  WHERE profile_id = $1 AND evidence_id = $2",
            )
            .bind(profile.as_str())
            .bind(&evidence_id)
            .fetch_optional(&pool)
            .await
            .map_err(storage)?;
            row.as_ref()
                .map(|(text,)| parse(text, "evidence record"))
                .transpose()
        })
    }

    fn append_validator_decision(
        &self,
        profile: ProfileId,
        decision: ValidatorDecision,
    ) -> BoxFuture<Result<WriteOutcome<ValidatorDecision>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_validator_decision(&decision)?;
            let profile_id = profile.as_str().to_owned();
            let body = serde_json::to_string(&decision).map_err(storage)?;
            let mut tx = pool.begin().await.map_err(storage)?;
            lock_key(
                &mut tx,
                &format!("validator:{}:{}", profile_id, decision.decision_id),
            )
            .await?;
            let evidence: Option<(String,)> = sqlx::query_as(
                "SELECT evidence_id FROM research.evidence_records
                  WHERE profile_id = $1 AND evidence_id = $2",
            )
            .bind(&profile_id)
            .bind(&decision.evidence_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            if evidence.is_none() {
                return Err(GovernanceError::conflict(format!(
                    "the evidence record {} is unknown",
                    decision.evidence_id
                )));
            }
            let existing: Option<(String,)> = sqlx::query_as(
                "SELECT decision::text FROM research.validator_decisions
                  WHERE profile_id = $1 AND decision_id = $2",
            )
            .bind(&profile_id)
            .bind(&decision.decision_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            if let Some((text,)) = existing {
                let stored: ValidatorDecision = parse(&text, "validator decision")?;
                tx.commit().await.map_err(storage)?;
                return if stored == decision {
                    Ok(WriteOutcome::Existing(stored))
                } else {
                    Err(GovernanceError::conflict(
                        "the validator decision id already names another immutable decision",
                    ))
                };
            }
            sqlx::query(
                "INSERT INTO research.validator_decisions
                     (profile_id, decision_id, evidence_id, decision, created_at)
                 VALUES ($1, $2, $3, $4::jsonb, $5::timestamptz)",
            )
            .bind(&profile_id)
            .bind(&decision.decision_id)
            .bind(&decision.evidence_id)
            .bind(&body)
            .bind(midnight_timestamp(&decision.date))
            .execute(&mut *tx)
            .await
            .map_err(storage)?;
            tx.commit().await.map_err(storage)?;
            Ok(WriteOutcome::Created(decision))
        })
    }

    fn validator_decisions(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ValidatorDecision>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit.max(1)).unwrap_or(i64::MAX);
            let rows: Vec<(String,)> = sqlx::query_as(
                "SELECT decision::text FROM research.validator_decisions
                  WHERE profile_id = $1
                  ORDER BY created_at DESC, decision_id DESC
                  LIMIT $2",
            )
            .bind(profile.as_str())
            .bind(limit)
            .fetch_all(&pool)
            .await
            .map_err(storage)?;
            rows.iter()
                .map(|(text,)| parse(text, "validator decision"))
                .collect()
        })
    }

    fn append_acceptance(
        &self,
        profile: ProfileId,
        decision: AcceptanceDecision,
    ) -> BoxFuture<Result<WriteOutcome<AcceptanceDecision>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_acceptance(&decision)?;
            let profile_id = profile.as_str().to_owned();
            let body = serde_json::to_string(&decision).map_err(storage)?;
            let mut tx = pool.begin().await.map_err(storage)?;
            lock_key(
                &mut tx,
                &format!("acceptance:{}:{}", profile_id, decision.acceptance_id),
            )
            .await?;
            let evidence_row: Option<(String,)> = sqlx::query_as(
                "SELECT record::text FROM research.evidence_records
                  WHERE profile_id = $1 AND evidence_id = $2",
            )
            .bind(&profile_id)
            .bind(&decision.evidence_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            let evidence: EvidenceContract = evidence_row
                .ok_or_else(|| {
                    GovernanceError::conflict(format!(
                        "the evidence record {} is unknown",
                        decision.evidence_id
                    ))
                })
                .and_then(|(text,)| parse(&text, "evidence record"))?;
            let validator_row: Option<(String,)> = sqlx::query_as(
                "SELECT decision::text FROM research.validator_decisions
                  WHERE profile_id = $1 AND decision_id = $2",
            )
            .bind(&profile_id)
            .bind(&decision.decision_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            let validator: ValidatorDecision = validator_row
                .ok_or_else(|| {
                    GovernanceError::conflict(format!(
                        "the validator decision {} is unknown",
                        decision.decision_id
                    ))
                })
                .and_then(|(text,)| parse(&text, "validator decision"))?;
            validate_acceptance_chain(&evidence, &validator, &decision)?;
            let existing: Option<(String,)> = sqlx::query_as(
                "SELECT record::text FROM research.acceptance_decisions
                  WHERE profile_id = $1 AND acceptance_id = $2",
            )
            .bind(&profile_id)
            .bind(&decision.acceptance_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            if let Some((text,)) = existing {
                let stored: AcceptanceDecision = parse(&text, "acceptance decision")?;
                tx.commit().await.map_err(storage)?;
                return if stored == decision {
                    Ok(WriteOutcome::Existing(stored))
                } else {
                    Err(GovernanceError::conflict(
                        "the acceptance decision id already names another immutable decision",
                    ))
                };
            }
            sqlx::query(
                "INSERT INTO research.acceptance_decisions
                     (profile_id, acceptance_id, claim_id, evidence_id, decision_id,
                      baseline_id, accepted_by, accepted_on, scope, record, created_at)
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8::date, $9, $10::jsonb, $11::timestamptz)",
            )
            .bind(&profile_id)
            .bind(&decision.acceptance_id)
            .bind(&evidence.claim_id)
            .bind(&decision.evidence_id)
            .bind(&decision.decision_id)
            .bind(&decision.baseline_id)
            .bind(&decision.accepted_by)
            .bind(&decision.accepted_on)
            .bind(&decision.scope)
            .bind(&body)
            .bind(midnight_timestamp(&decision.accepted_on))
            .execute(&mut *tx)
            .await
            .map_err(storage)?;
            tx.commit().await.map_err(storage)?;
            Ok(WriteOutcome::Created(decision))
        })
    }

    fn acceptances(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<AcceptanceDecision>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit.max(1)).unwrap_or(i64::MAX);
            let rows: Vec<(String,)> = sqlx::query_as(
                "SELECT record::text FROM research.acceptance_decisions
                  WHERE profile_id = $1
                  ORDER BY created_at DESC, acceptance_id DESC
                  LIMIT $2",
            )
            .bind(profile.as_str())
            .bind(limit)
            .fetch_all(&pool)
            .await
            .map_err(storage)?;
            rows.iter()
                .map(|(text,)| parse(text, "acceptance decision"))
                .collect()
        })
    }

    fn freeze_probe(
        &self,
        profile: ProfileId,
        probe: ResearchProbeManifest,
        frozen_at: String,
    ) -> BoxFuture<Result<WriteOutcome<ResearchProbeManifest>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            validate_probe(&probe)?;
            parse_rfc3339_utc(&frozen_at, "frozen_at")?;
            let profile_id = profile.as_str().to_owned();
            let body = serde_json::to_string(&probe).map_err(storage)?;
            let mut tx = pool.begin().await.map_err(storage)?;
            lock_key(&mut tx, &format!("probe:{}:{}", profile_id, probe.probe_id)).await?;
            let existing: Option<(String,)> = sqlx::query_as(
                "SELECT manifest::text FROM research.research_probes
                  WHERE profile_id = $1 AND probe_id = $2",
            )
            .bind(&profile_id)
            .bind(&probe.probe_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(storage)?;
            if let Some((text,)) = existing {
                let stored: ResearchProbeManifest = parse(&text, "research probe")?;
                tx.commit().await.map_err(storage)?;
                return if stored == probe {
                    Ok(WriteOutcome::Existing(stored))
                } else {
                    Err(GovernanceError::conflict(
                        "the probe id already names another frozen probe",
                    ))
                };
            }
            sqlx::query(
                "INSERT INTO research.research_probes
                     (profile_id, probe_id, model_id, manifest, manifest_hash, frozen_at)
                 VALUES ($1, $2, $3, $4::jsonb, $5, $6::timestamptz)",
            )
            .bind(&profile_id)
            .bind(&probe.probe_id)
            .bind(&probe.model_id)
            .bind(&body)
            .bind(&probe.manifest_hash)
            .bind(&frozen_at)
            .execute(&mut *tx)
            .await
            .map_err(storage)?;
            tx.commit().await.map_err(storage)?;
            Ok(WriteOutcome::Created(probe))
        })
    }

    fn probes(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<ResearchProbeManifest>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let rows: Vec<(String,)> = sqlx::query_as(
                "SELECT manifest::text FROM research.research_probes
                  WHERE profile_id = $1
                  ORDER BY frozen_at, probe_id",
            )
            .bind(profile.as_str())
            .fetch_all(&pool)
            .await
            .map_err(storage)?;
            rows.iter()
                .map(|(text,)| parse(text, "research probe"))
                .collect()
        })
    }

    fn probe(
        &self,
        profile: ProfileId,
        probe_id: String,
    ) -> BoxFuture<Result<Option<ResearchProbeManifest>, GovernanceError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let row: Option<(String,)> = sqlx::query_as(
                "SELECT manifest::text FROM research.research_probes
                  WHERE profile_id = $1 AND probe_id = $2",
            )
            .bind(profile.as_str())
            .bind(&probe_id)
            .fetch_optional(&pool)
            .await
            .map_err(storage)?;
            row.as_ref()
                .map(|(text,)| parse(text, "research probe"))
                .transpose()
        })
    }
}
