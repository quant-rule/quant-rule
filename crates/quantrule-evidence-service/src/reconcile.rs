//! Dataset-reference reconciliation.
//!
//! A run, research record, or stage registers its dataset reference in the same
//! use case that writes the record. Rows written before the registry existed
//! have no reference, so the service reconciles them once at startup.
//! Registration is idempotent, so a restart or a repeated sweep cannot
//! double-count.
//!
//! The other direction is the release: the consumer delete commits with a
//! tombstone in the evidence database, then the data-service call is attempted.
//! A failed or interrupted call is retried from the tombstone, so an erase
//! cannot leave a reference that blocks the dataset forever.
//!
//! The sweep reads only evidence-owned rows and calls the data service's
//! internal endpoint. It never reads the catalog schema.

use std::sync::Arc;

use quantrule_api::{ArtifactKind, DatasetReferenceKind, StageKind};
use quantrule_runtime::client::{ClientError, DataClient};
use quantrule_service_api::StageArtifactReferenceKind;

use crate::releases::{CitationKind, ReferenceReleaseLog};
use crate::research::ImprovementStore;
use crate::runs::RunStore;
use crate::stage::StageStore;

/// How many references one reconciliation pass reads per source.
pub const RECONCILE_BATCH: usize = 200;

/// The reconciler's durable-mark category for run datasets.
pub const RUN_MARK: &str = "run";
/// The reconciler's durable-mark category for run stage citations.
pub const RUN_CITATION_MARK: &str = "run-citation";
/// The reconciler's durable-mark category for research datasets.
pub const RESEARCH_MARK: &str = "research";
/// The reconciler's durable-mark category for stage datasets.
pub const STAGE_MARK: &str = "stage";

/// Register the next bounded batch of run, research, stage, and citation
/// dataset references.
///
/// Each pass reads at most [`RECONCILE_BATCH`] unmarked rows per source and
/// records a durable mark after each successful registration. The caller
/// repeats the pass; a backlog drains over several passes and a completed
/// history costs one empty query per source.
///
/// # Errors
///
/// Returns a human-readable store or transport failure. A later sweep retries;
/// a missing reference blocks a dataset erase, which is the safe direction.
pub async fn register_all(
    runs: Arc<dyn RunStore>,
    improvements: Arc<dyn ImprovementStore>,
    stages: Arc<dyn StageStore>,
    data: Arc<dyn DataClient>,
) -> Result<usize, String> {
    let mut registered = 0;
    for row in runs
        .submitted_datasets(RECONCILE_BATCH)
        .await
        .map_err(|error| format!("the run reference scan failed: {error}"))?
    {
        data.register_dataset_reference(
            row.profile,
            row.data_version,
            format!("run:{}", row.run_id),
            DatasetReferenceKind::Run,
        )
        .await
        .map_err(|error| format!("the run reference registration failed: {error}"))?;
        runs.mark_reconciled(RUN_MARK, row.run_id.to_string())
            .await
            .map_err(|error| format!("the run reference mark failed: {error}"))?;
        registered += 1;
    }
    for row in runs
        .stage_citations(RECONCILE_BATCH)
        .await
        .map_err(|error| format!("the run stage-citation scan failed: {error}"))?
    {
        let exists = stages
            .find_by_artifact(
                row.profile.clone(),
                StageKind::Model,
                row.artifact_id.clone(),
            )
            .await
            .map_err(|error| format!("the run stage-citation lookup failed: {error}"))?
            .is_some();
        if !exists {
            continue;
        }
        let references = stages
            .add_artifact_reference(
                row.profile,
                row.artifact_id,
                format!("run:{}", row.run_id),
                StageArtifactReferenceKind::Run,
            )
            .await
            .map_err(|error| format!("the run stage-citation registration failed: {error}"))?;
        if references == 0 {
            continue;
        }
        runs.mark_reconciled(RUN_CITATION_MARK, row.run_id.to_string())
            .await
            .map_err(|error| format!("the run citation mark failed: {error}"))?;
        registered += 1;
    }
    for row in improvements
        .submitted_datasets(RECONCILE_BATCH)
        .await
        .map_err(|error| format!("the research reference scan failed: {error}"))?
    {
        data.register_dataset_reference(
            row.profile,
            row.data_version,
            format!("research:{}", row.improvement_id),
            DatasetReferenceKind::Research,
        )
        .await
        .map_err(|error| format!("the research reference registration failed: {error}"))?;
        improvements
            .mark_reconciled(RESEARCH_MARK, row.improvement_id)
            .await
            .map_err(|error| format!("the research reference mark failed: {error}"))?;
        registered += 1;
    }
    for row in stages
        .submitted_datasets(RECONCILE_BATCH)
        .await
        .map_err(|error| format!("the stage reference scan failed: {error}"))?
    {
        data.register_dataset_reference(
            row.profile,
            row.data_version,
            format!("stage:{}", row.stage_run_id),
            DatasetReferenceKind::Stage,
        )
        .await
        .map_err(|error| format!("the stage reference registration failed: {error}"))?;
        stages
            .mark_reconciled(STAGE_MARK, row.stage_run_id.to_string())
            .await
            .map_err(|error| format!("the stage reference mark failed: {error}"))?;
        registered += 1;
    }
    Ok(registered)
}

/// Retry every dataset-reference release the evidence tombstone still holds.
///
/// A `404` means the dataset row is already gone, so nothing can be blocked;
/// the tombstone is confirmed. Any other failure leaves the tombstone pending
/// and stops the pass, because the data service is the shared dependency.
///
/// # Errors
///
/// Returns a human-readable store or transport failure. A later sweep retries.
pub async fn release_all(
    releases: &dyn ReferenceReleaseLog,
    data: &dyn DataClient,
) -> Result<usize, String> {
    let mut released = 0;
    for release in releases
        .pending_releases()
        .await
        .map_err(|error| format!("the release scan failed: {error}"))?
    {
        match data
            .release_dataset_reference(
                release.profile.clone(),
                release.data_version.clone(),
                release.reference_id.clone(),
            )
            .await
        {
            Ok(_) => {}
            Err(error) if dataset_gone(&error) => {}
            Err(error) => {
                let message = error.to_string();
                releases
                    .recorded(&release, Some(&message))
                    .await
                    .map_err(|error| format!("the release record failed: {error}"))?;
                return Err(format!(
                    "the dataset reference {} was not released: {message}",
                    release.reference_id
                ));
            }
        }
        releases
            .recorded(&release, None)
            .await
            .map_err(|error| format!("the release record failed: {error}"))?;
        released += 1;
    }
    Ok(released)
}

/// Retry every stage/signal citation release the tombstone still holds.
///
/// A `404` means the signal artifact is already gone; a stage release is
/// idempotent. Any other failure leaves the tombstone pending and stops the
/// pass, because the owning service is the shared dependency.
///
/// # Errors
///
/// Returns a human-readable store, transport, or missing-service failure. A
/// later sweep retries.
pub async fn release_citations_all(
    releases: &dyn ReferenceReleaseLog,
    stages: Option<&dyn StageStore>,
    data: Option<&dyn DataClient>,
) -> Result<usize, String> {
    let mut released = 0;
    for release in releases
        .pending_citations()
        .await
        .map_err(|error| format!("the citation release scan failed: {error}"))?
    {
        let result = match release.kind {
            CitationKind::Stage => {
                let Some(stages) = stages else {
                    return Err("a stage citation release has no stage store".to_owned());
                };
                stages
                    .release_artifact_reference(
                        release.profile.clone(),
                        release.artifact_id.clone(),
                        release.reference_id.clone(),
                    )
                    .await
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            }
            CitationKind::Signal => {
                let Some(data) = data else {
                    return Err("a signal citation release has no data client".to_owned());
                };
                match data
                    .release_artifact_reference(
                        release.profile.clone(),
                        ArtifactKind::Signal,
                        release.artifact_id.clone(),
                        release.reference_id.clone(),
                    )
                    .await
                {
                    Ok(_) => Ok(()),
                    Err(error) if dataset_gone(&error) => Ok(()),
                    Err(error) => Err(error.to_string()),
                }
            }
        };
        match result {
            Ok(()) => {}
            Err(message) => {
                releases
                    .recorded_citation(&release, Some(&message))
                    .await
                    .map_err(|error| format!("the citation release record failed: {error}"))?;
                return Err(format!(
                    "the citation {} was not released: {message}",
                    release.reference_id
                ));
            }
        }
        releases
            .recorded_citation(&release, None)
            .await
            .map_err(|error| format!("the citation release record failed: {error}"))?;
        released += 1;
    }
    Ok(released)
}

/// Retry every citation-release tombstone until the owner answers or the
/// process drains.
pub fn spawn_citation_release(
    releases: Arc<dyn ReferenceReleaseLog>,
    stages: Option<Arc<dyn StageStore>>,
    data: Option<Arc<dyn DataClient>>,
    period: std::time::Duration,
    mut shutdown: quantrule_runtime::shutdown::Shutdown,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            if shutdown.is_requested() {
                return;
            }
            match release_citations_all(releases.as_ref(), stages.as_deref(), data.as_deref()).await
            {
                Ok(0) => {}
                Ok(count) => tracing::info!(count, "citation references released"),
                Err(error) => {
                    tracing::warn!(%error, "citation-reference release will retry");
                }
            }
            tokio::select! {
                biased;
                () = shutdown.wait() => return,
                () = tokio::time::sleep(period) => {}
            }
        }
    })
}

/// Register the next bounded dataset-reference batch, retrying until the data
/// service answers or the process drains.
///
/// The first pass is immediate. Each pass reads at most
/// [`RECONCILE_BATCH`] unmarked rows per source, so a large history drains over
/// several passes instead of one unbounded sweep. A drain stops the loop at its
/// next boundary; the durable marks let the next process continue where this
/// one stopped.
pub fn spawn_register_all(
    runs: Arc<dyn RunStore>,
    improvements: Arc<dyn ImprovementStore>,
    stages: Arc<dyn StageStore>,
    data: Arc<dyn DataClient>,
    period: std::time::Duration,
    mut shutdown: quantrule_runtime::shutdown::Shutdown,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            if shutdown.is_requested() {
                return;
            }
            match register_all(
                Arc::clone(&runs),
                Arc::clone(&improvements),
                Arc::clone(&stages),
                Arc::clone(&data),
            )
            .await
            {
                Ok(0) => {}
                Ok(count) => {
                    tracing::info!(count, "dataset references reconciled");
                }
                Err(error) => {
                    tracing::warn!(%error, "dataset-reference reconciliation will retry");
                }
            }
            tokio::select! {
                biased;
                () = shutdown.wait() => return,
                () = tokio::time::sleep(period) => {}
            }
        }
    })
}

/// Retry every dataset-reference release the tombstone holds until the data
/// service answers or the process drains.
pub fn spawn_release_all(
    releases: Arc<dyn ReferenceReleaseLog>,
    data: Arc<dyn DataClient>,
    period: std::time::Duration,
    mut shutdown: quantrule_runtime::shutdown::Shutdown,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        loop {
            if shutdown.is_requested() {
                return;
            }
            match release_all(releases.as_ref(), data.as_ref()).await {
                Ok(0) => {}
                Ok(count) => tracing::info!(count, "dataset references released"),
                Err(error) => {
                    tracing::warn!(%error, "dataset-reference release will retry");
                }
            }
            tokio::select! {
                biased;
                () = shutdown.wait() => return,
                () = tokio::time::sleep(period) => {}
            }
        }
    })
}

/// Whether the dataset is already gone, which means no release is needed.
///
/// The data service answers `404` when the catalog row no longer exists. That
/// is the state a release wants, so it confirms the tombstone; treating it as
/// a retry would keep a dead reference pending forever.
fn dataset_gone(error: &ClientError) -> bool {
    matches!(error, ClientError::Status { status: 404, .. })
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_api::{Digest, ProfileId, RunId};
    use quantrule_runtime::client::{MemoryDataClient, Service};
    use quantrule_service_api::NewRun;

    use crate::research::MemoryImprovementStore;
    use crate::runs::{DatasetReferenceRelease, MemoryRuns};

    fn profile(name: &str) -> ProfileId {
        ProfileId::parse(name).expect("profile")
    }

    #[tokio::test]
    async fn every_current_run_is_registered_once() {
        let runs = Arc::new(MemoryRuns::default());
        let data = Arc::new(MemoryDataClient::default());
        let owner = profile("default");
        let data_version = Digest::sha256(b"reconcile-dataset");
        let submitted = runs
            .submit(
                owner.clone(),
                NewRun {
                    run_id: RunId(Digest::sha256(b"reconcile-run")),
                    lineage: Vec::new(),
                    config_id: "cfg".to_owned(),
                    data_version: data_version.clone(),
                    config_hash: Digest::sha256(b"config"),
                    model_version: "model:price-core@2026-12-12".to_owned(),
                    image_digest: Digest::sha256(b"image"),
                    model_artifact_id: None,
                    owner: "default".to_owned(),
                    submitted_at: "2026-11-20T00:00:00Z".to_owned(),
                },
            )
            .await
            .expect("submit");
        let run_id = submitted.record().run_id.clone();
        let improvements: Arc<dyn ImprovementStore> = Arc::new(MemoryImprovementStore::default());
        let stages: Arc<dyn StageStore> = Arc::new(crate::stage::MemoryStages::default());
        let registered = register_all(
            Arc::clone(&runs) as Arc<dyn RunStore>,
            improvements,
            Arc::clone(&stages),
            Arc::clone(&data) as Arc<dyn DataClient>,
        )
        .await
        .expect("reconcile");
        assert_eq!(registered, 1);
        assert_eq!(
            data.reference_ids(&owner, &data_version.to_string()),
            vec![format!("run:{run_id}")]
        );

        // A second sweep reads no unmarked row and stays quiet.
        let registered = register_all(
            Arc::clone(&runs) as Arc<dyn RunStore>,
            Arc::new(MemoryImprovementStore::default()),
            stages,
            data as Arc<dyn DataClient>,
        )
        .await
        .expect("reconcile again");
        assert_eq!(registered, 0);
    }

    #[tokio::test]
    async fn a_large_history_drains_in_bounded_batches() {
        let runs = Arc::new(MemoryRuns::default());
        let data = Arc::new(MemoryDataClient::default());
        let owner = profile("default");
        let data_version = Digest::sha256(b"bounded-dataset");
        for index in 0..=RECONCILE_BATCH {
            runs.submit(
                owner.clone(),
                NewRun {
                    run_id: RunId(Digest::sha256(format!("bounded-run-{index}").as_bytes())),
                    lineage: Vec::new(),
                    config_id: "cfg".to_owned(),
                    data_version: data_version.clone(),
                    config_hash: Digest::sha256(b"config"),
                    model_version: "model:price-core@2026-12-12".to_owned(),
                    image_digest: Digest::sha256(b"image"),
                    model_artifact_id: None,
                    owner: "default".to_owned(),
                    submitted_at: "2026-11-20T00:00:00Z".to_owned(),
                },
            )
            .await
            .expect("submit");
        }
        let improvements: Arc<dyn ImprovementStore> = Arc::new(MemoryImprovementStore::default());
        let stages: Arc<dyn StageStore> = Arc::new(crate::stage::MemoryStages::default());

        let first = register_all(
            Arc::clone(&runs) as Arc<dyn RunStore>,
            Arc::clone(&improvements),
            Arc::clone(&stages),
            Arc::clone(&data) as Arc<dyn DataClient>,
        )
        .await
        .expect("first batch");
        assert_eq!(first, RECONCILE_BATCH);

        let second = register_all(
            Arc::clone(&runs) as Arc<dyn RunStore>,
            Arc::clone(&improvements),
            Arc::clone(&stages),
            Arc::clone(&data) as Arc<dyn DataClient>,
        )
        .await
        .expect("second batch");
        assert_eq!(second, 1);

        let third = register_all(
            Arc::clone(&runs) as Arc<dyn RunStore>,
            improvements,
            stages,
            data as Arc<dyn DataClient>,
        )
        .await
        .expect("third batch");
        assert_eq!(third, 0);
    }

    #[tokio::test]
    async fn an_erased_records_tombstone_releases_its_dataset_reference() {
        let owner = profile("default");
        let data_version = Digest::sha256(b"release-dataset");
        let runs = MemoryRuns::default();
        let data = MemoryDataClient::default();
        data.register_dataset_reference(
            owner.clone(),
            data_version.clone(),
            "run:release".to_owned(),
            DatasetReferenceKind::Run,
        )
        .await
        .expect("reference");
        runs.record(DatasetReferenceRelease {
            profile: owner.clone(),
            data_version: data_version.clone(),
            reference_id: "run:release".to_owned(),
            kind: DatasetReferenceKind::Run,
        })
        .await
        .expect("tombstone");

        let released = release_all(&runs, &data).await.expect("release");
        assert_eq!(released, 1);
        assert!(runs.pending_releases().await.expect("releases").is_empty());
        assert!(
            data.reference_ids(&owner, &data_version.to_string())
                .is_empty(),
            "the tombstone did not release the reference"
        );

        // A second pass is quiet.
        assert_eq!(release_all(&runs, &data).await.expect("second"), 0);
    }

    #[test]
    fn a_missing_dataset_confirms_the_release() {
        let missing = ClientError::Status {
            service: Service::Data,
            status: 404,
            message: "dataset is unknown".to_owned(),
        };
        assert!(dataset_gone(&missing));
        let unavailable = ClientError::Status {
            service: Service::Data,
            status: 503,
            message: "try later".to_owned(),
        };
        assert!(!dataset_gone(&unavailable));
    }
}
