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
        match objects.delete(&artifact.object_key).await {
            Ok(()) => {
                response.bytes = response.bytes.saturating_add(artifact.bytes);
                response.objects.push(artifact.object_key);
            }
            Err(error) => {
                tracing::warn!(
                    object_key = %artifact.object_key,
                    %error,
                    "collected artifact left an orphan object"
                );
            }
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
