//! Shared fixtures and fakes for the diagnostic stage worker tests.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use quantrule_api::{
    ArtifactRef, Digest, ProfileId, StageArtifact, StageInput, StageKind, StageProvenance,
};
use quantrule_backtest_service::stage::executor::StagedDirectory;
use quantrule_backtest_service::stage::{
    StageDispatch, StageExecutor, StageExecutorError, StageFile, StageOutput, StageWorkerServices,
};
use quantrule_runtime::adapters::memory::MemoryObjects;
use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, Queue, QueueError, StoreError};
use quantrule_runtime::client::{MemoryStageClient, Service, StageClient};
use quantrule_service_api::{NewStageRun, StageManifest, StageRecord};

#[allow(unused_imports)]
pub use quantrule_api::{StageRunDetail, StageRunSummary, StageState};
#[allow(unused_imports)]
pub use quantrule_runtime::client::ClientError;
#[allow(unused_imports)]
pub use quantrule_service_api::{STAGE_MANIFEST_SCHEMA, StageClaimOutcome};

type Messages = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

/// A queue fake that records every publish.
#[derive(Clone, Default)]
pub struct MemoryQueue {
    messages: Messages,
}

impl Queue for MemoryQueue {
    fn backend(&self) -> Backend {
        Backend::InProcess
    }

    fn publish(&self, key: &str, payload: Vec<u8>) -> BoxFuture<Result<(), QueueError>> {
        let messages = Arc::clone(&self.messages);
        let key = key.to_owned();
        Box::pin(async move {
            messages
                .lock()
                .map_err(|_| QueueError("the queue lock is poisoned".to_owned()))?
                .push((key, payload));
            Ok(())
        })
    }
}

impl MemoryQueue {
    pub fn keys(&self) -> Vec<String> {
        self.messages
            .lock()
            .expect("queue")
            .iter()
            .map(|(key, _)| key.clone())
            .collect()
    }

    pub fn payloads(&self, key: &str) -> Vec<Vec<u8>> {
        self.messages
            .lock()
            .expect("queue")
            .iter()
            .filter(|(name, _)| name == key)
            .map(|(_, payload)| payload.clone())
            .collect()
    }
}

fn digest(seed: &[u8]) -> Digest {
    Digest::sha256(seed)
}

fn profile() -> ProfileId {
    ProfileId::parse("default").expect("profile")
}

/// The stage submitted by the fixture.
pub fn new_stage(seed: &[u8]) -> NewStageRun {
    let data_version = digest(seed);
    NewStageRun::new(
        StageKind::Model,
        "cfg-1".to_owned(),
        StageInput::DataVersion {
            data_version: data_version.clone(),
        },
        StageProvenance {
            data_version,
            config_hash: digest(b"config"),
            model_version: "model:price-core@2026-12-12".to_owned(),
            image_digest: digest(b"image"),
        },
        "default".to_owned(),
        "2026-11-17T00:00:00Z".to_owned(),
    )
}

pub struct Fixture {
    pub evidence: MemoryStageClient,
    pub objects: MemoryObjects,
    pub queue: MemoryQueue,
    pub services: StageWorkerServices,
    pub stage_run_id: String,
}

impl Fixture {
    pub async fn new(seed: &[u8]) -> Self {
        let evidence = MemoryStageClient::default();
        let objects = MemoryObjects::default();
        let queue = MemoryQueue::default();
        let record = evidence
            .submit(&profile(), new_stage(seed))
            .await
            .expect("submit the stage");
        let services = StageWorkerServices {
            evidence: Arc::new(evidence.clone()),
            objects: Arc::new(objects.clone()),
            queue: Arc::new(queue.clone()),
            holder: "stage-worker-test".to_owned(),
            image_digest: None,
        };
        Self {
            evidence,
            objects,
            queue,
            services,
            stage_run_id: record.stage_run_id.to_string(),
        }
    }
}

/// A deterministic successful executor.
pub struct Success(pub Vec<StageFile>);

impl StageExecutor for Success {
    fn execute(&self, _record: &StageRecord) -> BoxFuture<Result<StageOutput, StageExecutorError>> {
        let files = self.0.clone();
        Box::pin(async move { Ok(StageOutput { files }) })
    }
}

/// An executor that fails before producing a file.
pub struct Failure(pub &'static str);

impl StageExecutor for Failure {
    fn execute(&self, _record: &StageRecord) -> BoxFuture<Result<StageOutput, StageExecutorError>> {
        let message = self.0.to_owned();
        Box::pin(async move { Err(StageExecutorError(message)) })
    }
}

/// An executor that cancels the stage before it returns.
pub struct CancelDuring {
    pub evidence: MemoryStageClient,
    pub stage_run_id: String,
}

impl StageExecutor for CancelDuring {
    fn execute(&self, _record: &StageRecord) -> BoxFuture<Result<StageOutput, StageExecutorError>> {
        let evidence = self.evidence.clone();
        let stage_run_id = self.stage_run_id.clone();
        Box::pin(async move {
            evidence
                .cancel(&profile(), stage_run_id)
                .await
                .map_err(|error| StageExecutorError(error.to_string()))?;
            Ok(StageOutput::one("results.json", b"late".to_vec()))
        })
    }
}

/// An executor that cancels the stage and returns a staged file.
///
/// The worker checks cancellation after `execute` and never reaches
/// `publish_artifact`; the file's directory guard must remove the private
/// directory when the output is dropped.
pub struct CancelStagedDuring {
    pub evidence: MemoryStageClient,
    pub stage_run_id: String,
    pub directory: PathBuf,
}

impl StageExecutor for CancelStagedDuring {
    fn execute(&self, _record: &StageRecord) -> BoxFuture<Result<StageOutput, StageExecutorError>> {
        let evidence = self.evidence.clone();
        let stage_run_id = self.stage_run_id.clone();
        let directory = self.directory.clone();
        Box::pin(async move {
            evidence
                .cancel(&profile(), stage_run_id)
                .await
                .map_err(|error| StageExecutorError(error.to_string()))?;
            std::fs::create_dir_all(&directory)
                .map_err(|error| StageExecutorError(error.to_string()))?;
            let path = directory.join("results.json");
            std::fs::write(&path, b"late")
                .map_err(|error| StageExecutorError(error.to_string()))?;
            let staging = Arc::new(StagedDirectory::new(directory));
            Ok(StageOutput {
                files: vec![StageFile::file(
                    "results.json",
                    path,
                    4,
                    Digest::sha256(b"late"),
                    staging,
                )],
            })
        })
    }
}

/// The dispatcher for one fake executor.
pub fn dispatch(executor: Arc<dyn StageExecutor>) -> StageDispatch {
    StageDispatch::uniform(executor)
}

/// A successful output.
pub fn output() -> StageOutput {
    StageOutput {
        files: vec![
            StageFile::bytes("summary.txt", b"summary".to_vec()),
            StageFile::bytes("results.json", b"{\"coverage\":1}".to_vec()),
        ],
    }
}

/// The artifact identity the success output derives.
pub fn expected_artifact() -> StageArtifact {
    let files = output()
        .files
        .into_iter()
        .map(|file| {
            let bytes = file.data().expect("stage file");
            ArtifactRef {
                name: file.name,
                bytes: bytes.len() as u64,
                sha256: Digest::sha256(&bytes),
            }
        })
        .collect();
    StageArtifact::from_files(files).expect("artifact")
}

/// An object store whose manifest put fails after the blobs were accepted.
#[derive(Clone)]
pub struct ManifestFails {
    pub inner: MemoryObjects,
}

impl ObjectStore for ManifestFails {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        if key.contains("/manifest") {
            return Box::pin(async {
                Err(StoreError(
                    "the worker was killed before publish".to_owned(),
                ))
            });
        }
        self.inner.put(key, bytes)
    }

    fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        self.inner.get(key)
    }

    fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
        self.inner.exists(key)
    }

    fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
        self.inner.delete(key)
    }
}

/// An object store that cancels the stage as the manifest is published.
#[derive(Clone)]
pub struct CancelOnManifest {
    pub inner: MemoryObjects,
    pub evidence: MemoryStageClient,
    pub stage_run_id: String,
}

impl ObjectStore for CancelOnManifest {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        let marker = StageManifest::term_key(
            &quantrule_api::StageRunId(
                Digest::parse(&self.stage_run_id).expect("the fixture stage id"),
            ),
            1,
        );
        if key == marker {
            let evidence = self.evidence.clone();
            let stage_run_id = self.stage_run_id.clone();
            let inner = self.inner.clone();
            let key = key.to_owned();
            return Box::pin(async move {
                let profile = ProfileId::parse("default").expect("profile");
                evidence
                    .cancel(&profile, stage_run_id)
                    .await
                    .map_err(|error| StoreError(error.to_string()))?;
                inner.put(&key, bytes).await
            });
        }
        self.inner.put(key, bytes)
    }

    fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        self.inner.get(key)
    }

    fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
        self.inner.exists(key)
    }

    fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
        self.inner.delete(key)
    }
}

/// An object store that steals the lease as the first attempt publishes.
///
/// The hook is the live second attempt: it claims term 2 and writes its own
/// term manifest before the stale first attempt records its result.
#[derive(Clone)]
pub struct StealOnManifest {
    pub inner: MemoryObjects,
    pub evidence: MemoryStageClient,
    pub stage_run_id: String,
}

impl ObjectStore for StealOnManifest {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        let id = quantrule_api::StageRunId(
            Digest::parse(&self.stage_run_id).expect("the fixture stage id"),
        );
        if key == StageManifest::term_key(&id, 1) {
            let evidence = self.evidence.clone();
            let stage_run_id = self.stage_run_id.clone();
            let inner = self.inner.clone();
            let key = key.to_owned();
            return Box::pin(async move {
                let StageClaimOutcome::Claimed(second) = evidence
                    .claim_stage(stage_run_id, "stage-worker-test".to_owned(), Some(1), false)
                    .await
                    .map_err(|error| StoreError(error.to_string()))?
                else {
                    return Err(StoreError(
                        "the live attempt did not claim term 2".to_owned(),
                    ));
                };
                inner
                    .put(
                        &StageManifest::term_key(&second.stage_run_id, second.lease_term),
                        b"the live term manifest".to_vec(),
                    )
                    .await?;
                inner.put(&key, bytes).await
            });
        }
        self.inner.put(key, bytes)
    }

    fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        self.inner.get(key)
    }

    fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
        self.inner.exists(key)
    }

    fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
        self.inner.delete(key)
    }
}

/// An evidence client whose stage completion answers one fixed HTTP status.
#[derive(Clone)]
pub struct ComputedStatus {
    pub inner: MemoryStageClient,
    pub status: u16,
}

impl StageClient for ComputedStatus {
    fn claim_stage(
        &self,
        stage_run_id: String,
        holder: String,
        continuation: Option<u64>,
        redelivered: bool,
    ) -> BoxFuture<Result<StageClaimOutcome, ClientError>> {
        self.inner
            .claim_stage(stage_run_id, holder, continuation, redelivered)
    }

    fn heartbeat_stage(
        &self,
        stage_run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<quantrule_service_api::StageHeartbeatOutcome, ClientError>> {
        self.inner.heartbeat_stage(stage_run_id, holder, term)
    }

    fn get_stage(
        &self,
        stage_run_id: String,
    ) -> BoxFuture<Result<Option<StageRecord>, ClientError>> {
        self.inner.get_stage(stage_run_id)
    }

    fn get_stage_by_artifact(
        &self,
        profile: ProfileId,
        kind: StageKind,
        artifact_id: Digest,
    ) -> BoxFuture<Result<Option<StageRecord>, ClientError>> {
        self.inner.get_stage_by_artifact(profile, kind, artifact_id)
    }

    fn stage_computed(
        &self,
        _stage_run_id: String,
        _lease_term: u64,
        _artifact: StageArtifact,
    ) -> BoxFuture<Result<StageRecord, ClientError>> {
        let status = self.status;
        Box::pin(async move {
            Err(ClientError::Status {
                service: Service::Evidence,
                status,
                message: format!("the evidence service answered {status}"),
            })
        })
    }

    fn stage_failed(
        &self,
        stage_run_id: String,
        lease_term: u64,
        error: String,
    ) -> BoxFuture<Result<StageRecord, ClientError>> {
        self.inner.stage_failed(stage_run_id, lease_term, error)
    }
}

/// The services whose stage completion answers one fixed HTTP status.
pub fn services_with_computed_status(fixture: &Fixture, status: u16) -> StageWorkerServices {
    StageWorkerServices {
        evidence: Arc::new(ComputedStatus {
            inner: fixture.evidence.clone(),
            status,
        }),
        objects: Arc::clone(&fixture.services.objects),
        queue: Arc::clone(&fixture.services.queue),
        holder: "stage-worker-test".to_owned(),
        image_digest: None,
    }
}

/// The services whose object store refuses the manifest.
pub fn services_with_manifest_failure(fixture: &Fixture) -> StageWorkerServices {
    StageWorkerServices {
        evidence: Arc::clone(&fixture.services.evidence),
        objects: Arc::new(ManifestFails {
            inner: fixture.objects.clone(),
        }),
        queue: Arc::clone(&fixture.services.queue),
        holder: "stage-worker-test".to_owned(),
        image_digest: None,
    }
}

/// The services whose object store cancels the stage at manifest publish.
pub fn services_with_cancel_on_manifest(fixture: &Fixture) -> StageWorkerServices {
    StageWorkerServices {
        evidence: Arc::clone(&fixture.services.evidence),
        objects: Arc::new(CancelOnManifest {
            inner: fixture.objects.clone(),
            evidence: fixture.evidence.clone(),
            stage_run_id: fixture.stage_run_id.clone(),
        }),
        queue: Arc::clone(&fixture.services.queue),
        holder: "stage-worker-test".to_owned(),
        image_digest: None,
    }
}

/// The services whose object store steals the lease at the manifest publish.
pub fn services_with_steal_on_manifest(fixture: &Fixture) -> StageWorkerServices {
    StageWorkerServices {
        evidence: Arc::clone(&fixture.services.evidence),
        objects: Arc::new(StealOnManifest {
            inner: fixture.objects.clone(),
            evidence: fixture.evidence.clone(),
            stage_run_id: fixture.stage_run_id.clone(),
        }),
        queue: Arc::clone(&fixture.services.queue),
        holder: "stage-worker-test".to_owned(),
        image_digest: None,
    }
}

pub fn manifest_key(record: &StageRecord) -> String {
    StageManifest::term_key(&record.stage_run_id, record.lease_term)
}
