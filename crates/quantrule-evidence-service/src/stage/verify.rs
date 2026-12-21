//! Verify and record a computed stage artifact.
//!
//! The stage worker writes every blob, then the manifest, then asks evidence to
//! record the result. Evidence reads the manifest back, checks it against the
//! stage row and the artifact the worker reported, and verifies every blob
//! before it marks the stage succeeded. A manifest is the visible edge of the
//! bundle: a vanished or mismatched manifest leaves the stage running, and a
//! repeated request is idempotent because only a running stage can finish.
//!
//! The module never names a run. A stage bundle has its own `stages/` object
//! namespace and its own schema.

use quantrule_api::{StageArtifact, StageState};
use quantrule_runtime::adapters::{ObjectStore, StoreError};
use quantrule_service_api::StageManifest;

use crate::stage::{StageRecord, StageStore, StageStoreError};

/// Why a stage artifact could not be accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageVerifyError {
    /// The stage row does not exist.
    Missing(String),
    /// The manifest is absent or cannot be decoded.
    Manifest(String),
    /// The manifest disagrees with the stage row or the reported artifact.
    Mismatch(String),
    /// A blob is absent or changed.
    Artifact(String),
    /// The stage store refused a statement.
    Store(String),
    /// The object store failed transiently; a retry may succeed.
    ObjectStore(String),
}

impl std::fmt::Display for StageVerifyError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(message)
            | Self::Manifest(message)
            | Self::Mismatch(message)
            | Self::Artifact(message)
            | Self::Store(message)
            | Self::ObjectStore(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for StageVerifyError {}

/// Verify a stage artifact and finish the stage.
///
/// # Errors
///
/// Returns [`StageVerifyError`] when the stage is missing, the manifest does not
/// match, a blob is absent or changed, or a store fails. A stage that is
/// already terminal is returned unchanged; completion is idempotent.
pub async fn record_computed(
    stages: &dyn StageStore,
    objects: &dyn ObjectStore,
    stage_run_id: &str,
    lease_term: u64,
    artifact: StageArtifact,
) -> Result<StageRecord, StageVerifyError> {
    let record = stages
        .get_any(stage_run_id.to_owned())
        .await
        .map_err(store_error)?
        .ok_or_else(|| StageVerifyError::Missing(format!("stage {stage_run_id} is unknown")))?;
    if record.state != StageState::Running || record.lease_term != lease_term {
        return Ok(record);
    }
    let manifest = read_manifest(objects, &record).await?;
    verify_manifest(&record, &artifact, &manifest)?;
    for file in &manifest.artifacts {
        let key = StageManifest::blob_key(&file.sha256);
        // A full-year stage bundle is several gigabytes. Read the object in
        // chunks and hash it, so evidence verifies the bytes without holding
        // the whole bundle in its heap.
        let (bytes, digest) = objects.hash(&key).await.map_err(|error| {
            if error.is_missing() {
                StageVerifyError::Artifact(format!(
                    "stage artifact {} is missing: {error}",
                    file.name
                ))
            } else {
                StageVerifyError::ObjectStore(format!(
                    "stage artifact {} could not be read: {error}",
                    file.name
                ))
            }
        })?;
        if bytes != file.bytes || digest != file.sha256 {
            return Err(StageVerifyError::Artifact(format!(
                "stage artifact {} does not match its hash",
                file.name
            )));
        }
    }
    stages
        .complete(stage_run_id.to_owned(), lease_term, artifact)
        .await
        .map_err(store_error)
}

async fn read_manifest(
    objects: &dyn ObjectStore,
    record: &StageRecord,
) -> Result<StageManifest, StageVerifyError> {
    let term_key = StageManifest::term_key(&record.stage_run_id, record.lease_term);
    let bytes = match objects.get(&term_key).await {
        Ok(bytes) => bytes,
        Err(error) if error.is_missing() => {
            // A stage computed before the key was term-scoped still has the
            // legacy shared key. Only a missing term key falls back; a
            // transient store failure must retry, not read the wrong attempt.
            match objects.get(&StageManifest::key(&record.stage_run_id)).await {
                Ok(bytes) => bytes,
                Err(fallback) if fallback.is_missing() => {
                    return Err(StageVerifyError::Manifest(format!(
                        "stage {} has no manifest: {fallback}",
                        record.stage_run_id
                    )));
                }
                Err(fallback) => {
                    return Err(StageVerifyError::ObjectStore(format!(
                        "stage {} manifest could not be read: {fallback}",
                        record.stage_run_id
                    )));
                }
            }
        }
        Err(error) => {
            return Err(StageVerifyError::ObjectStore(format!(
                "stage {} manifest could not be read: {error}",
                record.stage_run_id
            )));
        }
    };
    StageManifest::from_bytes(&bytes).map_err(|error| StageVerifyError::Manifest(error.to_string()))
}

fn verify_manifest(
    record: &StageRecord,
    artifact: &StageArtifact,
    manifest: &StageManifest,
) -> Result<(), StageVerifyError> {
    if manifest.stage_run_id != record.stage_run_id {
        return Err(StageVerifyError::Mismatch(
            "the stage manifest belongs to another stage".to_owned(),
        ));
    }
    if manifest.kind != record.kind {
        return Err(StageVerifyError::Mismatch(
            "the stage manifest names another kind".to_owned(),
        ));
    }
    if manifest.input != record.input
        || manifest.config_id != record.config_id
        || manifest.config_hash != record.provenance.config_hash
    {
        return Err(StageVerifyError::Mismatch(
            "the stage manifest disagrees with the stage row".to_owned(),
        ));
    }
    if !artifact.is_consistent() {
        return Err(StageVerifyError::Mismatch(
            "the stage artifact id does not match its files".to_owned(),
        ));
    }
    if manifest.computed_digest() != artifact.artifact_id || manifest.artifacts != artifact.files {
        return Err(StageVerifyError::Mismatch(
            "the stage manifest disagrees with the reported artifact".to_owned(),
        ));
    }
    Ok(())
}

fn store_error(error: StageStoreError) -> StageVerifyError {
    StageVerifyError::Store(error.to_string())
}

impl From<StoreError> for StageVerifyError {
    fn from(error: StoreError) -> Self {
        Self::ObjectStore(error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_api::{ArtifactRef, Digest, ProfileId, StageInput, StageKind, StageProvenance};
    use quantrule_runtime::adapters::memory::MemoryObjects;
    use quantrule_service_api::NewStageRun;

    use crate::stage::MemoryStages;

    fn profile() -> ProfileId {
        ProfileId::parse("default").expect("profile")
    }

    fn run() -> NewStageRun {
        let data_version = Digest::sha256(b"data");
        NewStageRun::new(
            StageKind::Model,
            "cfg-1".to_owned(),
            StageInput::DataVersion {
                data_version: data_version.clone(),
            },
            StageProvenance {
                data_version,
                config_hash: Digest::sha256(b"config"),
                model_version: "model:price-core@2026-12-12".to_owned(),
                image_digest: Digest::sha256(b"image"),
            },
            "default".to_owned(),
            "2026-11-17T00:00:00Z".to_owned(),
        )
    }

    fn artifact() -> (StageArtifact, Vec<u8>) {
        let bytes = b"{\"coverage\":1}".to_vec();
        let file = ArtifactRef {
            name: "results.json".to_owned(),
            bytes: bytes.len() as u64,
            sha256: Digest::sha256(&bytes),
        };
        (
            StageArtifact::from_files(vec![file]).expect("artifact"),
            bytes,
        )
    }

    async fn running_stage() -> (MemoryStages, MemoryObjects, StageRecord, StageArtifact) {
        let stages = MemoryStages::default();
        let run = run();
        let id = run.stage_run_id.to_string();
        stages.create(profile(), run).await.expect("create");
        let record = match stages
            .claim(id, "verify-worker".to_owned(), None)
            .await
            .expect("claim")
        {
            quantrule_service_api::StageClaimOutcome::Claimed(record) => record,
            other => panic!("the stage was not claimed: {other:?}"),
        };
        let (artifact, bytes) = artifact();
        let objects = MemoryObjects::default();
        let manifest = StageManifest::new(
            record.stage_run_id.clone(),
            record.kind,
            record.config_id.clone(),
            &record.provenance,
            record.input.clone(),
            artifact.files.clone(),
        )
        .expect("manifest");
        objects
            .put(&StageManifest::blob_key(&artifact.files[0].sha256), bytes)
            .await
            .expect("blob");
        objects
            .put(
                &StageManifest::term_key(&record.stage_run_id, record.lease_term),
                manifest.to_bytes().expect("bytes"),
            )
            .await
            .expect("manifest");
        (stages, objects, record, artifact)
    }

    #[tokio::test]
    async fn a_verified_artifact_finishes_the_stage() {
        let (stages, objects, record, artifact) = running_stage().await;
        let done = record_computed(
            &stages,
            &objects,
            &record.stage_run_id.to_string(),
            record.lease_term,
            artifact,
        )
        .await
        .expect("computed");
        assert_eq!(done.state, StageState::Succeeded);
        assert!(done.artifact.is_some());
    }

    #[tokio::test]
    async fn a_legacy_shared_manifest_is_still_read() {
        let (stages, objects, record, artifact) = running_stage().await;
        let term_key = StageManifest::term_key(&record.stage_run_id, record.lease_term);
        let bytes = objects.get(&term_key).await.expect("the term manifest");
        objects
            .put(&StageManifest::key(&record.stage_run_id), bytes)
            .await
            .expect("the legacy manifest");
        objects.remove(&term_key);
        let done = record_computed(
            &stages,
            &objects,
            &record.stage_run_id.to_string(),
            record.lease_term,
            artifact,
        )
        .await
        .expect("the legacy manifest is a compatibility fallback");
        assert_eq!(done.state, StageState::Succeeded);
    }

    #[tokio::test]
    async fn a_missing_manifest_is_refused() {
        let (stages, objects, record, artifact) = running_stage().await;
        objects.remove(&StageManifest::term_key(
            &record.stage_run_id,
            record.lease_term,
        ));
        let error = record_computed(
            &stages,
            &objects,
            &record.stage_run_id.to_string(),
            record.lease_term,
            artifact,
        )
        .await
        .expect_err("no manifest");
        assert!(matches!(error, StageVerifyError::Manifest(_)), "{error}");
        let record = stages
            .get_any(record.stage_run_id.to_string())
            .await
            .expect("get")
            .expect("record");
        assert_eq!(record.state, StageState::Running);
    }

    #[tokio::test]
    async fn a_changed_blob_is_refused() {
        let (stages, objects, record, artifact) = running_stage().await;
        let key = StageManifest::blob_key(&artifact.files[0].sha256);
        objects
            .put(&key, b"changed".to_vec())
            .await
            .expect("overwrite");
        let error = record_computed(
            &stages,
            &objects,
            &record.stage_run_id.to_string(),
            record.lease_term,
            artifact,
        )
        .await
        .expect_err("changed blob");
        assert!(matches!(error, StageVerifyError::Artifact(_)), "{error}");
    }

    struct FlakyObjects {
        inner: MemoryObjects,
        fail_get: bool,
        fail_hash: bool,
    }

    impl quantrule_runtime::adapters::ObjectStore for FlakyObjects {
        fn backend(&self) -> quantrule_runtime::adapters::Backend {
            quantrule_runtime::adapters::Backend::Filesystem
        }

        fn put(
            &self,
            key: &str,
            bytes: Vec<u8>,
        ) -> quantrule_runtime::adapters::BoxFuture<
            Result<(), quantrule_runtime::adapters::StoreError>,
        > {
            self.inner.put(key, bytes)
        }

        fn get(
            &self,
            key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<
            Result<Vec<u8>, quantrule_runtime::adapters::StoreError>,
        > {
            if self.fail_get {
                return Box::pin(async {
                    Err(quantrule_runtime::adapters::StoreError(
                        "object store unavailable".to_owned(),
                    ))
                });
            }
            self.inner.get(key)
        }

        fn hash(
            &self,
            key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<
            Result<(u64, Digest), quantrule_runtime::adapters::StoreError>,
        > {
            if self.fail_hash {
                return Box::pin(async {
                    Err(quantrule_runtime::adapters::StoreError(
                        "object store unavailable".to_owned(),
                    ))
                });
            }
            self.inner.hash(key)
        }

        fn exists(
            &self,
            key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<
            Result<bool, quantrule_runtime::adapters::StoreError>,
        > {
            self.inner.exists(key)
        }

        fn delete(
            &self,
            key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<
            Result<(), quantrule_runtime::adapters::StoreError>,
        > {
            self.inner.delete(key)
        }
    }

    #[tokio::test]
    async fn a_transient_manifest_read_failure_is_retryable() {
        let (stages, objects, record, artifact) = running_stage().await;
        let flaky = FlakyObjects {
            inner: objects,
            fail_get: true,
            fail_hash: false,
        };
        let error = record_computed(
            &stages,
            &flaky,
            &record.stage_run_id.to_string(),
            record.lease_term,
            artifact,
        )
        .await
        .expect_err("transient read");
        assert!(matches!(error, StageVerifyError::ObjectStore(_)), "{error}");
        let record = stages
            .get_any(record.stage_run_id.to_string())
            .await
            .expect("get")
            .expect("record");
        assert_eq!(record.state, StageState::Running);
    }

    #[tokio::test]
    async fn a_transient_blob_hash_failure_is_retryable() {
        let (stages, objects, record, artifact) = running_stage().await;
        let flaky = FlakyObjects {
            inner: objects,
            fail_get: false,
            fail_hash: true,
        };
        let error = record_computed(
            &stages,
            &flaky,
            &record.stage_run_id.to_string(),
            record.lease_term,
            artifact,
        )
        .await
        .expect_err("transient hash");
        assert!(matches!(error, StageVerifyError::ObjectStore(_)), "{error}");
        let record = stages
            .get_any(record.stage_run_id.to_string())
            .await
            .expect("get")
            .expect("record");
        assert_eq!(record.state, StageState::Running);
    }

    #[tokio::test]
    async fn a_terminal_stage_is_returned_unchanged() {
        let (stages, objects, record, artifact) = running_stage().await;
        stages
            .cancel(profile(), record.stage_run_id.to_string())
            .await
            .expect("cancel");
        let returned = record_computed(
            &stages,
            &objects,
            &record.stage_run_id.to_string(),
            record.lease_term,
            artifact,
        )
        .await
        .expect("terminal");
        assert_eq!(returned.state, StageState::Cancelled);
    }
}
