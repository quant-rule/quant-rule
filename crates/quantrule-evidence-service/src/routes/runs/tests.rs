use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::reconcile::{release_all, release_citations_all};
use crate::releases::{CitationRelease, ReferenceReleaseLog};
use crate::runs::{DatasetReferenceRelease, MemoryRuns, NewRun, RunStore};
use crate::stage::MemoryStages;
use quantrule_api::{
    ArtifactKind, ArtifactReferenceCount, ArtifactReferenceKind, DatasetReferenceKind, Digest,
    ProfileId, RunId,
};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::client::{ClientError, DataClient, MemoryDataClient, Service};

fn profile() -> ProfileId {
    ProfileId::parse("test").expect("the test profile")
}

fn data_version() -> Digest {
    Digest::sha256(b"the test dataset")
}

fn run_id() -> RunId {
    RunId(Digest::sha256(b"the test run"))
}

fn new_run() -> NewRun {
    NewRun {
        run_id: run_id(),
        config_id: "cfg_test".to_owned(),
        data_version: data_version(),
        config_hash: Digest::sha256(b"the test config"),
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: Digest::sha256(b"the test image"),
        model_artifact_id: None,
        lineage: Vec::new(),
        owner: profile().as_str().to_owned(),
        submitted_at: "2026-11-30T00:00:00Z".to_owned(),
    }
}

#[tokio::test]
async fn an_existing_run_keeps_its_references() {
    let profile = profile();
    let version = data_version();
    let runs = MemoryRuns::default();
    let data = MemoryDataClient::default();
    let stages = MemoryStages::default();
    let run_id = run_id().to_string();
    let reference_id = format!("run:{run_id}");
    runs.submit(profile.clone(), new_run())
        .await
        .expect("the run submission");
    data.register_dataset_reference(
        profile.clone(),
        version.clone(),
        reference_id.clone(),
        DatasetReferenceKind::Run,
    )
    .await
    .expect("the dataset reference");

    release_unowned_run(UnownedRunReferences {
        runs: &runs,
        data: &data,
        stages: Some(&stages),
        releases: None,
        profile: &profile,
        run_id: &run_id,
        data_version: &version,
        stage_artifacts: &[],
        signal_artifacts: &[],
    })
    .await;

    assert_eq!(
        data.reference_ids(&profile, &version.to_string()),
        vec![reference_id],
        "a live run lost its dataset reference"
    );
}

#[tokio::test]
async fn an_absent_run_releases_its_references() {
    let profile = profile();
    let version = data_version();
    let runs = MemoryRuns::default();
    let data = MemoryDataClient::default();
    let stages = MemoryStages::default();
    let run_id = run_id().to_string();
    let reference_id = format!("run:{run_id}");
    data.register_dataset_reference(
        profile.clone(),
        version.clone(),
        reference_id,
        DatasetReferenceKind::Run,
    )
    .await
    .expect("the dataset reference");

    release_unowned_run(UnownedRunReferences {
        runs: &runs,
        data: &data,
        stages: Some(&stages),
        releases: None,
        profile: &profile,
        run_id: &run_id,
        data_version: &version,
        stage_artifacts: &[],
        signal_artifacts: &[],
    })
    .await;

    assert!(
        data.reference_ids(&profile, &version.to_string())
            .is_empty(),
        "an absent run kept its dataset reference"
    );
}

/// An in-memory release log that records both dataset and citation tombstones.
#[derive(Clone, Default)]
struct ReleaseLog {
    releases: Arc<std::sync::Mutex<Vec<DatasetReferenceRelease>>>,
    citations: Arc<std::sync::Mutex<Vec<CitationRelease>>>,
}

impl ReferenceReleaseLog for ReleaseLog {
    fn record(
        &self,
        release: DatasetReferenceRelease,
    ) -> BoxFuture<Result<(), crate::releases::ReleaseLogError>> {
        let releases = Arc::clone(&self.releases);
        Box::pin(async move {
            releases
                .lock()
                .map_err(|_| crate::releases::ReleaseLogError("the release lock".to_owned()))?
                .push(release);
            Ok(())
        })
    }

    fn pending_releases(
        &self,
    ) -> BoxFuture<Result<Vec<DatasetReferenceRelease>, crate::releases::ReleaseLogError>> {
        let releases = Arc::clone(&self.releases);
        Box::pin(async move {
            Ok(releases
                .lock()
                .map_err(|_| crate::releases::ReleaseLogError("the release lock".to_owned()))?
                .clone())
        })
    }

    fn recorded(
        &self,
        release: &DatasetReferenceRelease,
        error: Option<&str>,
    ) -> BoxFuture<Result<(), crate::releases::ReleaseLogError>> {
        let releases = Arc::clone(&self.releases);
        let release = release.clone();
        let confirmed = error.is_none();
        Box::pin(async move {
            if confirmed {
                releases
                    .lock()
                    .map_err(|_| crate::releases::ReleaseLogError("the release lock".to_owned()))?
                    .retain(|row| row != &release);
            }
            Ok(())
        })
    }

    fn record_citation(
        &self,
        release: CitationRelease,
    ) -> BoxFuture<Result<(), crate::releases::ReleaseLogError>> {
        let citations = Arc::clone(&self.citations);
        Box::pin(async move {
            citations
                .lock()
                .map_err(|_| crate::releases::ReleaseLogError("the citation lock".to_owned()))?
                .push(release);
            Ok(())
        })
    }

    fn pending_citations(
        &self,
    ) -> BoxFuture<Result<Vec<CitationRelease>, crate::releases::ReleaseLogError>> {
        let citations = Arc::clone(&self.citations);
        Box::pin(async move {
            Ok(citations
                .lock()
                .map_err(|_| crate::releases::ReleaseLogError("the citation lock".to_owned()))?
                .clone())
        })
    }

    fn recorded_citation(
        &self,
        release: &CitationRelease,
        error: Option<&str>,
    ) -> BoxFuture<Result<(), crate::releases::ReleaseLogError>> {
        let citations = Arc::clone(&self.citations);
        let release = release.clone();
        let confirmed = error.is_none();
        Box::pin(async move {
            if confirmed {
                citations
                    .lock()
                    .map_err(|_| crate::releases::ReleaseLogError("the citation lock".to_owned()))?
                    .retain(|row| row != &release);
            }
            Ok(())
        })
    }
}

/// A memory data client whose release calls fail while the flag is set.
#[derive(Clone)]
struct FailingReleaseData {
    inner: MemoryDataClient,
    fail: Arc<AtomicBool>,
}

impl Default for FailingReleaseData {
    fn default() -> Self {
        Self {
            inner: MemoryDataClient::default(),
            fail: Arc::new(AtomicBool::new(true)),
        }
    }
}

impl DataClient for FailingReleaseData {
    fn config_bundle(
        &self,
        profile: ProfileId,
        config_id: String,
    ) -> BoxFuture<Result<Option<quantrule_service_api::ConfigBundle>, ClientError>> {
        self.inner.config_bundle(profile, config_id)
    }

    fn dataset_object(
        &self,
        profile: ProfileId,
        data_version: String,
    ) -> BoxFuture<Result<Option<quantrule_service_api::DatasetObject>, ClientError>> {
        self.inner.dataset_object(profile, data_version)
    }

    fn dataset_summaries(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<quantrule_api::DatasetSummary>, ClientError>> {
        self.inner.dataset_summaries(profile)
    }

    fn pack_bytes(
        &self,
        profile: ProfileId,
        pack_id: Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>> {
        self.inner.pack_bytes(profile, pack_id)
    }

    fn signal_bytes(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>> {
        self.inner.signal_bytes(profile, artifact_id)
    }

    fn dataset_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>> {
        self.inner.dataset_count(profile)
    }

    fn register_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: Digest,
        reference_id: String,
        kind: DatasetReferenceKind,
    ) -> BoxFuture<Result<quantrule_api::DatasetReferenceCount, ClientError>> {
        self.inner
            .register_dataset_reference(profile, data_version, reference_id, kind)
    }

    fn release_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<quantrule_api::DatasetReferenceCount, ClientError>> {
        let fail = Arc::clone(&self.fail);
        let inner = self.inner.clone();
        Box::pin(async move {
            if fail.load(Ordering::SeqCst) {
                return Err(ClientError::Status {
                    service: Service::Data,
                    status: 503,
                    message: "the data service is down".to_owned(),
                });
            }
            inner
                .release_dataset_reference(profile, data_version, reference_id)
                .await
        })
    }

    fn add_artifact_reference(
        &self,
        profile: ProfileId,
        kind: ArtifactKind,
        artifact_id: Digest,
        reference_id: String,
        reference_kind: ArtifactReferenceKind,
    ) -> BoxFuture<Result<ArtifactReferenceCount, ClientError>> {
        self.inner
            .add_artifact_reference(profile, kind, artifact_id, reference_id, reference_kind)
    }

    fn release_artifact_reference(
        &self,
        profile: ProfileId,
        kind: ArtifactKind,
        artifact_id: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<ArtifactReferenceCount, ClientError>> {
        let fail = Arc::clone(&self.fail);
        let inner = self.inner.clone();
        Box::pin(async move {
            if fail.load(Ordering::SeqCst) {
                return Err(ClientError::Status {
                    service: Service::Data,
                    status: 503,
                    message: "the data service is down".to_owned(),
                });
            }
            inner
                .release_artifact_reference(profile, kind, artifact_id, reference_id)
                .await
        })
    }
}

#[tokio::test]
async fn a_failed_submission_keeps_its_release_tombstone_until_the_retry() {
    let profile = profile();
    let version = data_version();
    let runs = MemoryRuns::default();
    let log = ReleaseLog::default();
    let data = FailingReleaseData::default();
    let stages = MemoryStages::default();
    let run_id = run_id().to_string();
    let reference_id = format!("run:{run_id}");
    let stage_artifact = Digest::sha256(b"the failed submission's stage");
    data.inner
        .register_dataset_reference(
            profile.clone(),
            version.clone(),
            reference_id.clone(),
            DatasetReferenceKind::Run,
        )
        .await
        .expect("the dataset reference");

    release_unowned_run(UnownedRunReferences {
        runs: &runs,
        data: &data,
        stages: Some(&stages),
        releases: Some(&log),
        profile: &profile,
        run_id: &run_id,
        data_version: &version,
        stage_artifacts: std::slice::from_ref(&stage_artifact),
        signal_artifacts: &[],
    })
    .await;

    assert!(
        log.pending_releases()
            .await
            .expect("the pending dataset releases")
            .iter()
            .any(|release| release.reference_id == reference_id),
        "the failed dataset release was not recorded"
    );
    assert!(
        log.pending_citations()
            .await
            .expect("the pending citations")
            .iter()
            .any(|release| release.artifact_id == stage_artifact),
        "the failed stage release was not recorded"
    );

    data.fail.store(false, Ordering::SeqCst);
    release_all(&log, &data)
        .await
        .expect("the dataset release retry");
    release_citations_all(&log, Some(&stages), None)
        .await
        .expect("the citation release retry");
    assert!(
        log.pending_releases()
            .await
            .expect("the confirmed dataset releases")
            .is_empty(),
        "the dataset tombstone remained pending"
    );
    assert!(
        log.pending_citations()
            .await
            .expect("the confirmed citations")
            .is_empty(),
        "the citation tombstone remained pending"
    );
    assert!(
        data.inner
            .reference_ids(&profile, &version.to_string())
            .is_empty(),
        "the dataset reference survived the retry"
    );
}
