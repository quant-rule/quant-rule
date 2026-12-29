//! Lease, release, and shared-state helpers for the in-memory stage store.
//!
//! The store implementation and outbox call these helpers so the state
//! transition and dataset-release rules stay in one module.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use quantrule_api::{DatasetReferenceKind, ProfileId};
use quantrule_service_api::STAGE_LEASE_TTL_SECONDS;

use crate::runs::DatasetReferenceRelease;
use crate::stage::store::{StageRecord, StageStoreError};

use super::{MemoryLease, MemoryNotification, MemoryStages, MemoryState};

impl Default for MemoryStages {
    fn default() -> Self {
        Self::with_lease_seconds(STAGE_LEASE_TTL_SECONDS)
    }
}

impl MemoryStages {
    /// Build a store with an explicit lease TTL.
    ///
    /// A test that must observe an expired lease passes zero instead of
    /// sleeping for the production window.
    #[must_use]
    pub fn with_lease_seconds(seconds: u64) -> Self {
        Self {
            inner: Arc::new(Mutex::new(MemoryState::default())),
            lease_ttl: Duration::from_secs(seconds),
        }
    }

    /// Expire a stage's lease without waiting for its window.
    ///
    /// This is the fast fake's equivalent of a worker dying: the term stays on
    /// the record, and the next claim records a new one.
    pub fn expire_lease(&self, stage_run_id: &str) {
        let mut state = self
            .inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        state.leases.remove(stage_run_id);
    }
}

impl MemoryState {
    pub(super) fn lease_live(&self, stage_run_id: &str) -> bool {
        self.leases
            .get(stage_run_id)
            .is_some_and(|lease| lease.expires_at > SystemTime::now())
    }

    pub(super) fn take_lease(&mut self, stage_run_id: &str, holder: &str, ttl: Duration) {
        let Some(record) = self.runs.get(stage_run_id) else {
            return;
        };
        let current = record.lease_term;
        let epoch = self.lease_epochs.get(stage_run_id).copied().unwrap_or(0);
        let term = current.max(epoch).saturating_add(1);
        if let Some(record) = self.runs.get_mut(stage_run_id) {
            record.lease_term = term;
        }
        self.lease_epochs.insert(stage_run_id.to_owned(), term);
        self.leases.insert(
            stage_run_id.to_owned(),
            MemoryLease {
                holder: holder.to_owned(),
                term,
                expires_at: SystemTime::now() + ttl,
            },
        );
    }

    pub(super) fn clear_lease(&mut self, stage_run_id: &str) {
        self.leases.remove(stage_run_id);
    }

    pub(super) fn ensure_notification(&mut self, stage_run_id: &str) -> bool {
        if self.notifications.contains_key(stage_run_id) {
            return false;
        }
        let event_id = self.next_event_id;
        self.next_event_id = self.next_event_id.saturating_add(1);
        self.notifications.insert(
            stage_run_id.to_owned(),
            MemoryNotification {
                event_id,
                attempts: 0,
                last_error: None,
                published: false,
                published_at: None,
            },
        );
        true
    }
}

pub(super) fn lock(
    inner: &Arc<Mutex<MemoryState>>,
) -> Result<std::sync::MutexGuard<'_, MemoryState>, StageStoreError> {
    inner
        .lock()
        .map_err(|_| StageStoreError("the stage lock is poisoned".to_owned()))
}

pub(super) fn mark_reconciled(
    state: &mut MemoryState,
    profile: &ProfileId,
    kind: String,
    record_key: String,
) {
    state
        .reconcile_marks
        .insert((profile.as_str().to_owned(), kind, record_key));
}

fn stage_release(
    profile: &str,
    record: &StageRecord,
) -> Result<DatasetReferenceRelease, StageStoreError> {
    let stage_run_id = record.stage_run_id.to_string();
    Ok(DatasetReferenceRelease {
        profile: ProfileId::parse(profile).map_err(|error| {
            StageStoreError(format!("a stored stage profile is malformed: {error}"))
        })?,
        data_version: record.provenance.data_version.clone(),
        reference_id: format!("stage:{stage_run_id}"),
        kind: DatasetReferenceKind::Stage,
    })
}

pub(super) fn stage_releases_for(
    state: &MemoryState,
    record: &StageRecord,
    profiles: &BTreeSet<String>,
) -> Result<Vec<DatasetReferenceRelease>, StageStoreError> {
    let stage_run_id = record.stage_run_id.to_string();
    let mut releases = Vec::new();
    for (profile, submitted) in state.submissions.keys() {
        if submitted != &stage_run_id || !profiles.contains(profile) {
            continue;
        }
        releases.push(stage_release(profile, record)?);
    }
    releases.sort_by(|left, right| left.profile.as_str().cmp(right.profile.as_str()));
    Ok(releases)
}
