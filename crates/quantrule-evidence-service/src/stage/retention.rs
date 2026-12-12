//! Stage retention and explicit cleanup.
//!
//! A diagnostic stage is temporary. This module deletes only the `stage`
//! schema rows and the stage object namespace; it never names a run, a research
//! record, or a run artifact key. The cutoff is injected as an RFC 3339 UTC
//! instant, so a test expires a stage without sleeping and a service reads the
//! clock once at its boundary.
//!
//! The manifest is written last and is the visible edge of a stage bundle. A
//! blob is removed only when no remaining stage artifact references its hash,
//! and a run blob lives under a different prefix, so a shared digest is never a
//! reason to delete a run artifact.

use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use quantrule_api::CleanupReport;
use quantrule_runtime::adapters::{ObjectStore, StoreError};
use quantrule_runtime::client::DataClient;
use quantrule_runtime::clock;
use quantrule_service_api::StageManifest;

use crate::operations::OperationsStatus;
use crate::releases::ReferenceReleaseLog;
use crate::runs::DatasetReferenceRelease;
use crate::stage::{
    StageDeletion, StageExpiry, StageGate, StageManifestRef, StageStore, StageStoreError,
};

/// Why stage retention could not finish.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RetentionError {
    /// A clock reading was before the Unix epoch.
    Clock(String),
    /// The stage store refused a statement.
    Store(String),
    /// The object store refused a delete.
    Object(String),
}

impl std::fmt::Display for RetentionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Clock(message) | Self::Store(message) | Self::Object(message) => {
                formatter.write_str(message)
            }
        }
    }
}

impl std::error::Error for RetentionError {}

/// The interval between stage-retention sweeps.
pub const SWEEP_INTERVAL: Duration = Duration::from_secs(60 * 60);

/// What one cleanup pass removed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RetentionReport {
    /// How many stage rows were deleted.
    pub stages: usize,
    /// How many object keys were deleted.
    pub objects: usize,
}

/// The RFC 3339 UTC cutoff for a retention window.
///
/// The stored submission instant and the cutoff use one fixed spelling, so the
/// store compares them as text. A window of zero days is refused by the
/// configuration reader, so the subtraction is always meaningful.
///
/// # Errors
///
/// Returns [`RetentionError::Clock`] when `now` precedes the Unix epoch.
pub fn cutoff(now: SystemTime, days: u64) -> Result<String, RetentionError> {
    let seconds = now
        .duration_since(UNIX_EPOCH)
        .map_err(|error| RetentionError::Clock(error.to_string()))?
        .as_secs();
    let retained = days.saturating_mul(86_400);
    Ok(clock::rfc3339(seconds.saturating_sub(retained)))
}

/// Delete every stage older than `cutoff` and its unreferenced blobs.
///
/// # Errors
///
/// Returns [`RetentionError`] when the stage store or the object store fails.
pub async fn purge_expired(
    stages: &dyn StageStore,
    objects: &dyn ObjectStore,
    releases: Option<&dyn ReferenceReleaseLog>,
    data: Option<&dyn DataClient>,
    cutoff: &str,
) -> Result<RetentionReport, RetentionError> {
    let expiry = stages.purge_expired(cutoff).await.map_err(store_error)?;
    let objects = remove_expiry(stages, objects, &expiry).await?;
    release_pending(releases, data, &expiry.releases).await?;
    Ok(RetentionReport {
        stages: expiry.stages.len(),
        objects,
    })
}

/// The dependencies one stage-retention sweep holds.
pub struct RetentionServices {
    /// The stage store whose expired rows are removed.
    pub stages: Arc<dyn StageStore>,
    /// The stage object namespace.
    pub objects: Arc<dyn ObjectStore>,
    /// The release tombstone log, when a database is configured.
    pub releases: Option<Arc<dyn ReferenceReleaseLog>>,
    /// The data service that confirms a dataset release.
    pub data: Option<Arc<dyn DataClient>>,
    /// The operations status the pass reports to.
    pub operations: Arc<OperationsStatus>,
    /// The cross-replica stage gate.
    pub gate: Arc<dyn StageGate>,
}

/// Sweep expired stages now, then on every `period` until the task is dropped.
///
/// The first tick is immediate, so a restart still performs the startup pass.
/// The period is clamped to at least 1 ms so a zero value cannot panic the
/// interval constructor.
pub async fn sweep(
    services: RetentionServices,
    days: u64,
    period: Duration,
    mut shutdown: quantrule_runtime::shutdown::Shutdown,
) {
    let RetentionServices {
        stages,
        objects,
        releases,
        data,
        operations,
        gate,
    } = services;
    let mut interval = tokio::time::interval(period.max(Duration::from_millis(1)));
    loop {
        tokio::select! {
            biased;
            () = shutdown.wait() => return,
            _ = interval.tick() => {}
        }
        let _guard = match gate.lock().await {
            Ok(guard) => guard,
            Err(error) => {
                tracing::warn!(%error, "stage retention could not take the cross-replica gate");
                operations.record(CleanupReport {
                    completed_utc: clock::rfc3339(0),
                    stages_removed: 0,
                    objects_removed: 0,
                    error: Some(error.to_string()),
                });
                continue;
            }
        };
        let report = run_cleanup(
            stages.as_ref(),
            objects.as_ref(),
            releases.as_deref(),
            data.as_deref(),
            SystemTime::now(),
            days,
        )
        .await;
        if let Some(error) = report.error.as_deref() {
            tracing::warn!(
                %error,
                completed_utc = %report.completed_utc,
                "stage retention did not finish"
            );
        } else {
            tracing::info!(
                stages = report.stages_removed,
                objects = report.objects_removed,
                days,
                completed_utc = %report.completed_utc,
                "expired stage runs removed"
            );
        }
        operations.record(report);
    }
}

/// Run one cleanup pass and describe it for the operations route.
///
/// The cleanup instant is read once from the injected clock. A failed cutoff or
/// purge still returns a report with the error, so the caller records a visible
/// failure instead of leaving the previous status in place.
pub async fn run_cleanup(
    stages: &dyn StageStore,
    objects: &dyn ObjectStore,
    releases: Option<&dyn ReferenceReleaseLog>,
    data: Option<&dyn DataClient>,
    now: SystemTime,
    days: u64,
) -> CleanupReport {
    let completed_utc = now.duration_since(UNIX_EPOCH).map_or_else(
        |_| clock::rfc3339(0),
        |duration| clock::rfc3339(duration.as_secs()),
    );
    let result = match cutoff(now, days) {
        Ok(cutoff) => purge_expired(stages, objects, releases, data, &cutoff).await,
        Err(error) => Err(error),
    };
    match result {
        Ok(report) => CleanupReport {
            completed_utc,
            stages_removed: report.stages,
            objects_removed: report.objects,
            error: None,
        },
        Err(error) => CleanupReport {
            completed_utc,
            stages_removed: 0,
            objects_removed: 0,
            error: Some(error.to_string()),
        },
    }
}

/// Delete the objects of a stage row that was already deleted explicitly.
///
/// # Errors
///
/// Returns [`RetentionError`] when the stage store or the object store fails.
pub async fn remove_deleted(
    stages: &dyn StageStore,
    objects: &dyn ObjectStore,
    releases: Option<&dyn ReferenceReleaseLog>,
    data: Option<&dyn DataClient>,
    deletion: &StageDeletion,
) -> Result<usize, RetentionError> {
    let expiry = StageExpiry {
        stages: vec![StageManifestRef {
            stage_run_id: deletion.stage_run_id.clone(),
            lease_term: deletion.lease_term,
        }],
        artifact_hashes: deletion.artifact_hashes.clone(),
        releases: deletion.releases.clone(),
    };
    let removed = remove_expiry(stages, objects, &expiry).await?;
    release_pending(releases, data, &expiry.releases).await?;
    Ok(removed)
}

async fn remove_expiry(
    stages: &dyn StageStore,
    objects: &dyn ObjectStore,
    expiry: &StageExpiry,
) -> Result<usize, RetentionError> {
    let mut removed = 0;
    let mut live = false;
    for stage in &expiry.stages {
        // A re-created content-addressed stage has the same id and a fresh row.
        // A cited stage also keeps its row. In either case the old deletion
        // event must not remove the live row's manifest or blob.
        if stages
            .get_any(stage.stage_run_id.to_string())
            .await
            .map_err(store_error)?
            .is_some()
        {
            live = true;
            continue;
        }
        for key in StageManifest::keys(&stage.stage_run_id, stage.lease_term) {
            objects.delete(&key).await.map_err(object_error)?;
        }
        removed += 1;
    }
    if live {
        // A live stage can own any of the shared hashes in this batch; leave
        // the blobs to the next pass, when no live row remains.
        return Ok(removed);
    }
    for sha256 in &expiry.artifact_hashes {
        if !stages
            .artifact_referenced(sha256.clone())
            .await
            .map_err(store_error)?
        {
            objects
                .delete(&StageManifest::blob_key(sha256))
                .await
                .map_err(object_error)?;
            removed += 1;
        }
    }
    Ok(removed)
}

async fn release_pending(
    releases: Option<&dyn ReferenceReleaseLog>,
    data: Option<&dyn DataClient>,
    pending: &[DatasetReferenceRelease],
) -> Result<(), RetentionError> {
    let (Some(releases), Some(data)) = (releases, data) else {
        return Ok(());
    };
    for release in pending {
        releases
            .record(release.clone())
            .await
            .map_err(|error| RetentionError::Store(error.to_string()))?;
        match data
            .release_dataset_reference(
                release.profile.clone(),
                release.data_version.clone(),
                release.reference_id.clone(),
            )
            .await
        {
            Ok(_) => {
                releases
                    .recorded(release, None)
                    .await
                    .map_err(|error| RetentionError::Store(error.to_string()))?;
            }
            Err(error) => {
                releases
                    .recorded(release, Some(&error.to_string()))
                    .await
                    .map_err(|record| RetentionError::Store(record.to_string()))?;
                return Err(RetentionError::Store(error.to_string()));
            }
        }
    }
    Ok(())
}

fn store_error(error: StageStoreError) -> RetentionError {
    RetentionError::Store(error.to_string())
}

fn object_error(error: StoreError) -> RetentionError {
    RetentionError::Object(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn the_cutoff_is_the_retention_window_before_now() {
        let now = UNIX_EPOCH + Duration::from_secs(1_800_000_000);
        assert_eq!(
            cutoff(now, 30).expect("cutoff"),
            clock::rfc3339(1_800_000_000 - 30 * 86_400)
        );
        assert_eq!(
            cutoff(UNIX_EPOCH + Duration::from_secs(10), 30).expect("past cutoff"),
            "1970-01-01T00:00:00Z"
        );
    }

    #[test]
    fn a_pre_epoch_clock_is_refused() {
        let before = UNIX_EPOCH - Duration::from_secs(1);
        assert!(matches!(cutoff(before, 1), Err(RetentionError::Clock(_))));
    }

    #[tokio::test]
    async fn a_recreated_stage_keeps_its_manifest_after_an_old_deletion() {
        use quantrule_api::{
            ArtifactRef, Digest, ProfileId, StageArtifact, StageInput, StageKind, StageProvenance,
        };
        use quantrule_runtime::adapters::memory::MemoryObjects;
        use quantrule_service_api::{NewStageRun, StageManifest};

        use crate::stage::{MemoryStages, StageDeleteOutcome, StageStore};

        let store = MemoryStages::default();
        let objects = MemoryObjects::default();
        let profile = ProfileId::parse("retention-recreate").expect("profile");
        let provenance = StageProvenance {
            data_version: Digest::sha256(b"data"),
            config_hash: Digest::sha256(b"config"),
            model_version: "model:price-core@2026-12-12".to_owned(),
            image_digest: Digest::sha256(b"image"),
        };
        let run = NewStageRun::new(
            StageKind::Model,
            "cfg".to_owned(),
            StageInput::DataVersion {
                data_version: provenance.data_version.clone(),
            },
            provenance,
            "owner".to_owned(),
            "2026-01-01T00:00:00Z".to_owned(),
        );
        let created = store
            .create(profile.clone(), run.clone())
            .await
            .expect("create");
        let id = created.record().stage_run_id.clone();
        let claimed = match store
            .claim(id.to_string(), "worker".to_owned(), None)
            .await
            .expect("claim")
        {
            crate::stage::StageClaimOutcome::Claimed(record) => record,
            other => panic!("unexpected claim: {other:?}"),
        };
        let hash = Digest::sha256(b"artifact");
        let artifact = StageArtifact::from_files(vec![ArtifactRef {
            name: "results.json".to_owned(),
            bytes: 2,
            sha256: hash.clone(),
        }])
        .expect("artifact");
        store
            .complete(id.to_string(), claimed.lease_term, artifact)
            .await
            .expect("complete");
        let deletion = match store
            .delete(profile.clone(), id.to_string())
            .await
            .expect("delete")
        {
            StageDeleteOutcome::Deleted(deletion) => deletion,
            other => panic!("unexpected delete: {other:?}"),
        };
        objects
            .store(
                &StageManifest::term_key(&id, claimed.lease_term),
                b"{}".to_vec(),
            )
            .await
            .expect("manifest");
        objects
            .store(&StageManifest::blob_key(&hash), b"{}".to_vec())
            .await
            .expect("blob");
        // The same content identity is submitted again before the old deletion
        // sweep runs. The live row must keep the manifest and the blob.
        store.create(profile, run).await.expect("re-create");
        let removed = remove_deleted(&store, &objects, None, None, &deletion)
            .await
            .expect("remove_deleted");
        assert_eq!(removed, 0, "a live stage's objects were removed");
        assert!(
            objects
                .read(&StageManifest::term_key(&id, claimed.lease_term))
                .is_some(),
            "the new stage's manifest was removed"
        );
        assert!(
            objects.read(&StageManifest::blob_key(&hash)).is_some(),
            "the new stage's blob was removed"
        );
    }
}
