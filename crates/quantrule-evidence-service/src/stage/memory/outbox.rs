//! The `StageOutbox` implementation for the in-memory stage store.

use std::sync::Arc;
use std::time::Instant;

use quantrule_api::{Digest, StageRunId, StageState};
use quantrule_runtime::adapters::BoxFuture;

use crate::outbox::{EnsureOutcome, OutboxError, ReconcileMode};
use crate::stage::outbox::{StageOutbox, StageOutboxNotification};

use super::MemoryStages;

impl StageOutbox for MemoryStages {
    fn wanted(&self) -> BoxFuture<Result<Vec<StageRunId>, OutboxError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| OutboxError("the stage lock is poisoned".to_owned()))?;
            let mut wanted = Vec::new();
            for (key, record) in &state.runs {
                let unfinished = match record.state {
                    StageState::Queued => true,
                    StageState::Running => !state.lease_live(key),
                    _ => false,
                };
                if unfinished {
                    wanted.push(record.stage_run_id.clone());
                }
            }
            wanted.sort();
            Ok(wanted)
        })
    }

    fn ensure(
        &self,
        wanted: &[StageRunId],
        mode: ReconcileMode,
    ) -> BoxFuture<Result<EnsureOutcome, OutboxError>> {
        let inner = Arc::clone(&self.inner);
        let lease_ttl = self.lease_ttl;
        let wanted = wanted.to_vec();
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| OutboxError("the stage lock is poisoned".to_owned()))?;
            let mut outcome = EnsureOutcome::default();
            for stage in &wanted {
                let key = stage.to_string();
                if state.ensure_notification(&key) {
                    outcome.inserted = outcome.inserted.saturating_add(1);
                    continue;
                }
                let Some(notification) = state.notifications.get(&key) else {
                    continue;
                };
                if !notification.published {
                    continue;
                }
                let rearm = match mode {
                    ReconcileMode::Startup => true,
                    ReconcileMode::Periodic => {
                        let wanted = state.runs.get(&key).is_some_and(|record| {
                            record.state == StageState::Queued
                                || (record.state == StageState::Running && !state.lease_live(&key))
                        });
                        wanted
                            && notification
                                .published_at
                                .is_some_and(|at| at.elapsed() >= lease_ttl)
                    }
                };
                if rearm && let Some(notification) = state.notifications.get_mut(&key) {
                    notification.published = false;
                    notification.published_at = None;
                    notification.last_error = None;
                    outcome.rearmed = outcome.rearmed.saturating_add(1);
                }
            }
            Ok(outcome)
        })
    }

    fn pending(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<StageOutboxNotification>, OutboxError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| OutboxError("the stage lock is poisoned".to_owned()))?;
            let mut rows: Vec<(String, i64, u32)> = state
                .notifications
                .iter()
                .filter(|(_, notification)| !notification.published)
                .map(|(key, notification)| {
                    (key.clone(), notification.event_id, notification.attempts)
                })
                .collect();
            rows.sort_by_key(|(_, event_id, _)| *event_id);
            rows.into_iter()
                .take(limit)
                .map(|(key, event_id, attempts)| {
                    Ok(StageOutboxNotification {
                        event_id,
                        stage_run_id: StageRunId(Digest::parse(&key).map_err(|error| {
                            OutboxError(format!("a stored stage run id is malformed: {error}"))
                        })?),
                        attempts,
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
                .map_err(|_| OutboxError("the stage lock is poisoned".to_owned()))?;
            let Some(notification) = state
                .notifications
                .values_mut()
                .find(|notification| notification.event_id == event_id)
            else {
                return Err(OutboxError(format!(
                    "stage outbox event {event_id} is unknown"
                )));
            };
            notification.published = true;
            notification.published_at = Some(Instant::now());
            notification.attempts = notification.attempts.saturating_add(1);
            notification.last_error = None;
            Ok(())
        })
    }

    fn failed(&self, event_id: i64, error: String) -> BoxFuture<Result<(), OutboxError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let mut state = inner
                .lock()
                .map_err(|_| OutboxError("the stage lock is poisoned".to_owned()))?;
            let Some(notification) = state
                .notifications
                .values_mut()
                .find(|notification| notification.event_id == event_id)
            else {
                return Err(OutboxError(format!(
                    "stage outbox event {event_id} is unknown"
                )));
            };
            notification.attempts = notification.attempts.saturating_add(1);
            notification.last_error = Some(error);
            Ok(())
        })
    }

    fn outstanding(&self) -> BoxFuture<Result<u64, OutboxError>> {
        let inner = Arc::clone(&self.inner);
        Box::pin(async move {
            let state = inner
                .lock()
                .map_err(|_| OutboxError("the stage lock is poisoned".to_owned()))?;
            Ok(u64::try_from(
                state
                    .notifications
                    .values()
                    .filter(|notification| !notification.published)
                    .count(),
            )
            .unwrap_or(u64::MAX))
        })
    }
}
