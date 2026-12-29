//! In-memory simulation repository for the route tests.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use quantrule_api::{MarkOrigin, ProfileId, SimulationStatus};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_simulation::{CheckRecord, Selection};
use quantrule_simulation_service::records::{
    DecisionRecord, MarkRecord, NewSimulation, RunRecord, SimulationSummary, action_text,
    origin_text, side_text,
};
use quantrule_simulation_service::store::{
    ArchiveOutcome, EraseOutcome, EraseReceipt, SimulationStore, StoreError as RepositoryError,
};

#[derive(Default)]
struct Inner {
    runs: BTreeMap<(String, String), RunRecord>,
    marks: BTreeMap<(String, String, String), MarkRecord>,
    archived: BTreeMap<(String, String), String>,
}

/// An in-memory simulation repository with the same contract as Postgres.
#[derive(Clone, Default)]
pub struct MemoryStore {
    inner: Arc<Mutex<Inner>>,
}

impl MemoryStore {
    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().expect("store lock")
    }

    fn recount(&self, inner: &mut Inner, profile: &str, sim_id: &str) {
        let marks: Vec<MarkRecord> = inner
            .marks
            .iter()
            .filter(|((profile_id, sid, _), _)| profile_id == profile && sid == sim_id)
            .map(|(_, mark)| mark.clone())
            .collect();
        let human: Vec<&MarkRecord> = marks
            .iter()
            .filter(|mark| mark.origin == MarkOrigin::Human)
            .collect();
        let oracle = marks
            .iter()
            .filter(|mark| mark.origin == MarkOrigin::Oracle)
            .count() as u64;
        let mut charts: Vec<u64> = human.iter().map(|mark| mark.chart).collect();
        charts.sort_unstable();
        charts.dedup();
        let Some(run) = inner.runs.get_mut(&(profile.to_owned(), sim_id.to_owned())) else {
            return;
        };
        run.human_marks = human.len() as u64;
        run.oracle_marks = oracle;
        run.marked_windows = charts.len() as u64;
    }
}

fn not_found() -> RepositoryError {
    RepositoryError::NotFound
}

impl SimulationStore for MemoryStore {
    fn create(
        &self,
        profile: ProfileId,
        run: NewSimulation,
    ) -> BoxFuture<Result<RunRecord, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock();
            let key = (profile.as_str().to_owned(), run.sim_id.clone());
            if let Some(existing) = inner.runs.get(&key) {
                return Ok(existing.clone());
            }
            let record = RunRecord {
                sim_id: run.sim_id,
                premise: run.premise,
                bundle: run.bundle,
                inputs: run.inputs,
                inputs_digest: run.inputs_digest,
                seed: run.seed,
                criteria: run.criteria,
                data_version: run.data_version,
                model_version: run.model_version,
                registry_version: run.registry_version,
                partition: run.partition,
                window_spec: run.window_spec,
                oracle_spec: run.oracle_spec,
                check_config: run.check_config,
                selection: None,
                status: SimulationStatus::Draft,
                check_result: None,
                decision: None,
                created_at: run.created_at,
                human_marks: 0,
                oracle_marks: 0,
                marked_windows: 0,
            };
            inner.runs.insert(key, record.clone());
            Ok(record)
        })
    }

    fn list(
        &self,
        profile: ProfileId,
        status: Option<SimulationStatus>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<SimulationSummary>, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let inner = store.lock();
            let mut rows: Vec<(&(String, String), &RunRecord)> = inner
                .runs
                .iter()
                .filter(|((profile_id, _), _)| profile_id == profile.as_str())
                .filter(|((profile_id, sim_id), _)| {
                    !inner
                        .archived
                        .contains_key(&(profile_id.clone(), sim_id.clone()))
                })
                .filter(|(_, run)| status.is_none_or(|status| run.status == status))
                .collect();
            rows.sort_by(|(_, left), (_, right)| {
                right
                    .created_at
                    .cmp(&left.created_at)
                    .then_with(|| left.sim_id.cmp(&right.sim_id))
            });
            Ok(rows
                .into_iter()
                .take(limit)
                .map(|(key, run)| {
                    let mut summary = run.summary();
                    summary.archived_at = inner.archived.get(key).cloned();
                    summary
                })
                .collect())
        })
    }

    fn list_including_archived(
        &self,
        profile: ProfileId,
        status: Option<SimulationStatus>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<SimulationSummary>, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let inner = store.lock();
            let mut rows: Vec<(&(String, String), &RunRecord)> = inner
                .runs
                .iter()
                .filter(|((profile_id, _), _)| profile_id == profile.as_str())
                .filter(|(_, run)| status.is_none_or(|status| run.status == status))
                .collect();
            rows.sort_by(|(_, left), (_, right)| {
                right
                    .created_at
                    .cmp(&left.created_at)
                    .then_with(|| left.sim_id.cmp(&right.sim_id))
            });
            Ok(rows
                .into_iter()
                .take(limit)
                .map(|(key, run)| {
                    let mut summary = run.summary();
                    summary.archived_at = inner.archived.get(key).cloned();
                    summary
                })
                .collect())
        })
    }

    fn get(
        &self,
        profile: ProfileId,
        sim_id: String,
    ) -> BoxFuture<Result<Option<RunRecord>, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            Ok(store
                .lock()
                .runs
                .get(&(profile.as_str().to_owned(), sim_id))
                .cloned())
        })
    }

    fn archive(
        &self,
        profile: ProfileId,
        sim_id: String,
        archived_at: String,
    ) -> BoxFuture<Result<ArchiveOutcome, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock();
            let key = (profile.as_str().to_owned(), sim_id);
            let Some(run) = inner.runs.get(&key).cloned() else {
                return Ok(ArchiveOutcome::NotFound);
            };
            if inner.archived.contains_key(&key) {
                return Ok(ArchiveOutcome::AlreadyArchived);
            }
            inner.archived.insert(key, archived_at.clone());
            let mut summary = run.summary();
            summary.archived_at = Some(archived_at);
            Ok(ArchiveOutcome::Archived(summary))
        })
    }

    fn erase(
        &self,
        profile: ProfileId,
        sim_id: String,
    ) -> BoxFuture<Result<EraseOutcome, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock();
            let key = (profile.as_str().to_owned(), sim_id.clone());
            let Some(run) = inner.runs.get(&key) else {
                return Ok(EraseOutcome::NotFound);
            };
            if !inner.archived.contains_key(&key) {
                return Ok(EraseOutcome::NotArchived);
            }
            if matches!(
                run.status,
                SimulationStatus::Checked | SimulationStatus::Decided
            ) {
                return Ok(EraseOutcome::Protected(run.status));
            }
            inner.runs.remove(&key);
            inner.archived.remove(&key);
            inner
                .marks
                .retain(|(profile_id, sid, _), _| profile_id != &key.0 || sid != &sim_id);
            Ok(EraseOutcome::Erased(EraseReceipt {
                object_keys: quantrule_simulation_service::retention::object_keys(&sim_id),
                sim_id,
                event_id: 0,
            }))
        })
    }

    fn complete_erase_objects(&self, _event_id: i64) -> BoxFuture<Result<(), RepositoryError>> {
        Box::pin(async { Ok(()) })
    }

    fn save_windows(
        &self,
        profile: ProfileId,
        sim_id: String,
        selection: Selection,
    ) -> BoxFuture<Result<RunRecord, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock();
            let key = (profile.as_str().to_owned(), sim_id.clone());
            let Some(run) = inner.runs.get_mut(&key) else {
                return Err(not_found());
            };
            if run.status == SimulationStatus::Decided {
                return Err(RepositoryError::Locked);
            }
            run.selection = Some(selection);
            if run.status == SimulationStatus::Draft {
                run.status = SimulationStatus::Marking;
            }
            Ok(run.clone())
        })
    }

    fn put_mark(
        &self,
        profile: ProfileId,
        sim_id: String,
        mark: MarkRecord,
    ) -> BoxFuture<Result<MarkRecord, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock();
            let key = (profile.as_str().to_owned(), sim_id.clone());
            let Some(existing) = inner.runs.get(&key) else {
                return Err(not_found());
            };
            if existing.status == SimulationStatus::Decided {
                return Err(RepositoryError::Locked);
            }
            let existing = inner
                .marks
                .iter()
                .find(|((profile_id, sid, _), candidate)| {
                    profile_id == profile.as_str()
                        && sid == &sim_id
                        && candidate.origin == mark.origin
                        && candidate.chart == mark.chart
                        && candidate.bar == mark.bar
                        && candidate.action == mark.action
                        && candidate.side == mark.side
                })
                .map(|(_, candidate)| candidate.clone());
            let mut stored = mark.clone();
            if let Some(existing) = existing {
                stored.mark_id = existing.mark_id;
                stored.created_at = existing.created_at;
            }
            inner.marks.retain(|(profile_id, sid, _), candidate| {
                profile_id != profile.as_str()
                    || sid != &sim_id
                    || candidate.origin != stored.origin
                    || candidate.chart != stored.chart
                    || candidate.bar != stored.bar
                    || candidate.action != stored.action
                    || candidate.side != stored.side
            });
            inner.marks.insert(
                (
                    profile.as_str().to_owned(),
                    sim_id.clone(),
                    stored.mark_id.clone(),
                ),
                stored.clone(),
            );
            if let Some(run) = inner.runs.get_mut(&key)
                && run.status == SimulationStatus::Draft
            {
                run.status = SimulationStatus::Marking;
            }
            store.recount(&mut inner, profile.as_str(), &sim_id);
            Ok(stored)
        })
    }

    fn delete_mark(
        &self,
        profile: ProfileId,
        sim_id: String,
        mark_id: String,
    ) -> BoxFuture<Result<bool, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock();
            let key = (profile.as_str().to_owned(), sim_id.clone());
            let Some(existing) = inner.runs.get(&key) else {
                return Err(not_found());
            };
            if existing.status == SimulationStatus::Decided {
                return Err(RepositoryError::Locked);
            }
            let removed = inner
                .marks
                .remove(&(profile.as_str().to_owned(), sim_id.clone(), mark_id))
                .is_some();
            store.recount(&mut inner, profile.as_str(), &sim_id);
            Ok(removed)
        })
    }

    fn list_marks(
        &self,
        profile: ProfileId,
        sim_id: String,
        origin: Option<MarkOrigin>,
    ) -> BoxFuture<Result<Vec<MarkRecord>, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let inner = store.lock();
            if !inner
                .runs
                .contains_key(&(profile.as_str().to_owned(), sim_id.clone()))
            {
                return Err(not_found());
            }
            let mut marks: Vec<MarkRecord> = inner
                .marks
                .iter()
                .filter(|((profile_id, sid, _), mark)| {
                    profile_id == profile.as_str()
                        && sid == &sim_id
                        && origin.is_none_or(|o| mark.origin == o)
                })
                .map(|(_, mark)| mark.clone())
                .collect();
            marks.sort_by(|left, right| {
                (
                    left.chart,
                    left.bar,
                    action_text(left.action),
                    side_text(left.side),
                    origin_text(left.origin),
                )
                    .cmp(&(
                        right.chart,
                        right.bar,
                        action_text(right.action),
                        side_text(right.side),
                        origin_text(right.origin),
                    ))
            });
            Ok(marks)
        })
    }

    fn replace_oracle(
        &self,
        profile: ProfileId,
        sim_id: String,
        marks: Vec<MarkRecord>,
    ) -> BoxFuture<Result<Vec<MarkRecord>, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock();
            let key = (profile.as_str().to_owned(), sim_id.clone());
            let Some(existing) = inner.runs.get(&key) else {
                return Err(not_found());
            };
            if existing.status == SimulationStatus::Decided {
                return Err(RepositoryError::Locked);
            }
            inner.marks.retain(|(profile_id, sid, _), mark| {
                profile_id != profile.as_str()
                    || sid != &sim_id
                    || mark.origin != MarkOrigin::Oracle
            });
            for mark in &marks {
                inner.marks.insert(
                    (
                        profile.as_str().to_owned(),
                        sim_id.clone(),
                        mark.mark_id.clone(),
                    ),
                    mark.clone(),
                );
            }
            if let Some(run) = inner.runs.get_mut(&key)
                && run.status != SimulationStatus::Checked
            {
                run.status = SimulationStatus::Reviewed;
            }
            store.recount(&mut inner, profile.as_str(), &sim_id);
            Ok(marks)
        })
    }

    fn record_check(
        &self,
        profile: ProfileId,
        sim_id: String,
        check: CheckRecord,
    ) -> BoxFuture<Result<(), RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock();
            let key = (profile.as_str().to_owned(), sim_id);
            let Some(run) = inner.runs.get_mut(&key) else {
                return Err(not_found());
            };
            if run.status == SimulationStatus::Decided {
                return Err(RepositoryError::Locked);
            }
            run.check_result = Some(check);
            run.status = SimulationStatus::Checked;
            Ok(())
        })
    }

    fn decide(
        &self,
        profile: ProfileId,
        sim_id: String,
        decision: DecisionRecord,
    ) -> BoxFuture<Result<DecisionRecord, RepositoryError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut inner = store.lock();
            let key = (profile.as_str().to_owned(), sim_id);
            let Some(run) = inner.runs.get_mut(&key) else {
                return Err(not_found());
            };
            if run.decision.is_some() || run.status == SimulationStatus::Decided {
                return Err(RepositoryError::Locked);
            }
            run.decision = Some(decision.clone());
            run.status = SimulationStatus::Decided;
            Ok(decision)
        })
    }
}
