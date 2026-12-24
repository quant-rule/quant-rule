//! The durable research-decision email outbox.
//!
//! A decision and its notification commit in one transaction. The publisher
//! drains the pending rows; the gateway dedupes with its email log, so a
//! repeated delivery cannot send a second message.

use std::sync::Arc;
use std::time::Duration;

use quantrule_runtime::adapters::Queue;
use quantrule_runtime::queue::{self, ROUTING_RESEARCH_DECIDED};

use super::ledger::store::{ImprovementStore, ImprovementStoreError, ResearchNotification};

/// How many notifications one drain pass publishes.
pub const DRAIN_LIMIT: usize = 100;
/// How often the publisher drains while the service runs.
pub const PUBLISH_INTERVAL: Duration = Duration::from_secs(5);

/// What one drain pass did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DrainReport {
    /// Published notifications.
    pub published: u32,
    /// The first publish failure, when any.
    pub error: Option<String>,
}

/// Publish every pending research notification up to `limit`.
///
/// A failed publish stops the pass and leaves the row pending for the next
/// tick. The decision row is untouched.
///
/// # Errors
///
/// Returns [`ImprovementStoreError`] when the outbox cannot be read or updated.
pub async fn drain(
    store: &dyn ImprovementStore,
    queue: &dyn Queue,
    limit: usize,
) -> Result<DrainReport, ImprovementStoreError> {
    let pending = store.pending_research_notifications(limit).await?;
    let mut report = DrainReport::default();
    for notification in pending {
        match queue
            .publish(ROUTING_RESEARCH_DECIDED, payload(&notification))
            .await
        {
            Ok(()) => {
                store
                    .research_notification_published(notification.event_id)
                    .await?;
                report.published = report.published.saturating_add(1);
            }
            Err(error) => {
                let message = error.to_string();
                store
                    .research_notification_failed(notification.event_id, message.clone())
                    .await?;
                report.error = Some(message);
                break;
            }
        }
    }
    Ok(report)
}

fn payload(notification: &ResearchNotification) -> Vec<u8> {
    queue::encode(
        ROUTING_RESEARCH_DECIDED,
        serde_json::json!({
            "improvement_id": notification.improvement_id,
            "profile_id": notification.profile.as_str(),
            "decision": notification.decision,
        }),
    )
}

/// Drain now and repeat on the interval until shutdown.
pub fn spawn_publisher(
    store: Arc<dyn ImprovementStore>,
    queue: Arc<dyn Queue>,
    interval: Duration,
    mut shutdown: quantrule_runtime::shutdown::Shutdown,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            if shutdown.is_requested() {
                return;
            }
            match drain(store.as_ref(), queue.as_ref(), DRAIN_LIMIT).await {
                Ok(report) if report.published > 0 => {
                    tracing::info!(published = report.published, "research emails published");
                }
                Ok(report) => {
                    if let Some(error) = report.error {
                        tracing::warn!(%error, "the research email will retry");
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "the research email outbox will retry");
                }
            }
            tokio::select! {
                biased;
                () = shutdown.wait() => return,
                () = tokio::time::sleep(interval) => {}
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::ledger::memory::MemoryImprovementStore;
    use crate::research::ledger::store::DecisionWrite;
    use quantrule_api::{Digest, ImprovementDecision, ImprovementManifest, ProfileId, RunId};
    use quantrule_runtime::adapters::{Backend, BoxFuture, QueueError};

    type Published = Arc<std::sync::Mutex<Vec<(String, Vec<u8>)>>>;

    #[derive(Clone, Default)]
    struct RecordingQueue {
        published: Published,
    }

    impl Queue for RecordingQueue {
        fn backend(&self) -> Backend {
            Backend::InProcess
        }

        fn publish(
            &self,
            routing_key: &str,
            payload: Vec<u8>,
        ) -> BoxFuture<Result<(), QueueError>> {
            let published = Arc::clone(&self.published);
            let routing_key = routing_key.to_owned();
            Box::pin(async move {
                published
                    .lock()
                    .map_err(|_| QueueError("the queue lock is poisoned".to_owned()))?
                    .push((routing_key, payload));
                Ok(())
            })
        }
    }

    #[tokio::test]
    async fn a_decision_is_published_once() {
        let store = MemoryImprovementStore::default();
        let profile = ProfileId::parse("default").expect("profile");
        let manifest = ImprovementManifest::parse(&serde_json::json!({
            "schema": "quantrule.improvement-run/v3",
            "improvement_id": "MODEL-2026-12-04-01",
            "tier": "model",
            "changed": "model",
            "frozen": ["strategy", "portfolio"],
            "hypothesis": "h",
            "partition": "model_dev",
            "data_version": "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "config_id": "cfg",
            "code_commit": "c",
            "command": "run submit",
            "created_utc": "2026-12-04T00:00:00Z",
            "seed": 0,
            "analytics": true,
            "green_criteria": {"profit_factor": 1.1},
            "holdout_access": "none"
        }))
        .expect("manifest");
        store
            .create(profile.clone(), manifest, "2026-12-04T00:00:00Z".to_owned())
            .await
            .expect("create");
        store
            .link_run(
                profile.clone(),
                "MODEL-2026-12-04-01".to_owned(),
                RunId(Digest::sha256(b"run")),
                "2026-12-04T00:00:00Z".to_owned(),
            )
            .await
            .expect("submit");
        store
            .link_digest(
                profile.clone(),
                "MODEL-2026-12-04-01".to_owned(),
                Digest::sha256(b"digest"),
            )
            .await
            .expect("digest");
        store
            .decide_with_registry(
                profile,
                "MODEL-2026-12-04-01".to_owned(),
                DecisionWrite {
                    decision: ImprovementDecision::Rejected,
                    note: "rejected".to_owned(),
                    decided_at: "2026-12-04T00:01:00Z".to_owned(),
                    baseline: None,
                    invalidation: None,
                },
            )
            .await
            .expect("decide");
        let queue = RecordingQueue::default();
        let report = drain(&store, &queue, DRAIN_LIMIT).await.expect("drain");
        assert_eq!(report.published, 1);
        {
            let published = queue.published.lock().expect("queue");
            assert_eq!(published.len(), 1);
            assert_eq!(published[0].0, ROUTING_RESEARCH_DECIDED);
            let body: serde_json::Value =
                serde_json::from_slice(&published[0].1).expect("envelope");
            assert_eq!(body["v"], serde_json::json!(1));
            assert_eq!(body["type"], serde_json::json!(ROUTING_RESEARCH_DECIDED));
            assert_eq!(body["payload"], serde_json::json!({}));
            assert_eq!(
                body["improvement_id"],
                serde_json::json!("MODEL-2026-12-04-01")
            );
            assert_eq!(body["profile_id"], serde_json::json!("default"));
            let decoded =
                quantrule_runtime::queue::decode_for(ROUTING_RESEARCH_DECIDED, &published[0].1)
                    .expect("documented envelope");
            assert_eq!(
                decoded.field_str("improvement_id"),
                Some("MODEL-2026-12-04-01")
            );
        }
        let report = drain(&store, &queue, DRAIN_LIMIT).await.expect("drain");
        assert_eq!(report.published, 0);
    }
}
