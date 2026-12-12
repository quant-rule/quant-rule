//! The in-memory outbox and reference-release store.
//!
//! These trait implementations read and write `MemoryState` under the same lock
//! as the run store; the parent keeps the state and the lifecycle rules.

use super::*;
use crate::releases::CitationRelease;
impl RunOutbox for MemoryRuns {
    fn wanted_notifications(&self) -> BoxFuture<Result<Vec<RunNotification>, OutboxError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| OutboxError("the run lock is poisoned".to_owned()))?;
            let mut wanted = Vec::new();
            for (run_id, record) in &state.runs {
                let kind = match record.status {
                    RunState::Queued => Some(NotificationKind::Requested),
                    // A running run without a digest may have lost its worker
                    // or its delivery. It is wanted only when the lease is
                    // absent or expired; a live lease must not spin messages.
                    RunState::Running
                        if record.digest.is_none() && state.live_lease(run_id).is_none() =>
                    {
                        Some(NotificationKind::Requested)
                    }
                    RunState::Running if record.digest.is_none() => None,
                    RunState::Running => Some(NotificationKind::Computed),
                    _ => None,
                };
                if let Some(kind) = kind {
                    wanted.push(RunNotification {
                        run_id: RunId(Digest::parse(run_id).map_err(|error| {
                            OutboxError(format!("a stored run id is malformed: {error}"))
                        })?),
                        kind,
                    });
                }
            }
            Ok(wanted)
        })
    }

    fn ensure(
        &self,
        wanted: &[RunNotification],
        mode: ReconcileMode,
    ) -> BoxFuture<Result<EnsureOutcome, OutboxError>> {
        let inner = Arc::clone(&self.inner);
        let lease_ttl = self.lease_ttl;
        let wanted = wanted.to_vec();
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| OutboxError("the run lock is poisoned".to_owned()))?;
            let mut outcome = EnsureOutcome::default();
            for notification in &wanted {
                let run_id = notification.run_id.to_string();
                if state.ensure_notification(&run_id, notification.kind) {
                    outcome.inserted = outcome.inserted.saturating_add(1);
                    continue;
                }
                let rearmed = match mode {
                    ReconcileMode::Startup => state.rearm_notification(&run_id, notification.kind),
                    ReconcileMode::Periodic => {
                        state.periodic_rearm(&run_id, notification.kind, lease_ttl)
                    }
                };
                if rearmed {
                    outcome.rearmed = outcome.rearmed.saturating_add(1);
                }
            }
            Ok(outcome)
        })
    }

    fn pending(&self, limit: usize) -> BoxFuture<Result<Vec<OutboxNotification>, OutboxError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| OutboxError("the run lock is poisoned".to_owned()))?;
            let mut rows: Vec<(&(String, String), &MemoryNotification)> = state
                .notifications
                .iter()
                .filter(|(_, row)| !row.published)
                .collect();
            rows.sort_by_key(|(_, row)| row.event_id);
            rows.into_iter()
                .take(limit)
                .map(|((run_id, _), row)| {
                    Ok(OutboxNotification {
                        event_id: row.event_id,
                        run_id: RunId(Digest::parse(run_id).map_err(|error| {
                            OutboxError(format!("a stored run id is malformed: {error}"))
                        })?),
                        kind: row.kind,
                        attempts: row.attempts,
                    })
                })
                .collect()
        })
    }

    fn published(&self, event_id: i64) -> BoxFuture<Result<(), OutboxError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| OutboxError("the run lock is poisoned".to_owned()))?;
            let Some(row) = state.notification_by_event(event_id) else {
                return Err(OutboxError(format!("outbox event {event_id} is unknown")));
            };
            row.published = true;
            row.published_at = Some(Instant::now());
            row.attempts = row.attempts.saturating_add(1);
            row.last_error = None;
            Ok(())
        })
    }

    fn failed(&self, event_id: i64, error: String) -> BoxFuture<Result<(), OutboxError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| OutboxError("the run lock is poisoned".to_owned()))?;
            let Some(row) = state.notification_by_event(event_id) else {
                return Err(OutboxError(format!("outbox event {event_id} is unknown")));
            };
            row.attempts = row.attempts.saturating_add(1);
            row.last_error = Some(error);
            Ok(())
        })
    }

    fn outstanding(&self) -> BoxFuture<Result<u64, OutboxError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| OutboxError("the run lock is poisoned".to_owned()))?;
            Ok(state
                .notifications
                .values()
                .filter(|row| !row.published)
                .count() as u64)
        })
    }
}

impl ReferenceReleaseLog for MemoryRuns {
    fn record(&self, release: DatasetReferenceRelease) -> BoxFuture<Result<(), ReleaseLogError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| ReleaseLogError("the run lock is poisoned".to_owned()))?;
            state.ensure_release(&release);
            Ok(())
        })
    }

    fn pending_releases(&self) -> BoxFuture<Result<Vec<DatasetReferenceRelease>, ReleaseLogError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| ReleaseLogError("the run lock is poisoned".to_owned()))?;
            let mut rows: Vec<&MemoryRelease> = state
                .releases
                .values()
                .filter(|row| !row.released)
                .collect();
            rows.sort_by(|left, right| {
                left.profile
                    .as_str()
                    .cmp(right.profile.as_str())
                    .then_with(|| left.data_version.cmp(&right.data_version))
                    .then_with(|| left.reference_id.cmp(&right.reference_id))
            });
            Ok(rows
                .into_iter()
                .map(|row| DatasetReferenceRelease {
                    profile: row.profile.clone(),
                    data_version: row.data_version.clone(),
                    reference_id: row.reference_id.clone(),
                    kind: row.kind,
                })
                .collect())
        })
    }

    fn recorded(
        &self,
        release: &DatasetReferenceRelease,
        error: Option<&str>,
    ) -> BoxFuture<Result<(), ReleaseLogError>> {
        let inner = Arc::clone(&self.inner);
        let release = release.clone();
        let error = error.map(str::to_owned);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| ReleaseLogError("the run lock is poisoned".to_owned()))?;
            let key = (
                release.profile.as_str().to_owned(),
                release.data_version.to_string(),
                release.reference_id.clone(),
            );
            let Some(row) = state.releases.get_mut(&key) else {
                return Err(ReleaseLogError(format!(
                    "the release tombstone {} is unknown",
                    release.reference_id
                )));
            };
            row.attempts = row.attempts.saturating_add(1);
            match error {
                Some(message) => row.last_error = Some(message),
                None => {
                    row.released = true;
                    row.last_error = None;
                }
            }
            Ok(())
        })
    }

    fn record_citation(&self, release: CitationRelease) -> BoxFuture<Result<(), ReleaseLogError>> {
        let _ = release;
        Box::pin(async { Ok(()) })
    }

    fn pending_citations(&self) -> BoxFuture<Result<Vec<CitationRelease>, ReleaseLogError>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn recorded_citation(
        &self,
        release: &CitationRelease,
        error: Option<&str>,
    ) -> BoxFuture<Result<(), ReleaseLogError>> {
        let _ = (release, error);
        Box::pin(async { Ok(()) })
    }
}
