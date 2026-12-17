//! The in-memory multi-model governance ledger.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use quantrule_api::{
    AcceptanceDecision, EvidenceContract, ExperimentLedgerEntry, ProfileId, ResearchProbeManifest,
    ResearchProgrammeVersion, ValidatorDecision,
};
use quantrule_runtime::adapters::BoxFuture;

use super::store::{GovernanceError, GovernanceStore, WriteOutcome};
use super::validate::{
    parse_rfc3339_utc, validate_acceptance, validate_acceptance_chain, validate_evidence,
    validate_experiment, validate_probe, validate_programme_version, validate_validator_decision,
};

/// An in-memory governance ledger.
#[derive(Debug, Clone, Default)]
pub struct MemoryGovernanceStore {
    inner: Arc<Mutex<MemoryGovernance>>,
}

#[derive(Debug, Default)]
struct MemoryGovernance {
    programmes: BTreeMap<(String, String, u32), ResearchProgrammeVersion>,
    experiments: BTreeMap<String, Vec<ExperimentLedgerEntry>>,
    evidence: BTreeMap<(String, String), EvidenceContract>,
    validators: BTreeMap<(String, String), ValidatorDecision>,
    acceptances: BTreeMap<(String, String), AcceptanceDecision>,
    probes: BTreeMap<(String, String), ResearchProbeManifest>,
}

fn lock(
    inner: &Arc<Mutex<MemoryGovernance>>,
) -> Result<std::sync::MutexGuard<'_, MemoryGovernance>, GovernanceError> {
    inner
        .lock()
        .map_err(|_| GovernanceError("the governance lock is poisoned".to_owned()))
}

fn order_key(profile: &ProfileId, identity: &str) -> (String, String) {
    (profile.as_str().to_owned(), identity.to_owned())
}

impl GovernanceStore for MemoryGovernanceStore {
    fn create_programme_version(
        &self,
        profile: ProfileId,
        version: ResearchProgrammeVersion,
    ) -> BoxFuture<Result<WriteOutcome<ResearchProgrammeVersion>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_programme_version(&version)?;
            let mut state = lock(&inner)?;
            let key = (
                profile.as_str().to_owned(),
                version.programme_id.clone(),
                version.version,
            );
            if let Some(existing) = state.programmes.get(&key) {
                if existing == &version {
                    return Ok(WriteOutcome::Existing(existing.clone()));
                }
                return Err(GovernanceError::conflict(
                    "the programme version already exists with different content",
                ));
            }
            let mut existing: Vec<u32> = state
                .programmes
                .keys()
                .filter(|(owner, programme, _)| {
                    owner == profile.as_str() && programme == &version.programme_id
                })
                .map(|(_, _, number)| *number)
                .collect();
            existing.sort_unstable();
            let previous = existing.last().copied();
            if version.version != previous.map_or(1, |number| number + 1) {
                return Err(GovernanceError::conflict(format!(
                    "the programme version must be {} for {}",
                    previous.map_or(1, |number| number + 1),
                    version.programme_id
                )));
            }
            if version.parent_version != previous {
                return Err(GovernanceError::conflict(
                    "a programme version must name its immediate parent version",
                ));
            }
            state.programmes.insert(key, version.clone());
            Ok(WriteOutcome::Created(version))
        })
    }

    fn programme_versions(
        &self,
        profile: ProfileId,
        programme_id: String,
    ) -> BoxFuture<Result<Vec<ResearchProgrammeVersion>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            let mut rows: Vec<ResearchProgrammeVersion> = state
                .programmes
                .iter()
                .filter(|((owner, programme, _), _)| {
                    owner == profile.as_str() && programme == &programme_id
                })
                .map(|(_, version)| version.clone())
                .collect();
            rows.sort_by_key(|version| version.version);
            Ok(rows)
        })
    }

    fn programme_version(
        &self,
        profile: ProfileId,
        programme_id: String,
        version: u32,
    ) -> BoxFuture<Result<Option<ResearchProgrammeVersion>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state
                .programmes
                .get(&(profile.as_str().to_owned(), programme_id, version))
                .cloned())
        })
    }

    fn append_experiment(
        &self,
        profile: ProfileId,
        entry: ExperimentLedgerEntry,
    ) -> BoxFuture<Result<WriteOutcome<ExperimentLedgerEntry>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_experiment(&entry)?;
            let mut state = lock(&inner)?;
            let rows = state
                .experiments
                .entry(profile.as_str().to_owned())
                .or_default();
            if let Some(existing) = rows
                .iter()
                .find(|row| row.experiment_id == entry.experiment_id)
            {
                if existing == &entry {
                    return Ok(WriteOutcome::Existing(existing.clone()));
                }
                return Err(GovernanceError::conflict(
                    "the experiment id already names another immutable entry",
                ));
            }
            if let Some(parent) = &entry.amendment_of
                && !rows.iter().any(|row| &row.experiment_id == parent)
            {
                return Err(GovernanceError::conflict(format!(
                    "the amended experiment {parent} is unknown"
                )));
            }
            let timestamp = parse_rfc3339_utc(&entry.preregistered_at, "preregistered_at")?;
            if let Some(last) = rows.last() {
                let previous = parse_rfc3339_utc(&last.preregistered_at, "preregistered_at")?;
                if timestamp < previous {
                    return Err(GovernanceError::conflict(
                        "the experiment ledger is chronological; the timestamp is before the last entry",
                    ));
                }
            }
            rows.push(entry.clone());
            Ok(WriteOutcome::Created(entry))
        })
    }

    fn experiments(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ExperimentLedgerEntry>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state
                .experiments
                .get(profile.as_str())
                .map(|rows| rows.iter().take(limit.max(1)).cloned().collect())
                .unwrap_or_default())
        })
    }

    fn append_evidence(
        &self,
        profile: ProfileId,
        record: EvidenceContract,
    ) -> BoxFuture<Result<WriteOutcome<EvidenceContract>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_evidence(&record)?;
            let mut state = lock(&inner)?;
            let key = order_key(&profile, &record.evidence_id);
            if let Some(existing) = state.evidence.get(&key) {
                if existing == &record {
                    return Ok(WriteOutcome::Existing(existing.clone()));
                }
                return Err(GovernanceError::conflict(
                    "the evidence id already names another immutable record",
                ));
            }
            state.evidence.insert(key, record.clone());
            Ok(WriteOutcome::Created(record))
        })
    }

    fn evidence(
        &self,
        profile: ProfileId,
        claim_id: Option<String>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<EvidenceContract>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state
                .evidence
                .iter()
                .filter(|((owner, _), record)| {
                    owner == profile.as_str()
                        && claim_id
                            .as_ref()
                            .is_none_or(|claim| claim == &record.claim_id)
                })
                .map(|(_, record)| record.clone())
                .take(limit.max(1))
                .collect())
        })
    }

    fn evidence_record(
        &self,
        profile: ProfileId,
        evidence_id: String,
    ) -> BoxFuture<Result<Option<EvidenceContract>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state
                .evidence
                .get(&order_key(&profile, &evidence_id))
                .cloned())
        })
    }

    fn append_validator_decision(
        &self,
        profile: ProfileId,
        decision: ValidatorDecision,
    ) -> BoxFuture<Result<WriteOutcome<ValidatorDecision>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_validator_decision(&decision)?;
            let mut state = lock(&inner)?;
            if !state
                .evidence
                .contains_key(&order_key(&profile, &decision.evidence_id))
            {
                return Err(GovernanceError::conflict(format!(
                    "the evidence record {} is unknown",
                    decision.evidence_id
                )));
            }
            let key = order_key(&profile, &decision.decision_id);
            if let Some(existing) = state.validators.get(&key) {
                if existing == &decision {
                    return Ok(WriteOutcome::Existing(existing.clone()));
                }
                return Err(GovernanceError::conflict(
                    "the validator decision id already names another immutable decision",
                ));
            }
            state.validators.insert(key, decision.clone());
            Ok(WriteOutcome::Created(decision))
        })
    }

    fn validator_decisions(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ValidatorDecision>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state
                .validators
                .iter()
                .filter(|((owner, _), _)| owner == profile.as_str())
                .map(|(_, decision)| decision.clone())
                .rev()
                .take(limit.max(1))
                .collect())
        })
    }

    fn append_acceptance(
        &self,
        profile: ProfileId,
        decision: AcceptanceDecision,
    ) -> BoxFuture<Result<WriteOutcome<AcceptanceDecision>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_acceptance(&decision)?;
            let mut state = lock(&inner)?;
            let evidence = state
                .evidence
                .get(&order_key(&profile, &decision.evidence_id))
                .ok_or_else(|| {
                    GovernanceError::conflict(format!(
                        "the evidence record {} is unknown",
                        decision.evidence_id
                    ))
                })?;
            let validator = state
                .validators
                .get(&order_key(&profile, &decision.decision_id))
                .ok_or_else(|| {
                    GovernanceError::conflict(format!(
                        "the validator decision {} is unknown",
                        decision.decision_id
                    ))
                })?;
            validate_acceptance_chain(evidence, validator, &decision)?;
            let key = order_key(&profile, &decision.acceptance_id);
            if let Some(existing) = state.acceptances.get(&key) {
                if existing == &decision {
                    return Ok(WriteOutcome::Existing(existing.clone()));
                }
                return Err(GovernanceError::conflict(
                    "the acceptance decision id already names another immutable decision",
                ));
            }
            state.acceptances.insert(key, decision.clone());
            Ok(WriteOutcome::Created(decision))
        })
    }

    fn acceptances(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<AcceptanceDecision>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state
                .acceptances
                .iter()
                .filter(|((owner, _), _)| owner == profile.as_str())
                .map(|(_, decision)| decision.clone())
                .rev()
                .take(limit.max(1))
                .collect())
        })
    }

    fn freeze_probe(
        &self,
        profile: ProfileId,
        probe: ResearchProbeManifest,
        _frozen_at: String,
    ) -> BoxFuture<Result<WriteOutcome<ResearchProbeManifest>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_probe(&probe)?;
            let mut state = lock(&inner)?;
            let key = order_key(&profile, &probe.probe_id);
            if let Some(existing) = state.probes.get(&key) {
                if existing == &probe {
                    return Ok(WriteOutcome::Existing(existing.clone()));
                }
                return Err(GovernanceError::conflict(
                    "the probe id already names another frozen probe",
                ));
            }
            state.probes.insert(key, probe.clone());
            Ok(WriteOutcome::Created(probe))
        })
    }

    fn probes(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<ResearchProbeManifest>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state
                .probes
                .iter()
                .filter(|((owner, _), _)| owner == profile.as_str())
                .map(|(_, probe)| probe.clone())
                .collect())
        })
    }

    fn probe(
        &self,
        profile: ProfileId,
        probe_id: String,
    ) -> BoxFuture<Result<Option<ResearchProbeManifest>, GovernanceError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state.probes.get(&order_key(&profile, &probe_id)).cloned())
        })
    }
}
