//! The model stage executor.
//!
//! A model stage publishes the model bundle the model service already computes
//! and stores. It never recomputes a reading: it asks the model client for the
//! content-addressed bundle manifest, verifies the manifest against the stage
//! record, loads every referenced object with its byte count and SHA-256
//! checked, and returns the exact bytes. The worker copies those bytes into the
//! diagnostic stage namespace, so a stage model artifact is byte-identical to
//! the coupled model bundle.
//!
//! The executor is diagnostic only. It writes no run row, canonical digest, or
//! strategy, execution, or portfolio artifact.

use std::sync::Arc;

use quantrule_api::{ProfileId, StageKind};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::client::{ClientError, ModelClient};
use quantrule_runtime::temp::private_directory;
use quantrule_service_api::{MODEL_BUNDLE_SCHEMA, ModelBundleManifest, StageRecord};

use crate::stage::executor::{
    StageExecutor, StageExecutorError, StageFile, StageOutput, StagedDirectory,
};

/// The model stage executor.
pub struct ModelStageExecutor {
    model: Arc<dyn ModelClient>,
    objects: Arc<dyn ObjectStore>,
}

impl ModelStageExecutor {
    /// Build the executor over the model client and object store.
    #[must_use]
    pub fn new(model: Arc<dyn ModelClient>, objects: Arc<dyn ObjectStore>) -> Self {
        Self { model, objects }
    }
}

impl std::fmt::Debug for ModelStageExecutor {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ModelStageExecutor")
            .finish_non_exhaustive()
    }
}

impl StageExecutor for ModelStageExecutor {
    fn execute(&self, record: &StageRecord) -> BoxFuture<Result<StageOutput, StageExecutorError>> {
        let model = Arc::clone(&self.model);
        let objects = Arc::clone(&self.objects);
        let record = record.clone();
        Box::pin(async move { execute(&model, &objects, &record).await })
    }
}

async fn execute(
    model: &Arc<dyn ModelClient>,
    objects: &Arc<dyn ObjectStore>,
    record: &StageRecord,
) -> Result<StageOutput, StageExecutorError> {
    if record.kind != StageKind::Model {
        return Err(StageExecutorError(format!(
            "the model executor cannot run a {} stage",
            record.kind.as_str()
        )));
    }
    let data_version = record
        .input
        .data_version()
        .cloned()
        .ok_or_else(|| StageExecutorError("a model stage needs a dataset input".to_owned()))?;
    let profile = ProfileId::parse(&record.owner).map_err(|error| {
        StageExecutorError(format!("the stage owner is not a profile: {error}"))
    })?;
    let manifest = model
        .bundle(profile, data_version, record.config_id.clone())
        .await
        .map_err(client_error)?;
    verify_manifest(record, &manifest)?;
    let files = load_artifacts(objects, &manifest, record).await?;
    Ok(StageOutput { files })
}

/// Verify the model bundle belongs to this stage and carries a valid set.
fn verify_manifest(
    record: &StageRecord,
    manifest: &ModelBundleManifest,
) -> Result<(), StageExecutorError> {
    if manifest.schema != MODEL_BUNDLE_SCHEMA {
        return Err(StageExecutorError(format!(
            "the model bundle schema is {}, not {MODEL_BUNDLE_SCHEMA}",
            manifest.schema
        )));
    }
    if manifest.data_version != *record.input.digest() {
        return Err(StageExecutorError(
            "the model bundle belongs to another dataset".to_owned(),
        ));
    }
    if manifest.data_version != record.provenance.data_version {
        return Err(StageExecutorError(
            "the model bundle disagrees with the stage provenance".to_owned(),
        ));
    }
    if manifest.config_id != record.config_id {
        return Err(StageExecutorError(
            "the model bundle belongs to another config".to_owned(),
        ));
    }
    if manifest.config_hash != record.provenance.config_hash {
        return Err(StageExecutorError(
            "the model bundle names a different config hash".to_owned(),
        ));
    }
    if manifest.model_version != record.provenance.model_version {
        return Err(StageExecutorError(
            "the model bundle names another model version".to_owned(),
        ));
    }
    if manifest.artifacts.is_empty() {
        return Err(StageExecutorError(
            "the model bundle carries no artifacts".to_owned(),
        ));
    }
    if manifest
        .artifacts
        .windows(2)
        .any(|pair| pair[0].name >= pair[1].name)
    {
        return Err(StageExecutorError(
            "the model bundle artifacts are not sorted by name".to_owned(),
        ));
    }
    if !manifest.manifest_key.ends_with("/manifest.json") {
        return Err(StageExecutorError(
            "the model bundle manifest key is not a bundle manifest".to_owned(),
        ));
    }
    Ok(())
}

/// Stream every artifact under the manifest prefix into a private staging
/// directory and verify its byte count and SHA-256.
///
/// The model bundle can be several gigabytes at the documented cap. Keeping one
/// file on disk at a time bounds the stage worker's heap; the worker uploads
/// each path with `put_file` and removes the staging directory afterwards.
async fn load_artifacts(
    objects: &Arc<dyn ObjectStore>,
    manifest: &ModelBundleManifest,
    record: &StageRecord,
) -> Result<Vec<StageFile>, StageExecutorError> {
    let prefix = manifest
        .manifest_key
        .strip_suffix("/manifest.json")
        .ok_or_else(|| {
            StageExecutorError("the model bundle manifest key is not a bundle manifest".to_owned())
        })?;
    let directory = private_directory(
        &std::env::temp_dir(),
        &format!("quantrule-stage-model-{}", record.stage_run_id.0.as_hex()),
    )
    .map_err(|error| {
        StageExecutorError(format!(
            "cannot create the stage staging directory: {error}"
        ))
    })?;
    // The guard owns the directory from the first byte; every early return,
    // executor error, worker cancellation, or lease loss removes it.
    let staging = Arc::new(StagedDirectory::new(directory.clone()));
    let mut files = Vec::with_capacity(manifest.artifacts.len());
    for (index, artifact) in manifest.artifacts.iter().enumerate() {
        let key = if prefix.is_empty() {
            artifact.name.clone()
        } else {
            format!("{prefix}/{}", artifact.name)
        };
        let path = directory.join(format!("{index:02}"));
        let (bytes, sha256) = objects.get_file(&key, &path).await.map_err(|error| {
            StageExecutorError(format!(
                "the model artifact {} is missing: {error}",
                artifact.name
            ))
        })?;
        if bytes != artifact.bytes || sha256 != artifact.sha256 {
            let _ = std::fs::remove_dir_all(&directory);
            return Err(StageExecutorError(format!(
                "the model artifact {} does not match its manifest",
                artifact.name
            )));
        }
        files.push(StageFile::file(
            artifact.name.clone(),
            path,
            bytes,
            sha256,
            Arc::clone(&staging),
        ));
    }
    files.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(files)
}

fn client_error(error: ClientError) -> StageExecutorError {
    StageExecutorError(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::executor::StageFileContent;
    use quantrule_api::{ArtifactRef, Digest, StageInput, StageProvenance, StageState};
    use quantrule_runtime::adapters::memory::MemoryObjects;
    use quantrule_runtime::client::MemoryModel;

    fn profile() -> ProfileId {
        ProfileId::parse("default").expect("profile")
    }

    fn record(seed: &[u8]) -> StageRecord {
        let data_version = Digest::sha256(seed);
        let run = quantrule_service_api::NewStageRun::new(
            StageKind::Model,
            "cfg_1".to_owned(),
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
        );
        let mut record = StageRecord::queued(&run);
        record.state = StageState::Running;
        record.attempts = 1;
        record
    }

    fn manifest(record: &StageRecord, files: &[(&str, &[u8])]) -> ModelBundleManifest {
        ModelBundleManifest {
            schema: MODEL_BUNDLE_SCHEMA.to_owned(),
            data_version: record.provenance.data_version.clone(),
            config_id: record.config_id.clone(),
            config_hash: record.provenance.config_hash.clone(),
            model_version: "model:price-core@2026-12-12".to_owned(),
            ladder: vec!["1m".to_owned()],
            manifest_key: format!("model/{}/manifest.json", record.stage_run_id),
            artifacts: files
                .iter()
                .map(|(name, bytes)| ArtifactRef {
                    name: (*name).to_owned(),
                    bytes: bytes.len() as u64,
                    sha256: Digest::sha256(bytes),
                })
                .collect(),
        }
    }

    async fn fixture(
        seed: &[u8],
    ) -> (StageRecord, MemoryModel, MemoryObjects, ModelBundleManifest) {
        let record = record(seed);
        let files = [
            ("readings.csv", b"1\n".as_slice()),
            ("report.json", b"{}".as_slice()),
        ];
        let manifest = manifest(&record, &files);
        let model = MemoryModel::new();
        model.add_bundle(&profile(), manifest.clone());
        let objects = MemoryObjects::default();
        for (name, bytes) in files {
            objects
                .put(
                    &format!(
                        "{}/{}",
                        manifest
                            .manifest_key
                            .strip_suffix("/manifest.json")
                            .expect("prefix"),
                        name
                    ),
                    bytes.to_vec(),
                )
                .await
                .expect("artifact");
        }
        (record, model, objects, manifest)
    }

    fn staged_bytes(file: &StageFile) -> Vec<u8> {
        match &file.content {
            StageFileContent::Bytes(bytes) => bytes.clone(),
            StageFileContent::File { path, .. } => std::fs::read(path).expect("staged file"),
        }
    }

    fn cleanup(output: &StageOutput) {
        for file in &output.files {
            if let StageFileContent::File { path, .. } = &file.content {
                let _ = std::fs::remove_file(path);
                if let Some(parent) = path.parent() {
                    let _ = std::fs::remove_dir(parent);
                }
            }
        }
    }

    fn staging_directories(record: &StageRecord) -> Vec<std::path::PathBuf> {
        let prefix = format!("quantrule-stage-model-{}-", record.stage_run_id.0.as_hex());
        std::fs::read_dir(std::env::temp_dir())
            .expect("the temp directory is readable")
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| {
                path.file_name()
                    .and_then(std::ffi::OsStr::to_str)
                    .is_some_and(|name| name.starts_with(&prefix))
            })
            .collect()
    }

    #[tokio::test]
    async fn a_failed_download_leaves_no_staging_directory() {
        let (record, model, objects, manifest) = fixture(b"failed-second-artifact").await;
        let prefix = manifest
            .manifest_key
            .strip_suffix("/manifest.json")
            .expect("prefix");
        objects
            .delete(&format!("{prefix}/report.json"))
            .await
            .expect("delete the second artifact");
        let executor = ModelStageExecutor::new(Arc::new(model), Arc::new(objects));
        assert!(executor.execute(&record).await.is_err());
        assert!(
            staging_directories(&record).is_empty(),
            "the failed attempt left its staging directory"
        );
    }

    #[tokio::test]
    async fn dropping_the_output_removes_the_staging_directory() {
        let (record, model, objects, _) = fixture(b"dropped-output").await;
        let executor = ModelStageExecutor::new(Arc::new(model), Arc::new(objects));
        let output = executor.execute(&record).await.expect("execute");
        let path = match &output.files[0].content {
            StageFileContent::File { path, .. } => path.clone(),
            StageFileContent::Bytes(_) => panic!("the model output is staged on disk"),
        };
        let directory = path
            .parent()
            .expect("the staged file has a parent")
            .to_path_buf();
        assert!(directory.is_dir());
        drop(output);
        assert!(
            !directory.exists(),
            "dropping the output left the staging directory"
        );
    }

    #[tokio::test]
    async fn the_model_bundle_is_staged_as_files_in_name_order() {
        let (record, model, objects, _) = fixture(b"data").await;
        let executor = ModelStageExecutor::new(Arc::new(model), Arc::new(objects));
        let output = executor.execute(&record).await.expect("execute");
        assert_eq!(
            output
                .files
                .iter()
                .map(|file| file.name.as_str())
                .collect::<Vec<_>>(),
            vec!["readings.csv", "report.json"]
        );
        assert!(matches!(
            &output.files[0].content,
            StageFileContent::File { .. }
        ));
        assert_eq!(staged_bytes(&output.files[0]), b"1\n");
        cleanup(&output);
    }

    #[tokio::test]
    async fn the_executor_is_deterministic() {
        let (record, model, objects, _) = fixture(b"data").await;
        let executor = ModelStageExecutor::new(Arc::new(model), Arc::new(objects));
        let first = executor.execute(&record).await.expect("first");
        let first_names: Vec<_> = first
            .files
            .iter()
            .map(|file| (file.name.clone(), staged_bytes(file)))
            .collect();
        cleanup(&first);
        let second = executor.execute(&record).await.expect("second");
        let second_names: Vec<_> = second
            .files
            .iter()
            .map(|file| (file.name.clone(), staged_bytes(file)))
            .collect();
        cleanup(&second);
        assert_eq!(first_names, second_names);
    }

    #[tokio::test]
    async fn a_non_model_stage_is_refused() {
        let (mut record, model, objects, _) = fixture(b"data").await;
        record.kind = StageKind::Strategy;
        let executor = ModelStageExecutor::new(Arc::new(model), Arc::new(objects));
        let error = executor.execute(&record).await.expect_err("wrong kind");
        assert!(error.to_string().contains("model executor"), "{error}");
    }

    #[tokio::test]
    async fn another_profile_has_no_bundle() {
        let (mut record, model, objects, _) = fixture(b"data").await;
        record.owner = "alpha".to_owned();
        let executor = ModelStageExecutor::new(Arc::new(model), Arc::new(objects));
        let error = executor.execute(&record).await.expect_err("wrong profile");
        assert!(error.to_string().contains("model"), "{error}");
    }

    #[tokio::test]
    async fn a_manifest_that_disagrees_with_the_record_is_refused() {
        for mutate in [
            |manifest: &mut ModelBundleManifest| manifest.config_hash = Digest::sha256(b"other"),
            |manifest: &mut ModelBundleManifest| manifest.data_version = Digest::sha256(b"other"),
            |manifest: &mut ModelBundleManifest| {
                manifest.model_version = "model:other@2026-12-12".to_owned()
            },
            |manifest: &mut ModelBundleManifest| manifest.schema = "other".to_owned(),
        ] {
            let (record, _, objects, mut manifest) = fixture(b"data").await;
            mutate(&mut manifest);
            let model = MemoryModel::new();
            model.add_bundle(&profile(), manifest);
            let executor = ModelStageExecutor::new(Arc::new(model), Arc::new(objects));
            assert!(executor.execute(&record).await.is_err());
        }
    }

    #[tokio::test]
    async fn the_manifest_model_version_matches_the_run_model_id() {
        let (record, model, objects, manifest) = fixture(b"data").await;
        assert_eq!(manifest.model_version, record.provenance.model_version);
        assert!(!manifest.model_version.is_empty());
        let executor = ModelStageExecutor::new(Arc::new(model), Arc::new(objects));
        let output = executor.execute(&record).await.expect("model identity");
        assert_eq!(output.files.len(), 2);
    }

    #[tokio::test]
    async fn a_missing_or_changed_blob_is_refused() {
        let (record, model, objects, manifest) = fixture(b"data").await;
        let prefix = manifest
            .manifest_key
            .strip_suffix("/manifest.json")
            .expect("prefix");
        let executor = ModelStageExecutor::new(Arc::new(model.clone()), Arc::new(objects.clone()));
        objects
            .delete(&format!("{prefix}/readings.csv"))
            .await
            .expect("delete");
        assert!(executor.execute(&record).await.is_err());

        objects
            .put(&format!("{prefix}/readings.csv"), b"changed\n".to_vec())
            .await
            .expect("put");
        assert!(executor.execute(&record).await.is_err());
    }
}
