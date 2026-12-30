//! The `StageStore` implementation for the in-memory stage store.
//!
//! The state machine mirrors the Postgres stage store operation order and error
//! behavior; the in-memory lease, release, and artifact helpers live in sibling
//! modules.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::SystemTime;

use quantrule_api::{Digest, ProfileId, StageArtifact, StageKind, StageRunSummary, StageState};
use quantrule_runtime::adapters::BoxFuture;

use crate::stage::store::{
    MAX_ATTEMPTS, NewStageRun, StageArtifactReferenceKind, StageCancelOutcome, StageClaimOutcome,
    StageCreateOutcome, StageDatasetReference, StageDeleteOutcome, StageDeletion, StageExpiry,
    StageHeartbeatOutcome, StageManifestRef, StageRecord, StageStore, StageStoreError,
    validate_artifact, validate_new_stage,
};

use super::MemoryStages;
use super::artifacts::{
    add_artifact_reference, artifact_cited, artifact_hash_referenced, artifact_hashes,
    artifact_hashes_of, artifact_id_cited, release_artifact_reference,
};
use super::state::{lock, mark_reconciled, stage_releases_for};

impl StageStore for MemoryStages {
    fn create(
        &self,
        profile: ProfileId,
        run: NewStageRun,
    ) -> BoxFuture<Result<StageCreateOutcome, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_new_stage(&run)?;
            let mut state = lock(&inner)?;
            let key = run.stage_run_id.to_string();
            let profile = profile.as_str().to_owned();
            let existing = state.runs.get(&key).cloned();
            state
                .submissions
                .entry((profile, key.clone()))
                .or_insert_with(|| run.submitted_at.clone());
            match existing {
                Some(record) => {
                    // A repeated submission re-arms an unfinished stage so a
                    // lost publish is recovered; a terminal stage is never
                    // re-armed.
                    if record.state == StageState::Queued || record.state == StageState::Running {
                        state.ensure_notification(&key);
                        if let Some(notification) = state.notifications.get_mut(&key)
                            && notification.published
                        {
                            notification.published = false;
                            notification.published_at = None;
                        }
                    }
                    Ok(StageCreateOutcome::Existing(record))
                }
                None => {
                    let record = StageRecord::queued(&run);
                    state.runs.insert(key.clone(), record.clone());
                    state.ensure_notification(&key);
                    Ok(StageCreateOutcome::Created(record))
                }
            }
        })
    }

    fn list(
        &self,
        profile: ProfileId,
        kind: Option<StageKind>,
        status: Option<StageState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<StageRunSummary>, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            let profile = profile.as_str();
            let mut runs: Vec<&StageRecord> = state
                .runs
                .iter()
                .filter(|(key, record)| {
                    state
                        .submissions
                        .contains_key(&(profile.to_owned(), (*key).clone()))
                        && kind.is_none_or(|wanted| wanted == record.kind)
                        && status.is_none_or(|wanted| wanted == record.state)
                })
                .map(|(_, record)| record)
                .collect();
            runs.sort_by(|left, right| {
                right
                    .submitted_at
                    .cmp(&left.submitted_at)
                    .then_with(|| left.stage_run_id.cmp(&right.stage_run_id))
            });
            Ok(runs
                .into_iter()
                .take(limit)
                .map(|record| {
                    let mut summary = record.summary();
                    summary.cited = artifact_cited(&state, record);
                    summary
                })
                .collect())
        })
    }

    fn get(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            if !state
                .submissions
                .contains_key(&(profile.as_str().to_owned(), stage_run_id.clone()))
            {
                return Ok(None);
            }
            Ok(state.runs.get(&stage_run_id).cloned())
        })
    }

    fn get_any(
        &self,
        stage_run_id: String,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state.runs.get(&stage_run_id).cloned())
        })
    }

    fn find_by_artifact(
        &self,
        profile: ProfileId,
        kind: StageKind,
        artifact_id: Digest,
    ) -> BoxFuture<Result<Option<StageRecord>, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state
                .runs
                .values()
                .find(|record| {
                    record.state == StageState::Succeeded
                        && record.kind == kind
                        && record
                            .artifact
                            .as_ref()
                            .is_some_and(|artifact| artifact.artifact_id == artifact_id)
                        && state.submissions.contains_key(&(
                            profile.as_str().to_owned(),
                            record.stage_run_id.to_string(),
                        ))
                })
                .cloned())
        })
    }

    fn claim(
        &self,
        stage_run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<StageClaimOutcome, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        let lease_ttl = self.lease_ttl;
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let Some(record) = state.runs.get(&stage_run_id) else {
                return Ok(StageClaimOutcome::Missing);
            };
            if record.state == StageState::Queued {
                let record = state
                    .runs
                    .get_mut(&stage_run_id)
                    .ok_or_else(|| StageStoreError("the stage vanished".to_owned()))?;
                record.state = StageState::Running;
                record.attempts = 1;
                state.take_lease(&stage_run_id, &holder, lease_ttl);
                let record = state
                    .runs
                    .get(&stage_run_id)
                    .cloned()
                    .ok_or_else(|| StageStoreError("the stage vanished".to_owned()))?;
                return Ok(StageClaimOutcome::Claimed(record));
            }
            if record.state != StageState::Running {
                return Ok(StageClaimOutcome::Terminal(record.clone()));
            }
            let live = state.lease_live(&stage_run_id);
            let own_continuation = continuation.is_some_and(|term| {
                state
                    .leases
                    .get(&stage_run_id)
                    .is_some_and(|lease| lease.term == term && lease.holder == holder)
            });
            if live && (!own_continuation || record.attempts >= MAX_ATTEMPTS) {
                return Ok(StageClaimOutcome::Running(record.clone()));
            }
            if !live && record.attempts >= MAX_ATTEMPTS {
                return Ok(StageClaimOutcome::Exhausted(record.clone()));
            }
            // The conditional update is what makes two claims race safely:
            // only one wins the live lease, the other sees it and skips.
            let record = state
                .runs
                .get_mut(&stage_run_id)
                .ok_or_else(|| StageStoreError("the stage vanished".to_owned()))?;
            record.attempts = record.attempts.saturating_add(1);
            state.take_lease(&stage_run_id, &holder, lease_ttl);
            let record = state
                .runs
                .get(&stage_run_id)
                .cloned()
                .ok_or_else(|| StageStoreError("the stage vanished".to_owned()))?;
            Ok(StageClaimOutcome::Claimed(record))
        })
    }

    fn renew(
        &self,
        stage_run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<StageHeartbeatOutcome, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        let lease_ttl = self.lease_ttl;
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let Some(record) = state.runs.get(&stage_run_id) else {
                return Ok(StageHeartbeatOutcome::Missing);
            };
            let renewed = record.state == StageState::Running
                && state.leases.get(&stage_run_id).is_some_and(|lease| {
                    lease.holder == holder
                        && lease.term == term
                        && lease.expires_at > SystemTime::now()
                });
            if !renewed {
                return Ok(StageHeartbeatOutcome::Stale);
            }
            if let Some(lease) = state.leases.get_mut(&stage_run_id) {
                lease.expires_at = SystemTime::now() + lease_ttl;
            }
            let record = state
                .runs
                .get(&stage_run_id)
                .cloned()
                .ok_or_else(|| StageStoreError("the stage vanished".to_owned()))?;
            Ok(StageHeartbeatOutcome::Renewed(Box::new(record)))
        })
    }

    fn complete(
        &self,
        stage_run_id: String,
        term: u64,
        artifact: StageArtifact,
    ) -> BoxFuture<Result<StageRecord, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_artifact(&artifact)?;
            let mut state = lock(&inner)?;
            let Some(record) = state.runs.get_mut(&stage_run_id) else {
                return Err(StageStoreError(format!("stage {stage_run_id} is unknown")));
            };
            // Only the current lease term can finish. The SQL stores enforce
            // the same predicate; the memory store must agree or a test could
            // accept a stale write production refuses.
            if record.state != StageState::Running || record.lease_term != term {
                return Ok(record.clone());
            }
            record.state = StageState::Succeeded;
            record.artifact = Some(artifact);
            record.error = None;
            state.clear_lease(&stage_run_id);
            state.notifications.remove(&stage_run_id);
            let record = state
                .runs
                .get(&stage_run_id)
                .cloned()
                .ok_or_else(|| StageStoreError("the stage vanished".to_owned()))?;
            Ok(record)
        })
    }

    fn fail(
        &self,
        stage_run_id: String,
        term: u64,
        error: String,
    ) -> BoxFuture<Result<StageRecord, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let Some(record) = state.runs.get_mut(&stage_run_id) else {
                return Err(StageStoreError(format!("stage {stage_run_id} is unknown")));
            };
            if record.state == StageState::Running && record.lease_term == term {
                record.state = StageState::Failed;
                record.error = Some(error);
                state.clear_lease(&stage_run_id);
                state.notifications.remove(&stage_run_id);
            }
            let record = state
                .runs
                .get(&stage_run_id)
                .cloned()
                .ok_or_else(|| StageStoreError("the stage vanished".to_owned()))?;
            Ok(record)
        })
    }

    fn cancel(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<StageCancelOutcome, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            if !state
                .submissions
                .contains_key(&(profile.as_str().to_owned(), stage_run_id.clone()))
            {
                return Ok(StageCancelOutcome::Missing);
            }
            let Some(record) = state.runs.get(&stage_run_id).cloned() else {
                return Ok(StageCancelOutcome::Missing);
            };
            // Only the stage owner may cancel a shared stage. A co-submitter
            // sees the same row and receives a conflict, not a cancellation.
            if record.owner != profile.as_str() || !record.state.is_cancellable() {
                return Ok(StageCancelOutcome::Conflict(record));
            }
            if let Some(record) = state.runs.get_mut(&stage_run_id) {
                record.state = StageState::Cancelled;
            }
            state.clear_lease(&stage_run_id);
            state.notifications.remove(&stage_run_id);
            let record = state
                .runs
                .get(&stage_run_id)
                .cloned()
                .ok_or_else(|| StageStoreError("the stage vanished".to_owned()))?;
            Ok(StageCancelOutcome::Cancelled(record))
        })
    }

    fn delete(
        &self,
        profile: ProfileId,
        stage_run_id: String,
    ) -> BoxFuture<Result<StageDeleteOutcome, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let profile_key = profile.as_str().to_owned();
            if !state
                .submissions
                .contains_key(&(profile_key.clone(), stage_run_id.clone()))
            {
                return Ok(StageDeleteOutcome::Missing);
            }
            let Some(record) = state.runs.get(&stage_run_id).cloned() else {
                return Ok(StageDeleteOutcome::Missing);
            };
            if artifact_cited(&state, &record) {
                return Ok(StageDeleteOutcome::Protected);
            }
            let mut affected = BTreeSet::new();
            affected.insert(profile_key.clone());
            let releases = stage_releases_for(&state, &record, &affected)?;
            state
                .submissions
                .remove(&(profile_key, stage_run_id.clone()));
            let remaining = state
                .submissions
                .keys()
                .any(|(_, submitted)| submitted == &stage_run_id);
            if remaining {
                // The shared row and artifacts stay; the requester's submission
                // and dataset reference are all this profile owns.
                return Ok(StageDeleteOutcome::Deleted(StageDeletion {
                    artifact_hashes: Vec::new(),
                    lease_term: record.lease_term,
                    stage_run_id: record.stage_run_id,
                    releases,
                }));
            }
            state.runs.remove(&stage_run_id);
            state.leases.remove(&stage_run_id);
            state.notifications.remove(&stage_run_id);
            Ok(StageDeleteOutcome::Deleted(StageDeletion {
                artifact_hashes: artifact_hashes(&record),
                lease_term: record.lease_term,
                stage_run_id: record.stage_run_id,
                releases,
            }))
        })
    }

    fn purge_expired(&self, cutoff: &str) -> BoxFuture<Result<StageExpiry, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        let cutoff = cutoff.to_owned();
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let candidate_ids: Vec<String> = state
                .submissions
                .iter()
                .filter(|((_, stage_run_id), submitted)| {
                    submitted.as_str() < cutoff.as_str()
                        && state
                            .runs
                            .get(stage_run_id)
                            .is_some_and(|record| !artifact_cited(&state, record))
                })
                .map(|((_, stage_run_id), _)| stage_run_id.clone())
                .collect();
            let mut candidate_ids = candidate_ids;
            candidate_ids.sort();
            candidate_ids.dedup();
            let mut stages = Vec::new();
            let mut artifact_hashes = Vec::new();
            let mut releases = Vec::new();
            for stage_run_id in candidate_ids {
                let Some(record) = state.runs.get(&stage_run_id).cloned() else {
                    continue;
                };
                let expired_profiles: BTreeSet<String> = state
                    .submissions
                    .iter()
                    .filter(|((_, id), submitted)| {
                        id == &stage_run_id && submitted.as_str() < cutoff.as_str()
                    })
                    .map(|((profile, _), _)| profile.clone())
                    .collect();
                if expired_profiles.is_empty() {
                    continue;
                }
                releases.extend(stage_releases_for(&state, &record, &expired_profiles)?);
                for profile in &expired_profiles {
                    state
                        .submissions
                        .remove(&(profile.clone(), stage_run_id.clone()));
                }
                let remaining = state
                    .submissions
                    .keys()
                    .any(|(_, submitted)| submitted == &stage_run_id);
                if remaining {
                    continue;
                }
                stages.push(StageManifestRef {
                    stage_run_id: record.stage_run_id.clone(),
                    lease_term: record.lease_term,
                });
                artifact_hashes.extend(artifact_hashes_of(&record));
                state.runs.remove(&stage_run_id);
                state.leases.remove(&stage_run_id);
                state.notifications.remove(&stage_run_id);
            }
            stages.sort();
            stages.dedup();
            artifact_hashes.sort();
            artifact_hashes.dedup();
            releases.sort_by(|left, right| {
                left.profile
                    .as_str()
                    .cmp(right.profile.as_str())
                    .then_with(|| left.reference_id.cmp(&right.reference_id))
            });
            Ok(StageExpiry {
                stages,
                artifact_hashes,
                releases,
            })
        })
    }

    fn artifact_referenced(&self, sha256: Digest) -> BoxFuture<Result<bool, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(artifact_hash_referenced(&state, &sha256))
        })
    }

    fn artifact_cited(&self, artifact_id: Digest) -> BoxFuture<Result<bool, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(artifact_id_cited(&state, &artifact_id))
        })
    }

    fn submitted_datasets(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<StageDatasetReference>, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            let mut references = Vec::new();
            for (profile, stage_run_id) in state.submissions.keys() {
                if references.len() >= limit {
                    break;
                }
                if state.reconcile_marks.contains(&(
                    profile.clone(),
                    crate::reconcile::STAGE_MARK.to_owned(),
                    stage_run_id.clone(),
                )) {
                    continue;
                }
                let Some(record) = state.runs.get(stage_run_id) else {
                    continue;
                };
                references.push(StageDatasetReference {
                    profile: ProfileId::parse(profile).map_err(|error| {
                        StageStoreError(format!("a stored stage profile is malformed: {error}"))
                    })?,
                    stage_run_id: record.stage_run_id.clone(),
                    data_version: record.provenance.data_version.clone(),
                });
            }
            references.sort_by(|left, right| {
                left.profile
                    .as_str()
                    .cmp(right.profile.as_str())
                    .then_with(|| left.stage_run_id.cmp(&right.stage_run_id))
            });
            references.truncate(limit);
            Ok(references)
        })
    }

    fn mark_reconciled(
        &self,
        profile: ProfileId,
        kind: &str,
        record_key: String,
    ) -> BoxFuture<Result<(), StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        let kind = kind.to_owned();
        Box::pin(async move {
            let mut state = lock(&inner)?;
            mark_reconciled(&mut state, &profile, kind, record_key);
            Ok(())
        })
    }

    fn add_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
        kind: StageArtifactReferenceKind,
    ) -> BoxFuture<Result<u64, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            Ok(add_artifact_reference(
                &mut state,
                &profile,
                &artifact_id,
                reference_id,
                kind,
            ))
        })
    }

    fn release_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<u64, StageStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            Ok(release_artifact_reference(
                &mut state,
                &profile,
                &artifact_id,
                reference_id,
            ))
        })
    }
}
