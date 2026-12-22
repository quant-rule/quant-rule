//! In-memory fakes used by the backtest worker tests.

use std::sync::{Arc, Mutex};

use quantrule_api::{ArtifactRef, Digest, ProfileId, RunState};
use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, Queue, QueueError, StoreError};
use quantrule_runtime::client::{
    ClientError, DataClient, EvidenceClient, MemoryDataClient, MemoryEvidence, ModelClient, Service,
};
use quantrule_service_api::{DatasetObject, ModelBundleManifest, RunRecord};

use super::common;

type Messages = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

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

/// An object store that refuses the whole-file `get` and exposes only the
/// streaming methods a stage executor is allowed to use.
#[derive(Clone)]
pub struct NoGetObjects {
    inner: common::MemoryObjects,
}

impl NoGetObjects {
    /// Wrap one in-memory store.
    #[must_use]
    pub fn new(inner: &common::MemoryObjects) -> Self {
        Self {
            inner: inner.clone(),
        }
    }
}

impl ObjectStore for NoGetObjects {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        self.inner.put(key, bytes)
    }

    fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        // The stage manifest and the catalogued dataset are control-plane
        // documents; only a stage bundle artifact is forbidden from the
        // whole-file path.
        if (key.contains("manifest") && key.ends_with(".json")) || key.starts_with("datasets/") {
            return self.inner.get(key);
        }
        panic!("the stage executor must not read a whole artifact")
    }

    fn hash(&self, key: &str) -> BoxFuture<Result<(u64, Digest), StoreError>> {
        let key = key.to_owned();
        let bytes = match self.inner.read(&key) {
            Some(bytes) => bytes,
            None => return Box::pin(async move { Err(StoreError::missing(&key)) }),
        };
        Box::pin(async move { Ok((bytes.len() as u64, Digest::sha256(&bytes))) })
    }

    fn get_file(
        &self,
        key: &str,
        path: &std::path::Path,
    ) -> BoxFuture<Result<(u64, Digest), StoreError>> {
        let key = key.to_owned();
        let bytes = match self.inner.read(&key) {
            Some(bytes) => bytes,
            None => return Box::pin(async move { Err(StoreError::missing(&key)) }),
        };
        let path = path.to_owned();
        Box::pin(async move {
            std::fs::write(&path, &bytes).map_err(|error| StoreError(error.to_string()))?;
            Ok((bytes.len() as u64, Digest::sha256(&bytes)))
        })
    }

    fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
        self.inner.exists(key)
    }

    fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
        self.inner.delete(key)
    }
}

#[derive(Clone)]
pub struct PutFails {
    pub(super) inner: common::MemoryObjects,
}

impl ObjectStore for PutFails {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, _key: &str, _bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        Box::pin(async { Err(StoreError("the artifact store is full".to_owned())) })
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

#[derive(Clone)]
pub struct ManifestFails {
    pub(super) inner: common::MemoryObjects,
}

impl ObjectStore for ManifestFails {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        if key
            .rsplit('/')
            .next()
            .is_some_and(|name| name.starts_with("manifest") && name.ends_with(".json"))
        {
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

#[derive(Clone)]
pub struct StopAfter {
    pub(super) inner: common::MemoryObjects,
    pub(super) allowed: usize,
    pub(super) puts: Arc<Mutex<usize>>,
}

impl ObjectStore for StopAfter {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        let inner = self.inner.clone();
        let puts = Arc::clone(&self.puts);
        let allowed = self.allowed;
        let key = key.to_owned();
        Box::pin(async move {
            let accepted = {
                let mut count = puts
                    .lock()
                    .map_err(|_| StoreError("the counter lock is poisoned".to_owned()))?;
                if *count < allowed {
                    *count += 1;
                    true
                } else {
                    false
                }
            };
            if !accepted {
                return Err(StoreError("the worker was stopped".to_owned()));
            }
            inner.put(&key, bytes).await
        })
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
#[derive(Clone)]
pub struct FailingData {
    pub inner: MemoryDataClient,
    pub fail_config: bool,
    pub fail_dataset: bool,
}

impl DataClient for FailingData {
    fn config_bundle(
        &self,
        profile: ProfileId,
        config_id: String,
    ) -> BoxFuture<Result<Option<quantrule_service_api::ConfigBundle>, ClientError>> {
        if self.fail_config {
            return Box::pin(async {
                Err(ClientError::Unreachable {
                    service: Service::Data,
                    message: "data is down".to_owned(),
                })
            });
        }
        self.inner.config_bundle(profile, config_id)
    }

    fn dataset_object(
        &self,
        profile: ProfileId,
        data_version: String,
    ) -> BoxFuture<Result<Option<DatasetObject>, ClientError>> {
        if self.fail_dataset {
            return Box::pin(async {
                Err(ClientError::Unreachable {
                    service: Service::Data,
                    message: "data is down".to_owned(),
                })
            });
        }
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
        pack_id: quantrule_api::Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>> {
        self.inner.pack_bytes(profile, pack_id)
    }

    fn signal_bytes(
        &self,
        profile: ProfileId,
        artifact_id: quantrule_api::Digest,
    ) -> BoxFuture<Result<Option<Vec<u8>>, ClientError>> {
        self.inner.signal_bytes(profile, artifact_id)
    }

    fn dataset_count(&self, profile: ProfileId) -> BoxFuture<Result<u64, ClientError>> {
        self.inner.dataset_count(profile)
    }

    fn register_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: quantrule_api::Digest,
        reference_id: String,
        kind: quantrule_api::DatasetReferenceKind,
    ) -> BoxFuture<Result<quantrule_api::DatasetReferenceCount, ClientError>> {
        self.inner
            .register_dataset_reference(profile, data_version, reference_id, kind)
    }

    fn release_dataset_reference(
        &self,
        profile: ProfileId,
        data_version: quantrule_api::Digest,
        reference_id: String,
    ) -> BoxFuture<Result<quantrule_api::DatasetReferenceCount, ClientError>> {
        self.inner
            .release_dataset_reference(profile, data_version, reference_id)
    }

    fn add_artifact_reference(
        &self,
        profile: ProfileId,
        kind: quantrule_api::ArtifactKind,
        artifact_id: quantrule_api::Digest,
        reference_id: String,
        reference_kind: quantrule_api::ArtifactReferenceKind,
    ) -> BoxFuture<Result<quantrule_api::ArtifactReferenceCount, ClientError>> {
        self.inner
            .add_artifact_reference(profile, kind, artifact_id, reference_id, reference_kind)
    }

    fn release_artifact_reference(
        &self,
        profile: ProfileId,
        kind: quantrule_api::ArtifactKind,
        artifact_id: quantrule_api::Digest,
        reference_id: String,
    ) -> BoxFuture<Result<quantrule_api::ArtifactReferenceCount, ClientError>> {
        self.inner
            .release_artifact_reference(profile, kind, artifact_id, reference_id)
    }
}

/// A model client that answers one fixed transport or status error.
#[derive(Clone)]
pub struct FailingModel {
    pub error: ClientError,
}

/// A model client that returns one fixed manifest for any request.
#[derive(Clone)]
pub struct FixedModel {
    pub manifest: ModelBundleManifest,
}

impl ModelClient for FixedModel {
    fn bundle_for_model(
        &self,
        _profile: ProfileId,
        _data_version: Digest,
        _config_id: String,
        _model_id: Option<String>,
    ) -> BoxFuture<Result<ModelBundleManifest, ClientError>> {
        let manifest = self.manifest.clone();
        Box::pin(async move { Ok(manifest) })
    }
}

impl ModelClient for FailingModel {
    fn bundle_for_model(
        &self,
        _profile: ProfileId,
        _data_version: Digest,
        _config_id: String,
        _model_id: Option<String>,
    ) -> BoxFuture<Result<ModelBundleManifest, ClientError>> {
        let error = self.error.clone();
        Box::pin(async move { Err(error) })
    }
}

/// An evidence client whose chosen call is down.
#[derive(Clone)]
pub struct EvidenceDown {
    pub inner: MemoryEvidence,
    pub fail_claim: bool,
    pub fail_computed: bool,
}

impl EvidenceClient for EvidenceDown {
    fn claim(
        &self,
        run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<quantrule_service_api::RunClaimOutcome, ClientError>> {
        if self.fail_claim {
            return Box::pin(async {
                Err(ClientError::Unreachable {
                    service: Service::Evidence,
                    message: "evidence is down".to_owned(),
                })
            });
        }
        self.inner.claim(run_id, holder, continuation)
    }

    fn heartbeat(
        &self,
        run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.heartbeat(run_id, holder, term)
    }

    fn get_run(&self, run_id: String) -> BoxFuture<Result<Option<RunRecord>, ClientError>> {
        self.inner.get_run(run_id)
    }

    fn computed(
        &self,
        run_id: String,
        term: u64,
        digest: Digest,
        artifacts: Vec<ArtifactRef>,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> BoxFuture<Result<RunRecord, ClientError>> {
        if self.fail_computed {
            return Box::pin(async {
                Err(ClientError::Unreachable {
                    service: Service::Evidence,
                    message: "evidence is down".to_owned(),
                })
            });
        }
        self.inner.computed(run_id, term, digest, artifacts, stages)
    }

    fn failed(
        &self,
        run_id: String,
        term: u64,
        error: String,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.failed(run_id, term, error, stages)
    }

    fn add_stage_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
        kind: quantrule_service_api::StageArtifactReferenceKind,
    ) -> BoxFuture<Result<quantrule_service_api::StageArtifactReferenceCount, ClientError>> {
        self.inner
            .add_stage_artifact_reference(profile, artifact_id, reference_id, kind)
    }

    fn release_stage_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<quantrule_service_api::StageArtifactReferenceCount, ClientError>> {
        self.inner
            .release_stage_artifact_reference(profile, artifact_id, reference_id)
    }
}

/// An evidence client that reports a cancellation on the Nth status check.
#[derive(Clone)]
pub struct BoundaryEvidence {
    pub inner: MemoryEvidence,
    pub cancel_on: usize,
    pub checks: Arc<Mutex<usize>>,
}

impl EvidenceClient for BoundaryEvidence {
    fn claim(
        &self,
        run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<quantrule_service_api::RunClaimOutcome, ClientError>> {
        self.inner.claim(run_id, holder, continuation)
    }

    fn heartbeat(
        &self,
        run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.heartbeat(run_id, holder, term)
    }

    fn get_run(&self, run_id: String) -> BoxFuture<Result<Option<RunRecord>, ClientError>> {
        let inner = self.inner.clone();
        let checks = Arc::clone(&self.checks);
        let cancel_on = self.cancel_on;
        Box::pin(async move {
            let count = {
                let mut checks = checks.lock().expect("the check counter");
                *checks += 1;
                *checks
            };
            let Some(mut record) = inner.get_run(run_id).await? else {
                return Ok(None);
            };
            if count == cancel_on {
                record.status = RunState::Cancelled;
            }
            Ok(Some(record))
        })
    }

    fn computed(
        &self,
        run_id: String,
        term: u64,
        digest: Digest,
        artifacts: Vec<ArtifactRef>,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.computed(run_id, term, digest, artifacts, stages)
    }

    fn failed(
        &self,
        run_id: String,
        term: u64,
        error: String,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.failed(run_id, term, error, stages)
    }

    fn add_stage_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
        kind: quantrule_service_api::StageArtifactReferenceKind,
    ) -> BoxFuture<Result<quantrule_service_api::StageArtifactReferenceCount, ClientError>> {
        self.inner
            .add_stage_artifact_reference(profile, artifact_id, reference_id, kind)
    }

    fn release_stage_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
    ) -> BoxFuture<Result<quantrule_service_api::StageArtifactReferenceCount, ClientError>> {
        self.inner
            .release_stage_artifact_reference(profile, artifact_id, reference_id)
    }
}
