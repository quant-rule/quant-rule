//! The in-memory run store.
//!
//! It carries the same rules as the Postgres store: one content-addressed run
//! row per identity, one submission row per profile, the terminal-state
//! predicate, and the outbox and release records that make a retry safe. It is
//! the fake the fast gate uses, so every rule a production test relies on must
//! hold here too.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use quantrule_api::{
    ArtifactRef, DatasetReferenceKind, Digest, ProfileId, RunId, RunState, RunSummary,
    StageProgress,
};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_service_api::RUN_LEASE_TTL_SECONDS;

use crate::leader::MemoryLeaderLease;
use crate::lineage::MemoryLineage;
use crate::outbox::{EnsureOutcome, OutboxError, OutboxNotification, ReconcileMode, RunOutbox};
use crate::releases::{ReferenceReleaseLog, ReleaseLogError};

mod finalize;
mod outbox;

use super::store::{
    CancelOutcome, ClaimOutcome, DatasetReferenceRelease, HeartbeatOutcome, NewRun,
    NotificationKind, RunArchiveOutcome, RunDatasetReference, RunEraseOutcome, RunEraseReceipt,
    RunNotification, RunRecord, RunStageCitation, RunStore, RunStoreError, SubmitOutcome,
};

#[derive(Debug, Default)]
pub(crate) struct MemoryState {
    runs: BTreeMap<String, RunRecord>,
    submissions: BTreeMap<(String, String), Option<String>>,
    notifications: BTreeMap<(String, String), MemoryNotification>,
    next_event_id: i64,
    releases: BTreeMap<(String, String, String), MemoryRelease>,
    leases: BTreeMap<String, MemoryLease>,
    lease_epochs: BTreeMap<String, u64>,
    reconcile_marks: BTreeSet<(String, String, String)>,
}

#[derive(Debug, Clone)]
struct MemoryLease {
    holder: String,
    term: u64,
    expires_at: SystemTime,
}

#[derive(Debug, Clone)]
struct MemoryNotification {
    event_id: i64,
    kind: NotificationKind,
    attempts: u32,
    last_error: Option<String>,
    published: bool,
    published_at: Option<Instant>,
}

#[derive(Debug, Clone)]
struct MemoryRelease {
    profile: ProfileId,
    data_version: Digest,
    reference_id: String,
    kind: DatasetReferenceKind,
    released: bool,
    attempts: u32,
    last_error: Option<String>,
}

impl MemoryState {
    fn ensure_notification(&mut self, run_id: &str, kind: NotificationKind) -> bool {
        let key = (run_id.to_owned(), kind.routing_key().to_owned());
        if self.notifications.contains_key(&key) {
            return false;
        }
        let event_id = self.next_event_id;
        self.next_event_id = self.next_event_id.saturating_add(1);
        self.notifications.insert(
            key,
            MemoryNotification {
                event_id,
                kind,
                attempts: 0,
                last_error: None,
                published: false,
                published_at: None,
            },
        );
        true
    }

    fn rearm_notification(&mut self, run_id: &str, kind: NotificationKind) -> bool {
        let key = (run_id.to_owned(), kind.routing_key().to_owned());
        let Some(row) = self.notifications.get_mut(&key) else {
            return false;
        };
        if !row.published {
            return false;
        }
        row.published = false;
        row.last_error = None;
        true
    }

    /// Re-arm an expired-lease request at most once per lease window.
    ///
    /// A periodic pass must not publish the same request every tick; the row's
    /// last confirmed publish is the throttle. A live lease never matches.
    fn periodic_rearm(&mut self, run_id: &str, kind: NotificationKind, ttl: Duration) -> bool {
        let Some(record) = self.runs.get(run_id) else {
            return false;
        };
        let wanted = match kind {
            NotificationKind::Requested => {
                record.status == RunState::Queued
                    || (record.status == RunState::Running
                        && record.digest.is_none()
                        && self.live_lease(run_id).is_none())
            }
            NotificationKind::Computed => {
                record.status == RunState::Running && record.digest.is_some()
            }
            NotificationKind::Finalized => false,
        };
        if !wanted {
            return false;
        }
        let key = (run_id.to_owned(), kind.routing_key().to_owned());
        let Some(row) = self.notifications.get_mut(&key) else {
            return false;
        };
        if !row.published || !row.published_at.is_some_and(|at| at.elapsed() >= ttl) {
            return false;
        }
        row.published = false;
        row.published_at = None;
        row.last_error = None;
        true
    }

    /// Drop the worker intents of a terminal run but keep its email intent.
    /// The terminal write re-inserts the email intent, and a startup reconcile
    /// must not repeat an already confirmed one.
    fn clear_notifications(&mut self, run_id: &str) {
        self.notifications.retain(|(candidate, routing_key), _| {
            candidate != run_id || routing_key == NotificationKind::Finalized.routing_key()
        });
    }

    /// Remove every notification, including the email intent. Erasure is the
    /// only caller: the run row and its outbox rows disappear together.
    fn erase_notifications(&mut self, run_id: &str) {
        self.notifications
            .retain(|(candidate, _), _| candidate != run_id);
    }

    fn live_lease(&self, run_id: &str) -> Option<&MemoryLease> {
        self.leases
            .get(run_id)
            .filter(|lease| lease.expires_at > SystemTime::now())
    }

    fn start_lease(&mut self, run_id: &str, holder: &str, ttl: Duration) -> bool {
        let epoch = self.lease_epochs.get(run_id).copied().unwrap_or(0);
        let Some(record) = self.runs.get_mut(run_id) else {
            return false;
        };
        if record.attempts >= super::store::MAX_ATTEMPTS {
            return false;
        }
        record.status = RunState::Running;
        record.attempts = record.attempts.saturating_add(1);
        record.lease_term = record.lease_term.max(epoch).saturating_add(1);
        self.lease_epochs
            .insert(run_id.to_owned(), record.lease_term);
        record.lease_holder = Some(holder.to_owned());
        let expires_at = SystemTime::now() + ttl;
        record.lease_expires_at = quantrule_runtime::clock::rfc3339_at(expires_at).ok();
        self.leases.insert(
            run_id.to_owned(),
            MemoryLease {
                holder: holder.to_owned(),
                term: record.lease_term,
                expires_at,
            },
        );
        true
    }

    fn clear_lease(&mut self, run_id: &str) {
        self.leases.remove(run_id);
        if let Some(record) = self.runs.get_mut(run_id) {
            record.lease_holder = None;
            record.lease_expires_at = None;
        }
    }

    fn ensure_release(&mut self, release: &DatasetReferenceRelease) -> bool {
        let key = (
            release.profile.as_str().to_owned(),
            release.data_version.to_string(),
            release.reference_id.clone(),
        );
        if let Some(row) = self.releases.get_mut(&key) {
            // A content-addressed reference can be erased, released, and then
            // created again. Re-recording its release must re-arm the tombstone
            // so the second erase is not suppressed by the confirmed earlier one.
            row.released = false;
            row.attempts = 0;
            row.last_error = None;
            return false;
        }
        self.releases.insert(
            key,
            MemoryRelease {
                profile: release.profile.clone(),
                data_version: release.data_version.clone(),
                reference_id: release.reference_id.clone(),
                kind: release.kind,
                released: false,
                attempts: 0,
                last_error: None,
            },
        );
        true
    }

    fn notification_by_event(&mut self, event_id: i64) -> Option<&mut MemoryNotification> {
        self.notifications
            .values_mut()
            .find(|row| row.event_id == event_id)
    }
}

/// An in-memory store, for tests and for a local instance.
#[derive(Debug, Clone)]
pub struct MemoryRuns {
    inner: Arc<Mutex<MemoryState>>,
    lease_ttl: Duration,
    leader: MemoryLeaderLease,
    lineage: MemoryLineage,
}

impl Default for MemoryRuns {
    fn default() -> Self {
        Self::with_lease_seconds(RUN_LEASE_TTL_SECONDS)
    }
}

impl MemoryRuns {
    /// Build a store with an explicit lease TTL.
    ///
    /// A test that must observe an expired lease passes zero instead of
    /// sleeping for the production window.
    #[must_use]
    pub fn with_lease_seconds(seconds: u64) -> Self {
        Self {
            inner: Arc::new(Mutex::new(MemoryState::default())),
            lease_ttl: Duration::from_secs(seconds),
            leader: MemoryLeaderLease::default(),
            lineage: MemoryLineage::default(),
        }
    }

    /// The lineage store that shares this run store's submission.
    ///
    /// A route or test holds this handle so `run lineage` reads the set that
    /// was written with the run row.
    #[must_use]
    pub fn lineage(&self) -> MemoryLineage {
        self.lineage.clone()
    }

    /// The leader lease that fences this store's finalisation.
    ///
    /// The handle shares the row with the store, so a test can acquire a term
    /// and then complete a run under it.
    #[must_use]
    pub fn leader_lease(&self) -> MemoryLeaderLease {
        self.leader.clone()
    }

    /// Expire a run's lease without waiting for its window.
    ///
    /// This is the fast fake's equivalent of a worker dying: the term stays on
    /// the record, and the next claim records a new one.
    pub fn expire_lease(&self, run_id: &str) {
        let mut state = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.leases.remove(run_id);
        if let Some(record) = state.runs.get_mut(run_id) {
            record.lease_expires_at = None;
        }
    }
}

impl RunStore for MemoryRuns {
    fn submit(
        &self,
        profile: ProfileId,
        run: NewRun,
    ) -> BoxFuture<Result<SubmitOutcome, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        let lineage_store = self.lineage.clone();
        Box::pin(async move {
            let profile_id = profile.clone();
            let run_id = run.run_id.clone();
            let submitted_at = run.submitted_at.clone();
            let lineage = run.lineage.clone();
            let mut state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let outcome = lineage_store
                .validate_and_apply(profile_id, run_id, lineage, submitted_at, || {
                    let key = run.run_id.to_string();
                    let profile_key = profile.as_str().to_owned();
                    let existing = state.runs.get(&key).cloned();
                    state
                        .submissions
                        .entry((profile_key, key.clone()))
                        .or_insert(None);
                    let (record, created) = match existing {
                        Some(record) => (record, false),
                        None => {
                            let record = RunRecord::queued(&run);
                            state.runs.insert(key.clone(), record.clone());
                            (record, true)
                        }
                    };
                    if record.status == RunState::Queued {
                        state.ensure_notification(&key, NotificationKind::Requested);
                        // A repeat submission is the client's recovery signal: a queued
                        // run whose publish was lost is republished. The worker treats
                        // the repeat as a lookup, so the run still executes once.
                        state.rearm_notification(&key, NotificationKind::Requested);
                    }
                    if created {
                        SubmitOutcome::Created(record)
                    } else {
                        SubmitOutcome::Existing(record)
                    }
                })
                .map_err(|error| RunStoreError(error.to_string()))?;
            Ok(outcome)
        })
    }

    fn list(
        &self,
        profile: ProfileId,
        status: Option<RunState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunSummary>, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let profile = profile.as_str();
            let mut runs: Vec<&RunRecord> = state
                .runs
                .iter()
                .filter(|(key, record)| {
                    state
                        .submissions
                        .get(&(profile.to_owned(), (*key).clone()))
                        .is_some_and(Option::is_none)
                        && status.is_none_or(|wanted| wanted == record.status)
                })
                .map(|(_, record)| record)
                .collect();
            runs.sort_by(|left, right| {
                right
                    .submitted_at
                    .cmp(&left.submitted_at)
                    .then_with(|| left.run_id.cmp(&right.run_id))
            });
            Ok(runs
                .into_iter()
                .take(limit)
                .map(RunRecord::summary)
                .collect())
        })
    }

    fn list_including_archived(
        &self,
        profile: ProfileId,
        status: Option<RunState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunSummary>, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let profile = profile.as_str();
            let mut runs: Vec<((String, String), &RunRecord)> = state
                .runs
                .iter()
                .filter(|(key, record)| {
                    state
                        .submissions
                        .contains_key(&(profile.to_owned(), (*key).clone()))
                        && status.is_none_or(|wanted| wanted == record.status)
                })
                .map(|(key, record)| ((profile.to_owned(), key.clone()), record))
                .collect();
            runs.sort_by(|(_, left), (_, right)| {
                right
                    .submitted_at
                    .cmp(&left.submitted_at)
                    .then_with(|| left.run_id.cmp(&right.run_id))
            });
            Ok(runs
                .into_iter()
                .take(limit)
                .map(|(key, record)| {
                    let mut summary = record.summary();
                    summary.archived_at = state.submissions.get(&key).cloned().flatten();
                    summary
                })
                .collect())
        })
    }

    fn get(
        &self,
        profile: ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<Option<RunRecord>, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            if !state
                .submissions
                .contains_key(&(profile.as_str().to_owned(), run_id.clone()))
            {
                return Ok(None);
            }
            Ok(state.runs.get(&run_id).cloned())
        })
    }

    fn archive(
        &self,
        profile: ProfileId,
        run_id: String,
        archived_at: String,
    ) -> BoxFuture<Result<RunArchiveOutcome, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let key = (profile.as_str().to_owned(), run_id.clone());
            let Some(entry) = state.submissions.get_mut(&key) else {
                return Ok(RunArchiveOutcome::Missing);
            };
            if entry.is_some() {
                return Ok(RunArchiveOutcome::AlreadyArchived);
            }
            *entry = Some(archived_at.clone());
            let Some(record) = state.runs.get(&run_id) else {
                return Ok(RunArchiveOutcome::Missing);
            };
            let mut summary = record.summary();
            summary.archived_at = Some(archived_at);
            Ok(RunArchiveOutcome::Archived(summary))
        })
    }

    fn erase(
        &self,
        profile: ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<RunEraseOutcome, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let key = (profile.as_str().to_owned(), run_id.clone());
            let Some(archived_at) = state.submissions.get(&key) else {
                return Ok(RunEraseOutcome::Missing);
            };
            if archived_at.is_none() {
                return Ok(RunEraseOutcome::NotArchived);
            }
            let Some(record) = state.runs.get(&run_id).cloned() else {
                return Ok(RunEraseOutcome::Missing);
            };
            if !matches!(record.status, RunState::Failed | RunState::Cancelled) {
                return Ok(RunEraseOutcome::Protected(record.status));
            }
            // The release is recorded before the submission is removed and
            // survives it, so a failed data-service call is retried instead of
            // leaving an orphan reference that blocks the dataset forever.
            state.ensure_release(&DatasetReferenceRelease {
                profile: profile.clone(),
                data_version: record.data_version.clone(),
                reference_id: format!("run:{}", record.run_id),
                kind: DatasetReferenceKind::Run,
            });
            state.submissions.remove(&key);
            let remaining = state.submissions.keys().any(|(_, id)| id == &run_id);
            if remaining {
                return Ok(RunEraseOutcome::Erased(RunEraseReceipt {
                    run_id: record.run_id,
                    data_version: record.data_version,
                    bytes: 0,
                    blobs: Vec::new(),
                    removed_run: false,
                    deferred_objects: false,
                }));
            }
            state.clear_lease(&run_id);
            state.runs.remove(&run_id);
            state.erase_notifications(&run_id);
            let mut blobs = Vec::new();
            let mut bytes = 0u64;
            let mut seen = std::collections::BTreeSet::new();
            for artifact in &record.artifacts {
                if !seen.insert(artifact.sha256.clone()) {
                    continue;
                }
                let shared = state.runs.values().any(|other| {
                    other
                        .artifacts
                        .iter()
                        .any(|candidate| candidate.sha256 == artifact.sha256)
                });
                if !shared {
                    bytes = bytes.saturating_add(artifact.bytes);
                    blobs.push(artifact.sha256.clone());
                }
            }
            Ok(RunEraseOutcome::Erased(RunEraseReceipt {
                run_id: record.run_id,
                data_version: record.data_version,
                bytes,
                blobs,
                removed_run: true,
                deferred_objects: false,
            }))
        })
    }

    fn submitted_datasets(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunDatasetReference>, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let mut rows = Vec::new();
            for (profile, run_id) in state.submissions.keys() {
                if rows.len() >= limit {
                    break;
                }
                if state.reconcile_marks.contains(&(
                    profile.clone(),
                    crate::reconcile::RUN_MARK.to_owned(),
                    run_id.clone(),
                )) {
                    continue;
                }
                let Some(record) = state.runs.get(run_id) else {
                    continue;
                };
                rows.push(RunDatasetReference {
                    profile: ProfileId::parse(profile).map_err(|error| {
                        RunStoreError(format!("a stored profile is malformed: {error}"))
                    })?,
                    run_id: record.run_id.clone(),
                    data_version: record.data_version.clone(),
                });
            }
            Ok(rows)
        })
    }

    fn stage_citations(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunStageCitation>, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let mut rows = Vec::new();
            for key in state.submissions.keys() {
                if rows.len() >= limit {
                    break;
                }
                let (profile, run_id) = key;
                if state.reconcile_marks.contains(&(
                    profile.clone(),
                    crate::reconcile::RUN_CITATION_MARK.to_owned(),
                    run_id.clone(),
                )) || state.reconcile_marks.contains(&(
                    profile.clone(),
                    crate::reconcile::RUN_CITATION_SKIPPED_MARK.to_owned(),
                    run_id.clone(),
                )) {
                    continue;
                }
                let Some(record) = state.runs.get(run_id) else {
                    continue;
                };
                let Some(artifact_id) = record.model_artifact_id.clone() else {
                    continue;
                };
                rows.push(RunStageCitation {
                    profile: ProfileId::parse(profile).map_err(|error| {
                        RunStoreError(format!("a stored profile is malformed: {error}"))
                    })?,
                    run_id: record.run_id.clone(),
                    artifact_id,
                });
            }
            rows.sort_by(|left, right| {
                left.profile
                    .as_str()
                    .cmp(right.profile.as_str())
                    .then_with(|| left.run_id.to_string().cmp(&right.run_id.to_string()))
                    .then_with(|| {
                        left.artifact_id
                            .to_string()
                            .cmp(&right.artifact_id.to_string())
                    })
            });
            rows.truncate(limit);
            Ok(rows)
        })
    }

    fn mark_reconciled(
        &self,
        profile: ProfileId,
        kind: &str,
        record_key: String,
    ) -> BoxFuture<Result<(), RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        let kind = kind.to_owned();
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            state
                .reconcile_marks
                .insert((profile.as_str().to_owned(), kind, record_key));
            Ok(())
        })
    }

    fn cancel(
        &self,
        profile: ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<CancelOutcome, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            if !state
                .submissions
                .contains_key(&(profile.as_str().to_owned(), run_id.clone()))
            {
                return Ok(CancelOutcome::Missing);
            }
            let Some(record) = state.runs.get_mut(&run_id) else {
                return Ok(CancelOutcome::Missing);
            };
            if record.owner != profile.as_str() {
                return Ok(CancelOutcome::Conflict(record.clone()));
            }
            if !record.status.is_cancellable() {
                return Ok(CancelOutcome::Conflict(record.clone()));
            }
            record.status = RunState::Cancelled;
            record.digest = None;
            // The cancellation is the fence: a worker holding the old term can
            // no longer complete or fail the run.
            record.lease_term = record.lease_term.saturating_add(1);
            record.lease_holder = None;
            record.lease_expires_at = None;
            let record = record.clone();
            state.lease_epochs.insert(run_id.clone(), record.lease_term);
            state.leases.remove(&run_id);
            state.clear_notifications(&run_id);
            Ok(CancelOutcome::Cancelled(record))
        })
    }

    fn get_any(&self, run_id: String) -> BoxFuture<Result<Option<RunRecord>, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            Ok(state.runs.get(&run_id).cloned())
        })
    }

    fn submitters(&self, run_id: String) -> BoxFuture<Result<Vec<ProfileId>, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let mut profiles: Vec<ProfileId> = state
                .submissions
                .keys()
                .filter(|(_, id)| id == &run_id)
                .filter_map(|(profile, _)| ProfileId::parse(profile).ok())
                .collect();
            profiles.sort_by(|left, right| left.as_str().cmp(right.as_str()));
            profiles.dedup();
            Ok(profiles)
        })
    }

    fn claim(
        &self,
        run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<ClaimOutcome, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        let lease_ttl = self.lease_ttl;
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let Some(record) = state.runs.get(&run_id).cloned() else {
                return Ok(ClaimOutcome::Missing);
            };
            match record.status {
                RunState::Queued => {}
                RunState::Running => {
                    // A computed run waits for evidence; no worker may claim it.
                    if record.digest.is_some() {
                        return Ok(ClaimOutcome::Running(record));
                    }
                    let live = state.live_lease(&run_id).cloned();
                    let same_attempt = live.as_ref().is_some_and(|lease| {
                        continuation == Some(lease.term) && lease.holder == holder
                    });
                    if live.is_some() && !same_attempt {
                        return Ok(ClaimOutcome::Running(record));
                    }
                    if record.attempts >= super::store::MAX_ATTEMPTS {
                        return Ok(ClaimOutcome::Exhausted(record));
                    }
                }
                _ => return Ok(ClaimOutcome::Terminal(record)),
            }
            if !state.start_lease(&run_id, &holder, lease_ttl) {
                return Ok(ClaimOutcome::Exhausted(record));
            }
            let Some(claimed) = state.runs.get(&run_id).cloned() else {
                return Ok(ClaimOutcome::Missing);
            };
            Ok(ClaimOutcome::Claimed(claimed))
        })
    }

    fn heartbeat(
        &self,
        run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<HeartbeatOutcome, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        let ttl = self.lease_ttl;
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let Some(record) = state.runs.get(&run_id).cloned() else {
                return Ok(HeartbeatOutcome::Missing);
            };
            if record.status != RunState::Running {
                return Ok(HeartbeatOutcome::Stale);
            }
            let Some(lease) = state.live_lease(&run_id).cloned() else {
                return Ok(HeartbeatOutcome::Stale);
            };
            if lease.holder != holder || lease.term != term {
                return Ok(HeartbeatOutcome::Stale);
            }
            let expires_at = SystemTime::now() + ttl;
            if let Some(lease) = state.leases.get_mut(&run_id) {
                lease.expires_at = expires_at;
            }
            let Some(record) = state.runs.get_mut(&run_id) else {
                return Ok(HeartbeatOutcome::Missing);
            };
            record.lease_expires_at = quantrule_runtime::clock::rfc3339_at(expires_at).ok();
            Ok(HeartbeatOutcome::Renewed(Box::new(record.clone())))
        })
    }

    fn computed(
        &self,
        run_id: String,
        term: u64,
        digest: Digest,
        artifacts: Vec<ArtifactRef>,
        stages: Vec<StageProgress>,
    ) -> BoxFuture<Result<RunRecord, RunStoreError>> {
        self.computed_with_selection(run_id, term, digest, artifacts, stages, None)
    }

    fn computed_with_selection(
        &self,
        run_id: String,
        term: u64,
        digest: Digest,
        artifacts: Vec<ArtifactRef>,
        stages: Vec<StageProgress>,
        model_selection: Option<quantrule_api::ModelSelectionManifest>,
    ) -> BoxFuture<Result<RunRecord, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let Some(record) = state.runs.get_mut(&run_id) else {
                return Err(RunStoreError(format!("run {run_id} is unknown")));
            };
            if record.status == RunState::Running && record.lease_term == term {
                record.digest = Some(digest);
                record.stages = stages;
                record.artifacts = artifacts;
                if model_selection.is_some() {
                    record.model_selection = model_selection;
                }
                let record = record.clone();
                state.ensure_notification(&run_id, NotificationKind::Computed);
                return Ok(record);
            }
            Ok(record.clone())
        })
    }

    fn complete(
        &self,
        run_id: String,
        term: u64,
        leader_term: u64,
        digest: Digest,
        artifacts: Vec<ArtifactRef>,
        stages: Vec<StageProgress>,
    ) -> BoxFuture<Result<RunRecord, RunStoreError>> {
        let result = self.finalize_succeeded(run_id, term, leader_term, digest, artifacts, stages);
        Box::pin(async move { result })
    }

    fn fail_finalization(
        &self,
        run_id: String,
        term: u64,
        leader_term: u64,
        error: String,
        stages: Vec<StageProgress>,
    ) -> BoxFuture<Result<RunRecord, RunStoreError>> {
        let result = self.finalize_failed(run_id, term, leader_term, error, stages);
        Box::pin(async move { result })
    }

    fn fail(
        &self,
        run_id: String,
        term: u64,
        error: String,
        stages: Vec<StageProgress>,
    ) -> BoxFuture<Result<RunRecord, RunStoreError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| RunStoreError("the run lock is poisoned".to_owned()))?;
            let Some(record) = state.runs.get_mut(&run_id) else {
                return Err(RunStoreError(format!("run {run_id} is unknown")));
            };
            if record.status != RunState::Running || record.lease_term != term {
                return Ok(record.clone());
            }
            record.status = RunState::Failed;
            record.digest = None;
            record.error = Some(error);
            record.stages = stages;
            record.lease_holder = None;
            record.lease_expires_at = None;
            let record = record.clone();
            state.leases.remove(&run_id);
            state.clear_notifications(&run_id);
            state.ensure_notification(&run_id, NotificationKind::Finalized);
            Ok(record)
        })
    }
}

#[cfg(test)]
mod recreate_tests;
#[cfg(test)]
mod shared_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod poison_tests {
    use super::*;

    #[test]
    fn a_poisoned_run_store_lock_recovers_for_expire_lease() {
        let runs = MemoryRuns::default();
        let inner = std::sync::Arc::clone(&runs.inner);
        let poisoned = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            let _guard = inner.lock().expect("lock for poison");
            panic!("poison the run store lock");
        }));
        assert!(poisoned.is_err());
        runs.expire_lease("missing");
    }
}
