//! The in-memory research ledger, for tests and a local process.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use quantrule_api::{
    BaselineRecord, Digest, ImprovementDecision, ImprovementManifest, ImprovementRunDetail,
    ImprovementRunState, ImprovementRunSummary, ImprovementTier, InvalidationRecord, ProfileId,
    RunId,
};
use quantrule_runtime::adapters::BoxFuture;

use super::access::{access_key, same_identity};
use super::store::{
    CreateOutcome, DecisionWrite, ImprovementStore, ImprovementStoreError, ResearchArchiveOutcome,
    ResearchDatasetReference, ResearchEraseOutcome, ResearchEraseReceipt, ResearchNotification,
    validate_baseline, validate_decision_registry, validate_invalidation,
};

/// An in-memory research ledger.
#[derive(Debug, Clone, Default)]
pub struct MemoryImprovementStore {
    inner: Arc<Mutex<MemoryState>>,
}

#[derive(Debug, Default)]
struct MemoryState {
    runs: BTreeMap<(String, String), ImprovementRunDetail>,
    baselines: BTreeMap<(String, String), BaselineRecord>,
    invalidations: BTreeMap<(String, String), InvalidationRecord>,
    archived: BTreeMap<(String, String), String>,
    sequences: BTreeMap<(String, String, String), u32>,
    tombstones: BTreeSet<(String, String)>,
    accesses: BTreeMap<(String, String, String), Vec<(u32, String)>>,
    resets: BTreeMap<(String, String, String), BTreeSet<u32>>,
    research_outbox: BTreeMap<i64, ResearchNotification>,
    next_research_event_id: i64,
    reconcile_marks: BTreeSet<(String, String, String)>,
}

fn lock(
    inner: &Arc<Mutex<MemoryState>>,
) -> Result<std::sync::MutexGuard<'_, MemoryState>, ImprovementStoreError> {
    inner
        .lock()
        .map_err(|_| ImprovementStoreError("the research lock is poisoned".to_owned()))
}

impl ImprovementStore for MemoryImprovementStore {
    fn create(
        &self,
        profile: ProfileId,
        manifest: ImprovementManifest,
        created_at: String,
    ) -> BoxFuture<Result<CreateOutcome, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            manifest
                .validate()
                .map_err(|error| ImprovementStoreError(error.to_string()))?;
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), manifest.improvement_id.clone());
            if let Some(existing) = state.runs.get(&key) {
                if existing.manifest == manifest {
                    return Ok(CreateOutcome::Existing(existing.clone()));
                }
                return Err(ImprovementStoreError::id_conflict());
            }
            let access = access_key(&manifest);
            if access.is_some()
                && let Some(existing) = state
                    .runs
                    .values()
                    .find(|record| same_identity(&record.manifest, &manifest))
            {
                return Ok(CreateOutcome::Existing(existing.clone()));
            }
            if let Some(access) = access {
                let access = (
                    profile.as_str().to_owned(),
                    manifest.partition.as_str().to_owned(),
                    access,
                );
                let next = state
                    .accesses
                    .get(&access)
                    .and_then(|rows| rows.last())
                    .map_or(1, |(index, _)| index + 1);
                let allowed = state
                    .resets
                    .get(&access)
                    .and_then(|indices| indices.last())
                    .copied()
                    .unwrap_or(0);
                if next > 1 && allowed < next {
                    return Err(ImprovementStoreError(format!(
                        "the {} access is already used; a NewHypothesis decision must authorize another",
                        manifest.partition.as_str()
                    )));
                }
                state
                    .accesses
                    .entry(access)
                    .or_default()
                    .push((next, manifest.improvement_id.clone()));
            }
            let detail = detail(&manifest, created_at);
            state.runs.insert(key, detail.clone());
            Ok(CreateOutcome::Created(detail))
        })
    }

    fn find_rerun(
        &self,
        profile: ProfileId,
        manifest: ImprovementManifest,
    ) -> BoxFuture<Result<Option<ImprovementRunDetail>, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            if access_key(&manifest).is_none() {
                return Ok(None);
            }
            let state = lock(&inner)?;
            Ok(state
                .runs
                .iter()
                .find(|((owner, _), record)| {
                    owner == profile.as_str() && same_identity(&record.manifest, &manifest)
                })
                .map(|(_, record)| record.clone()))
        })
    }

    fn allocate_improvement_sequence(
        &self,
        profile: ProfileId,
        tier: ImprovementTier,
        date: String,
    ) -> BoxFuture<Result<u32, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), tier.as_str().to_owned(), date);
            if !state.sequences.contains_key(&key) {
                let prefix = format!("{}-{}-", tier.id_prefix(), key.2);
                let existing = state
                    .runs
                    .keys()
                    .filter(|(owner, _)| owner == profile.as_str())
                    .filter_map(|(_, id)| id.strip_prefix(&prefix))
                    .filter_map(|sequence| sequence.parse::<u32>().ok())
                    .max()
                    .unwrap_or(0);
                let tombstoned = state
                    .tombstones
                    .iter()
                    .filter(|(owner, _)| owner == profile.as_str())
                    .filter_map(|(_, id)| id.strip_prefix(&prefix))
                    .filter_map(|sequence| sequence.parse::<u32>().ok())
                    .max()
                    .unwrap_or(0);
                state
                    .sequences
                    .insert(key.clone(), existing.max(tombstoned));
            }
            let next = state.sequences.get_mut(&key).ok_or_else(|| {
                ImprovementStoreError("the research sequence was not seeded".to_owned())
            })?;
            *next = next.saturating_add(1);
            Ok(*next)
        })
    }

    fn link_run(
        &self,
        profile: ProfileId,
        improvement_id: String,
        pipeline_run_id: RunId,
        submitted_at: String,
    ) -> BoxFuture<Result<ImprovementRunDetail, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), improvement_id);
            let record = state.runs.get_mut(&key).ok_or_else(|| {
                ImprovementStoreError("the improvement record is unknown".to_owned())
            })?;
            if record.state != ImprovementRunState::Created {
                return Err(ImprovementStoreError(
                    "the pipeline run is already linked or decided".to_owned(),
                ));
            }
            record.pipeline_run_id = Some(pipeline_run_id);
            record.state = ImprovementRunState::Submitted;
            record.submitted_at = Some(submitted_at);
            Ok(record.clone())
        })
    }

    fn link_digest(
        &self,
        profile: ProfileId,
        improvement_id: String,
        canonical_digest: Digest,
    ) -> BoxFuture<Result<ImprovementRunDetail, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), improvement_id);
            let record = state.runs.get_mut(&key).ok_or_else(|| {
                ImprovementStoreError("the improvement record is unknown".to_owned())
            })?;
            if record.state == ImprovementRunState::Created {
                return Err(ImprovementStoreError(
                    "a canonical digest needs a submitted pipeline run".to_owned(),
                ));
            }
            if record.canonical_digest.is_some() {
                return Err(ImprovementStoreError(
                    "the canonical digest is already recorded".to_owned(),
                ));
            }
            record.canonical_digest = Some(canonical_digest);
            Ok(record.clone())
        })
    }

    fn decide_with_registry(
        &self,
        profile: ProfileId,
        improvement_id: String,
        write: DecisionWrite,
    ) -> BoxFuture<Result<ImprovementRunDetail, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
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
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), improvement_id);
            let record = state.runs.get(&key).ok_or_else(|| {
                ImprovementStoreError("the improvement record is unknown".to_owned())
            })?;
            if record.state == ImprovementRunState::Created {
                return Err(ImprovementStoreError(
                    "a decision needs a submitted pipeline run".to_owned(),
                ));
            }
            if record.state == ImprovementRunState::Decided {
                return Err(ImprovementStoreError(
                    "the decision is already recorded".to_owned(),
                ));
            }
            if decision == ImprovementDecision::Accepted && record.canonical_digest.is_none() {
                return Err(ImprovementStoreError(
                    "an accepted decision needs the canonical digest".to_owned(),
                ));
            }
            if let Some(baseline) = &baseline {
                let baseline_key = (profile.as_str().to_owned(), baseline.baseline_id.clone());
                if state.baselines.contains_key(&baseline_key) {
                    return Err(ImprovementStoreError(
                        "the baseline id already exists".to_owned(),
                    ));
                }
            }
            if let Some(invalidation) = &invalidation {
                let invalidation_key = (
                    profile.as_str().to_owned(),
                    invalidation.invalidation_id.clone(),
                );
                if state.invalidations.contains_key(&invalidation_key) {
                    return Err(ImprovementStoreError(
                        "the invalidation id already exists".to_owned(),
                    ));
                }
            }
            if let Some(record) = baseline.as_mut() {
                record.supersedes = current_baseline_id(&state, &profile, record.tier);
            }
            let record = {
                let record = state.runs.get_mut(&key).ok_or_else(|| {
                    ImprovementStoreError("the improvement record is unknown".to_owned())
                })?;
                record.state = ImprovementRunState::Decided;
                record.decision = Some(decision);
                record.decision_note = Some(note);
                record.decided_at = Some(decided_at.clone());
                record.clone()
            };
            if let Some(baseline) = baseline {
                state.baselines.insert(
                    (profile.as_str().to_owned(), baseline.baseline_id.clone()),
                    baseline,
                );
            }
            if let Some(invalidation) = invalidation {
                state.invalidations.insert(
                    (
                        profile.as_str().to_owned(),
                        invalidation.invalidation_id.clone(),
                    ),
                    invalidation,
                );
            }
            if !state
                .research_outbox
                .values()
                .any(|row| row.profile == profile && row.improvement_id == key.1)
            {
                let event_id = state.next_research_event_id;
                state.next_research_event_id = state.next_research_event_id.saturating_add(1);
                state.research_outbox.insert(
                    event_id,
                    ResearchNotification {
                        event_id,
                        profile: profile.clone(),
                        improvement_id: key.1.clone(),
                        decision: decision.as_str().to_owned(),
                    },
                );
            }
            let manifest = state
                .runs
                .get(&key)
                .ok_or_else(|| {
                    ImprovementStoreError("the improvement record is unknown".to_owned())
                })?
                .manifest
                .clone();
            if decision == ImprovementDecision::NewHypothesis
                && let Some(access) = access_key(&manifest)
            {
                let access = (
                    profile.as_str().to_owned(),
                    manifest.partition.as_str().to_owned(),
                    access,
                );
                let consumed = state
                    .accesses
                    .get(&access)
                    .is_some_and(|rows| rows.iter().any(|(_, id)| id == &key.1));
                if consumed {
                    let next = state
                        .accesses
                        .get(&access)
                        .and_then(|rows| rows.last())
                        .map_or(1, |(index, _)| index + 1);
                    state.resets.entry(access).or_default().insert(next);
                }
            }
            Ok(record)
        })
    }

    fn decide(
        &self,
        profile: ProfileId,
        improvement_id: String,
        decision: ImprovementDecision,
        note: String,
        decided_at: String,
    ) -> BoxFuture<Result<ImprovementRunDetail, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            if note.trim().is_empty() {
                return Err(ImprovementStoreError(
                    "a decision needs a non-empty note".to_owned(),
                ));
            }
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), improvement_id);
            let record = state.runs.get_mut(&key).ok_or_else(|| {
                ImprovementStoreError("the improvement record is unknown".to_owned())
            })?;
            if record.state == ImprovementRunState::Created {
                return Err(ImprovementStoreError(
                    "a decision needs a submitted pipeline run".to_owned(),
                ));
            }
            if record.state == ImprovementRunState::Decided {
                return Err(ImprovementStoreError(
                    "the decision is already recorded".to_owned(),
                ));
            }
            if decision == ImprovementDecision::Accepted && record.canonical_digest.is_none() {
                return Err(ImprovementStoreError(
                    "an accepted decision needs the canonical digest".to_owned(),
                ));
            }
            record.state = ImprovementRunState::Decided;
            record.decision = Some(decision);
            record.decision_note = Some(note);
            record.decided_at = Some(decided_at.clone());
            let detail = record.clone();
            if !state
                .research_outbox
                .values()
                .any(|row| row.profile == profile && row.improvement_id == key.1)
            {
                let event_id = state.next_research_event_id;
                state.next_research_event_id = state.next_research_event_id.saturating_add(1);
                state.research_outbox.insert(
                    event_id,
                    ResearchNotification {
                        event_id,
                        profile: profile.clone(),
                        improvement_id: key.1.clone(),
                        decision: decision.as_str().to_owned(),
                    },
                );
            }
            Ok(detail)
        })
    }

    fn list(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ImprovementRunSummary>, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            let mut rows: Vec<(&(String, String), &ImprovementRunDetail)> = state
                .runs
                .iter()
                .filter(|((owner, _), _)| owner == profile.as_str())
                .filter(|(key, _)| !state.archived.contains_key(*key))
                .collect();
            rows.sort_by(|(_, left), (_, right)| {
                right
                    .created_at
                    .cmp(&left.created_at)
                    .then_with(|| left.improvement_id.cmp(&right.improvement_id))
            });
            Ok(rows
                .into_iter()
                .take(limit)
                .map(|(key, record)| {
                    let mut summary = record.summary();
                    summary.archived_at = state.archived.get(key).cloned();
                    summary
                })
                .collect())
        })
    }

    fn list_including_archived(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ImprovementRunSummary>, ImprovementStoreError>> {
        self.list_filtered(profile, None, None, true, limit)
    }

    fn list_filtered(
        &self,
        profile: ProfileId,
        tier: Option<ImprovementTier>,
        state_filter: Option<ImprovementRunState>,
        include_archived: bool,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ImprovementRunSummary>, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            let mut rows: Vec<(&(String, String), &ImprovementRunDetail)> = state
                .runs
                .iter()
                .filter(|((owner, _), _)| owner == profile.as_str())
                .filter(|(key, _)| include_archived || !state.archived.contains_key(*key))
                .filter(|(_, record)| tier.is_none_or(|wanted| wanted == record.manifest.tier))
                .filter(|(_, record)| state_filter.is_none_or(|wanted| wanted == record.state))
                .collect();
            rows.sort_by(|(_, left), (_, right)| {
                right
                    .created_at
                    .cmp(&left.created_at)
                    .then_with(|| left.improvement_id.cmp(&right.improvement_id))
            });
            Ok(rows
                .into_iter()
                .take(limit)
                .map(|(key, record)| {
                    let mut summary = record.summary();
                    summary.archived_at = state.archived.get(key).cloned();
                    summary
                })
                .collect())
        })
    }

    fn get(
        &self,
        profile: ProfileId,
        improvement_id: String,
    ) -> BoxFuture<Result<Option<ImprovementRunDetail>, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            Ok(lock(&inner)?
                .runs
                .get(&(profile.as_str().to_owned(), improvement_id))
                .cloned())
        })
    }

    fn archive(
        &self,
        profile: ProfileId,
        improvement_id: String,
        archived_at: String,
    ) -> BoxFuture<Result<ResearchArchiveOutcome, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), improvement_id);
            let Some(record) = state.runs.get(&key).cloned() else {
                return Ok(ResearchArchiveOutcome::Missing);
            };
            if state.archived.contains_key(&key) {
                return Ok(ResearchArchiveOutcome::AlreadyArchived);
            }
            state.archived.insert(key, archived_at.clone());
            let mut summary = record.summary();
            summary.archived_at = Some(archived_at);
            Ok(ResearchArchiveOutcome::Archived(summary))
        })
    }

    fn erase(
        &self,
        profile: ProfileId,
        improvement_id: String,
    ) -> BoxFuture<Result<ResearchEraseOutcome, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), improvement_id.clone());
            let Some(record) = state.runs.get(&key).cloned() else {
                return Ok(ResearchEraseOutcome::Missing);
            };
            if !state.archived.contains_key(&key) {
                return Ok(ResearchEraseOutcome::NotArchived);
            }
            if record.state == ImprovementRunState::Decided {
                return Ok(ResearchEraseOutcome::Protected);
            }
            state.tombstones.insert(key.clone());
            state.runs.remove(&key);
            state.archived.remove(&key);
            Ok(ResearchEraseOutcome::Erased(ResearchEraseReceipt {
                improvement_id,
                data_version: record.manifest.data_version,
            }))
        })
    }

    fn submitted_datasets(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ResearchDatasetReference>, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            state
                .runs
                .iter()
                .filter(|((profile, improvement_id), _)| {
                    !state.reconcile_marks.contains(&(
                        profile.clone(),
                        crate::reconcile::RESEARCH_MARK.to_owned(),
                        (*improvement_id).clone(),
                    ))
                })
                .take(limit)
                .map(|((profile, _), record)| {
                    Ok(ResearchDatasetReference {
                        profile: ProfileId::parse(profile).map_err(|error| {
                            ImprovementStoreError(format!("a stored profile is malformed: {error}"))
                        })?,
                        improvement_id: record.improvement_id.clone(),
                        data_version: record.manifest.data_version.clone(),
                    })
                })
                .collect()
        })
    }

    fn mark_reconciled(
        &self,
        profile: ProfileId,
        kind: &str,
        record_key: String,
    ) -> BoxFuture<Result<(), ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        let kind = kind.to_owned();
        Box::pin(async move {
            let mut state = lock(&inner)?;
            state
                .reconcile_marks
                .insert((profile.as_str().to_owned(), kind, record_key));
            Ok(())
        })
    }

    fn add_baseline(
        &self,
        profile: ProfileId,
        record: BaselineRecord,
    ) -> BoxFuture<Result<BaselineRecord, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_baseline(&record)?;
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), record.baseline_id.clone());
            if state.baselines.contains_key(&key) {
                return Err(ImprovementStoreError(
                    "the baseline id already exists".to_owned(),
                ));
            }
            state.baselines.insert(key, record.clone());
            Ok(record)
        })
    }

    fn add_invalidation(
        &self,
        profile: ProfileId,
        record: InvalidationRecord,
    ) -> BoxFuture<Result<InvalidationRecord, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            validate_invalidation(&record)?;
            let mut state = lock(&inner)?;
            let key = (profile.as_str().to_owned(), record.invalidation_id.clone());
            if state.invalidations.contains_key(&key) {
                return Err(ImprovementStoreError(
                    "the invalidation id already exists".to_owned(),
                ));
            }
            state.invalidations.insert(key, record.clone());
            Ok(record)
        })
    }

    fn baselines(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<BaselineRecord>, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            let mut rows: Vec<BaselineRecord> = state
                .baselines
                .iter()
                .filter(|((owner, _), _)| owner == profile.as_str())
                .map(|(_, record)| record.clone())
                .collect();
            rows.sort_by(|left, right| {
                right
                    .accepted_on
                    .cmp(&left.accepted_on)
                    .then_with(|| right.created_at.cmp(&left.created_at))
                    .then_with(|| left.baseline_id.cmp(&right.baseline_id))
            });
            Ok(rows)
        })
    }

    fn invalidations(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<InvalidationRecord>, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            let mut rows: Vec<InvalidationRecord> = state
                .invalidations
                .iter()
                .filter(|((owner, _), _)| owner == profile.as_str())
                .map(|(_, record)| record.clone())
                .collect();
            rows.sort_by(|left, right| {
                right
                    .date
                    .cmp(&left.date)
                    .then_with(|| left.invalidation_id.cmp(&right.invalidation_id))
            });
            Ok(rows)
        })
    }

    fn pending_research_notifications(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ResearchNotification>, ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = lock(&inner)?;
            Ok(state
                .research_outbox
                .values()
                .take(limit)
                .cloned()
                .collect())
        })
    }

    fn research_notification_published(
        &self,
        event_id: i64,
    ) -> BoxFuture<Result<(), ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = lock(&inner)?;
            state
                .research_outbox
                .remove(&event_id)
                .map(|_| ())
                .ok_or_else(|| {
                    ImprovementStoreError(format!("research outbox event {event_id} is unknown"))
                })
        })
    }

    fn research_notification_failed(
        &self,
        event_id: i64,
        _error: String,
    ) -> BoxFuture<Result<(), ImprovementStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            if lock(&inner)?.research_outbox.contains_key(&event_id) {
                Ok(())
            } else {
                Err(ImprovementStoreError(format!(
                    "research outbox event {event_id} is unknown"
                )))
            }
        })
    }
}

fn current_baseline_id(
    state: &MemoryState,
    profile: &ProfileId,
    tier: ImprovementTier,
) -> Option<String> {
    state
        .baselines
        .iter()
        .filter(|((owner, _), row)| owner == profile.as_str() && row.tier == tier)
        .find(|(_, row)| {
            !state.baselines.values().any(|other| {
                other.tier == tier && other.supersedes.as_deref() == Some(row.baseline_id.as_str())
            })
        })
        .map(|(_, row)| row.baseline_id.clone())
}

fn detail(manifest: &ImprovementManifest, created_at: String) -> ImprovementRunDetail {
    ImprovementRunDetail {
        improvement_id: manifest.improvement_id.clone(),
        tier: manifest.tier,
        state: ImprovementRunState::Created,
        decision: None,
        decision_note: None,
        manifest: manifest.clone(),
        pipeline_run_id: None,
        canonical_digest: None,
        created_at,
        submitted_at: None,
        decided_at: None,
    }
}

/// The seeded accepted model baseline rows.
///
/// Three pre-reset historical rows remain readable; `MODEL-2026-12-15-01` and
/// `MODEL-2026-12-24-01` are retained as superseded history and
/// `MODEL-2026-12-25-01` is the current revalidated baseline for
/// `model:price-core@2026-12-25`.
#[must_use]
pub fn seeded_baselines() -> Vec<BaselineRecord> {
    let historical = [
        (
            "MODEL-2026-11-04-04..05",
            "1m, 4 ATR over 20 bars, BTCUSD/ETHUSD/XAUUSD; dev and validation pass",
            None,
        ),
        (
            "MODEL-2026-11-04-06..07",
            "1m, 5-bar compression range, next-bar boundary touch; dev and validation pass; second use of model_validation disclosed",
            Some("MODEL-2026-11-04-04..05"),
        ),
        (
            "MODEL-2026-11-04-10..11",
            "5m fresh-onset range; dev and validation pass; third use of model_validation disclosed",
            Some("MODEL-2026-11-04-06..07"),
        ),
    ]
    .into_iter()
    .map(|(id, scope, supersedes)| BaselineRecord {
        model_version: None,
        baseline_id: id.to_owned(),
        tier: ImprovementTier::Model,
        run_id: Some(id.to_owned()),
        improvement_id: None,
        accepted_by: "Human".to_owned(),
        accepted_on: "2026-11-04".to_owned(),
        scope: scope.to_owned(),
        supersedes: supersedes.map(str::to_owned),
        created_at: "2026-11-04T00:00:00Z".to_owned(),
    });
    let previous = BaselineRecord {
        model_version: Some("model:price-core@2026-12-13".to_owned()),
        baseline_id: "MODEL-2026-12-15-01".to_owned(),
        tier: ImprovementTier::Model,
        run_id: Some("MODEL-2026-12-15-01".to_owned()),
        improvement_id: None,
        accepted_by: "Human".to_owned(),
        accepted_on: "2026-12-15".to_owned(),
        scope: "Magnitude claim set CELL-15 (rvol_fast -> abs_return_atr) and CELL-57 (signal.rvol_expansion -> range_atr); validation on model_validation 2021-2022, 1h, 20-bar horizon, 0 bps".to_owned(),
        supersedes: Some("MODEL-2026-11-04-10..11".to_owned()),
        created_at: "2026-12-15T00:00:00Z".to_owned(),
    };
    let revalidated = BaselineRecord {
        model_version: Some("model:price-core@2026-12-24".to_owned()),
        baseline_id: "MODEL-2026-12-24-01".to_owned(),
        tier: ImprovementTier::Model,
        run_id: Some("MODEL-2026-12-24-01".to_owned()),
        improvement_id: None,
        accepted_by: "Human".to_owned(),
        accepted_on: "2026-12-24".to_owned(),
        scope: "Revalidated magnitude claim set CLM-0038 (rvol_fast -> abs_return_atr) and CLM-0172 (signal.rvol_expansion -> range_atr) under model:price-core@2026-12-24 and registry 2026-12-24.1; validation on model_validation 2021-2022, 1h, 20-bar horizon, 0 bps".to_owned(),
        supersedes: Some("MODEL-2026-12-15-01".to_owned()),
        created_at: "2026-12-24T00:00:00Z".to_owned(),
    };
    let current = BaselineRecord {
        model_version: Some("model:price-core@2026-12-25".to_owned()),
        baseline_id: "MODEL-2026-12-25-01".to_owned(),
        tier: ImprovementTier::Model,
        run_id: Some("MODEL-2026-12-25-01".to_owned()),
        improvement_id: None,
        accepted_by: "Human".to_owned(),
        accepted_on: "2026-12-25".to_owned(),
        scope: "Revalidated magnitude claim set CLM-0038 (rvol_fast -> abs_return_atr) and CLM-0172 (signal.rvol_expansion -> range_atr) under model:price-core@2026-12-25 and registry 2026-12-25.1; validation on model_validation 2021-2022, 1h, 20-bar horizon, 0 bps".to_owned(),
        supersedes: Some("MODEL-2026-12-24-01".to_owned()),
        created_at: "2026-12-25T00:00:00Z".to_owned(),
    };
    historical.chain([previous, revalidated, current]).collect()
}
