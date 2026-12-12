//! The signal-artifact retention sweep.
//!
//! The route is the operator/API entry point; this module is the scheduled
//! caller. Both hold the artifact object gate across the row delete and the
//! object delete, so a concurrent registration cannot insert a row for an
//! object the collection is removing.

use std::sync::Arc;
use std::time::{Duration, SystemTime};

use quantrule_api::{ArtifactKind, CollectArtifactsResponse, ProfileId};
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::clock;
use quantrule_runtime::shutdown::Shutdown;

use super::ARTIFACT_RETENTION_DAYS;
use super::gate::ArtifactObjectGate;
use super::store::ArtifactCatalog;

/// The interval between scheduled retention passes.
pub const SWEEP_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// How many times one collection tries to delete an unshared object.
///
/// The row and tombstone are already committed, so a failed delete cannot be
/// recovered from the catalog row. A bounded retry recovers the transient
/// failure; a permanent one is still logged and left for an operator.
const DELETE_ATTEMPTS: u32 = 3;

/// Collect one profile's expired, unreferenced signal artifacts.
///
/// The caller holds the artifact object gate. A shared object is left in the
/// store; an object-delete failure is logged and the row/tombstone remains the
/// durable record of the collection.
///
/// # Errors
///
/// Returns a human-readable clock or catalog failure.
pub async fn collect_profile(
    catalog: &dyn ArtifactCatalog,
    objects: &dyn ObjectStore,
    profile: ProfileId,
) -> Result<CollectArtifactsResponse, String> {
    let now = SystemTime::now();
    let cutoff = now
        .checked_sub(Duration::from_secs(
            ARTIFACT_RETENTION_DAYS.saturating_mul(86_400),
        ))
        .ok_or_else(|| "the system clock is before the retention window".to_owned())?;
    let collected_at = clock::rfc3339_at(now)
        .map_err(|error| format!("the collection clock is invalid: {error}"))?;
    let cutoff = clock::rfc3339_at(cutoff)
        .map_err(|error| format!("the retention cutoff is invalid: {error}"))?;
    let collected = catalog
        .collect(profile, ArtifactKind::Signal, cutoff, collected_at)
        .await
        .map_err(|error| error.to_string())?;
    let mut response = CollectArtifactsResponse {
        collected: collected.len() as u64,
        ..CollectArtifactsResponse::default()
    };
    for artifact in collected {
        if artifact.object_shared {
            continue;
        }
        let mut last_error = None;
        let mut deleted = false;
        for _ in 0..DELETE_ATTEMPTS {
            match objects.delete(&artifact.object_key).await {
                Ok(()) => {
                    deleted = true;
                    break;
                }
                Err(error) => last_error = Some(error),
            }
        }
        if deleted {
            response.bytes = response.bytes.saturating_add(artifact.bytes);
            response.objects.push(artifact.object_key);
        } else if let Some(error) = last_error {
            tracing::warn!(
                object_key = %artifact.object_key,
                %error,
                "collected artifact left an orphan object"
            );
        }
    }
    Ok(response)
}

/// Run one retention pass over every profile under the object gate.
///
/// # Errors
///
/// Returns a gate or catalog failure. A failure leaves the remaining profiles
/// for the next pass.
pub async fn sweep_once(
    catalog: &dyn ArtifactCatalog,
    objects: &dyn ObjectStore,
    gate: &dyn ArtifactObjectGate,
) -> Result<CollectArtifactsResponse, String> {
    let _gate = gate.lock().await.map_err(|error| error.to_string())?;
    let profiles = catalog
        .profiles()
        .await
        .map_err(|error| error.to_string())?;
    let mut total = CollectArtifactsResponse::default();
    for profile in profiles {
        let response = collect_profile(catalog, objects, profile).await?;
        total.collected = total.collected.saturating_add(response.collected);
        total.bytes = total.bytes.saturating_add(response.bytes);
        total.objects.extend(response.objects);
    }
    Ok(total)
}

/// Sweep immediately, then every `period` until shutdown.
///
/// The first pass is immediate, so a restarted data service collects the
/// expired set before it waits for the interval.
pub fn spawn(
    catalog: Arc<dyn ArtifactCatalog>,
    objects: Arc<dyn ObjectStore>,
    gate: Arc<dyn ArtifactObjectGate>,
    period: Duration,
    mut shutdown: Shutdown,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let period = period.max(Duration::from_millis(1));
        loop {
            if shutdown.is_requested() {
                return;
            }
            match sweep_once(catalog.as_ref(), objects.as_ref(), gate.as_ref()).await {
                Ok(response) if response.collected > 0 => tracing::info!(
                    collected = response.collected,
                    bytes = response.bytes,
                    "signal artifacts collected"
                ),
                Ok(_) => {}
                Err(error) => tracing::warn!(%error, "artifact retention will retry"),
            }
            tokio::select! {
                biased;
                () = shutdown.wait() => return,
                _ = tokio::time::sleep(period) => {}
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifacts::memory::MemoryArtifacts;
    use crate::artifacts::store::{ArtifactCatalog, NewArtifact};
    use quantrule_api::Digest;
    use quantrule_runtime::adapters::BoxFuture;
    use quantrule_runtime::adapters::memory::MemoryObjects;
    use quantrule_runtime::adapters::{Backend, StoreError};
    use quantrule_service_api::data_artifact_key;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// An object store that fails the first `failures` deletes.
    struct FlakyObjects {
        inner: MemoryObjects,
        remaining_failures: AtomicUsize,
    }

    impl ObjectStore for FlakyObjects {
        fn backend(&self) -> Backend {
            self.inner.backend()
        }

        fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
            self.inner.put(key, bytes)
        }

        fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
            self.inner.get(key)
        }

        fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
            self.inner.exists(key)
        }

        fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
            let key = key.to_owned();
            let remaining =
                self.remaining_failures
                    .try_update(Ordering::SeqCst, Ordering::SeqCst, |value| {
                        value.checked_sub(1)
                    });
            let inner = self.inner.clone();
            Box::pin(async move {
                if remaining.is_ok() {
                    return Err(StoreError("a transient delete failure".to_owned()));
                }
                inner.delete(&key).await
            })
        }
    }

    #[tokio::test]
    async fn a_transient_object_delete_failure_is_retried() {
        let catalog = MemoryArtifacts::default();
        let profile = ProfileId::parse("default").expect("profile");
        let id = Digest::sha256(b"retry-artifact");
        let key = data_artifact_key(&id);
        catalog
            .register(
                profile.clone(),
                NewArtifact {
                    artifact_id: id.clone(),
                    kind: ArtifactKind::Signal,
                    object_key: key.clone(),
                    bytes: 128,
                    created_at: "2020-01-01T00:00:00Z".to_owned(),
                },
            )
            .await
            .expect("register");
        let objects = FlakyObjects {
            inner: MemoryObjects::default(),
            remaining_failures: AtomicUsize::new(1),
        };
        objects.put(&key, b"artifact".to_vec()).await.expect("put");

        let response = collect_profile(&catalog, &objects, profile)
            .await
            .expect("collect");
        assert_eq!(response.collected, 1);
        assert_eq!(response.bytes, 128);
        assert_eq!(response.objects, vec![key.clone()]);
        assert!(!objects.exists(&key).await.expect("exists"));
        assert_eq!(
            objects.remaining_failures.load(Ordering::SeqCst),
            0,
            "the retry must consume the transient failure"
        );
    }

    #[tokio::test]
    async fn a_permanent_object_delete_failure_is_reported_once() {
        let catalog = MemoryArtifacts::default();
        let profile = ProfileId::parse("default").expect("profile");
        let id = Digest::sha256(b"stuck-artifact");
        let key = data_artifact_key(&id);
        catalog
            .register(
                profile.clone(),
                NewArtifact {
                    artifact_id: id,
                    kind: ArtifactKind::Signal,
                    object_key: key.clone(),
                    bytes: 128,
                    created_at: "2020-01-01T00:00:00Z".to_owned(),
                },
            )
            .await
            .expect("register");
        let objects = FlakyObjects {
            inner: MemoryObjects::default(),
            remaining_failures: AtomicUsize::new(DELETE_ATTEMPTS as usize),
        };
        objects.put(&key, b"artifact".to_vec()).await.expect("put");

        let response = collect_profile(&catalog, &objects, profile)
            .await
            .expect("collect");
        assert_eq!(response.collected, 1);
        assert_eq!(response.bytes, 0);
        assert!(response.objects.is_empty());
        assert!(objects.exists(&key).await.expect("exists"));
    }
}
