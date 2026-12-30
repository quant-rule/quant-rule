//! Materialize and verify the model bundle one artifact at a time.
//!
//! The worker never holds a whole model bundle in memory: each artifact is
//! read, verified, written into the private workspace, uploaded to the
//! content-addressed store, and dropped before the next one is read. Only the
//! small provenance file is retained, because the run needs its identity.

use std::sync::Arc;

use quantrule_api::{ArtifactRef, Digest, StageKind, StageState};
use quantrule_runtime::adapters::ObjectStore;
use quantrule_service_api::{
    ConfigBundle, MODEL_BUNDLE_SCHEMA, ModelBundleManifest, RunRecord, StageManifest,
};

use crate::backtest::Workspace;
use crate::backtest::worker::{WorkerServices, terminal};

/// The model input a run expects to consume.
///
/// The hash binds the dataset label, model config, ladder, period bounds, and
/// timestamp convention. The explicit fields let verification report which
/// provenance field disagreed instead of collapsing every mismatch into one
/// hash error.
pub(super) struct ExpectedModelInput {
    pub(super) digest: Digest,
    pub(super) period_from: Option<String>,
    pub(super) period_to: Option<String>,
    pub(super) timestamp_convention: String,
}

impl ExpectedModelInput {
    pub(super) fn from_bundle(config: &ConfigBundle) -> Result<Self, String> {
        let digest = config.model_input_hash()?;
        let run: serde_json::Value = serde_json::from_str(
            config
                .files
                .get("run.json")
                .ok_or_else(|| "the bundle has no run.json".to_owned())?,
        )
        .map_err(|error| format!("run.json is not JSON: {error}"))?;
        let data_key = run
            .get("data")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "run.json names no data file".to_owned())?;
        let data: serde_json::Value = serde_json::from_str(
            config
                .files
                .get(data_key)
                .ok_or_else(|| format!("the bundle has no {data_key}"))?,
        )
        .map_err(|error| format!("{data_key} is not JSON: {error}"))?;
        let optional = |name: &str| match data.get(name) {
            None | Some(serde_json::Value::Null) => Ok(None),
            Some(serde_json::Value::String(value)) => Ok(Some(value.clone())),
            Some(_) => Err(format!("{data_key} {name} is not a string")),
        };
        let timestamp_convention = match data.get("timestamp_convention") {
            None | Some(serde_json::Value::Null) => "open".to_owned(),
            Some(serde_json::Value::String(value)) => value.clone(),
            Some(_) => return Err(format!("{data_key} timestamp_convention is not a string")),
        };
        Ok(Self {
            digest,
            period_from: optional("from")?,
            period_to: optional("to")?,
            timestamp_convention,
        })
    }
}

/// The verified model bytes a run consumes.
///
/// The artifact names are the model bundle's names, without the run's `model/`
/// prefix.
pub(super) struct ModelMaterial {
    pub(super) provenance: Vec<u8>,
    pub(super) artifacts: Vec<ArtifactRef>,
}

/// Why a model artifact could not be materialized.
#[derive(Debug)]
pub(super) enum ModelRead {
    /// The object store could not be read; retry it.
    Store(String),
    /// The bytes do not match the manifest; stop the run.
    Mismatch(String),
}

/// Read the frozen model stage a promoted run names.
pub(super) async fn load_promoted_model(
    profile: quantrule_api::ProfileId,
    artifact_id: Digest,
    record: &RunRecord,
    services: &WorkerServices,
    workspace: &Workspace,
    expected_model_input: &ExpectedModelInput,
) -> Result<ModelMaterial, ModelRead> {
    let stage = services
        .stages
        .get_stage_by_artifact(profile, StageKind::Model, artifact_id.clone())
        .await
        .map_err(|error| {
            if terminal(&error) {
                ModelRead::Mismatch(error.to_string())
            } else {
                ModelRead::Store(error.to_string())
            }
        })?
        .ok_or_else(|| {
            ModelRead::Mismatch(format!(
                "no succeeded model stage publishes artifact {artifact_id}"
            ))
        })?;
    if stage.kind != StageKind::Model || stage.state != StageState::Succeeded {
        return Err(ModelRead::Mismatch(
            "the model artifact is not a succeeded model stage".to_owned(),
        ));
    }
    let artifact = stage
        .artifact
        .as_ref()
        .ok_or_else(|| ModelRead::Mismatch("the model stage carries no artifact".to_owned()))?;
    if artifact.artifact_id != artifact_id {
        return Err(ModelRead::Mismatch(
            "the model stage publishes another artifact".to_owned(),
        ));
    }
    if stage.provenance.data_version != record.data_version {
        return Err(ModelRead::Mismatch(
            "the model artifact belongs to another dataset".to_owned(),
        ));
    }
    // The artifact id is the content address of the model bundle. A
    // strategy-only change keeps the same model bytes, so the full config hash
    // must not invalidate the stage; the dataset and model version checks bind
    // the bytes, and the artifact id binds the model content.
    if stage.provenance.model_version != record.model_version {
        return Err(ModelRead::Mismatch(
            "the model artifact belongs to another model version".to_owned(),
        ));
    }
    let manifest = crate::stage::manifest::read_stage_manifest(&services.objects, &stage)
        .await
        .map_err(|error| match error {
            crate::stage::manifest::ManifestRead::Missing => ModelRead::Mismatch(format!(
                "the model stage manifest is missing for {}",
                stage.stage_run_id
            )),
            crate::stage::manifest::ManifestRead::Invalid(message) => ModelRead::Mismatch(message),
            crate::stage::manifest::ManifestRead::Store(message) => ModelRead::Store(message),
        })?;
    if manifest.stage_run_id != stage.stage_run_id
        || manifest.kind != StageKind::Model
        || manifest.data_version != record.data_version
        || manifest.model_version != record.model_version
        || manifest.artifacts != artifact.files
    {
        return Err(ModelRead::Mismatch(
            "the model stage manifest disagrees with the run record".to_owned(),
        ));
    }
    let mut material = ModelMaterial {
        provenance: Vec::new(),
        artifacts: Vec::with_capacity(manifest.artifacts.len()),
    };
    for file in &manifest.artifacts {
        let key = StageManifest::blob_key(&file.sha256);
        materialize_model_file(
            &services.objects,
            &workspace.model(),
            &mut material,
            file.name.clone(),
            &key,
            file.bytes,
            file.sha256.clone(),
        )
        .await?;
    }
    material
        .artifacts
        .sort_by(|left, right| left.name.cmp(&right.name));
    verify_model_input(&material.provenance, expected_model_input).map_err(ModelRead::Mismatch)?;
    Ok(material)
}

/// Verify that a model bundle's provenance names the expected model input.
fn verify_model_input(provenance: &[u8], expected: &ExpectedModelInput) -> Result<(), String> {
    let value: serde_json::Value = serde_json::from_slice(provenance)
        .map_err(|error| format!("the model provenance is not JSON: {error}"))?;
    let frozen = value
        .get("config_hash")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the model provenance has no model-input hash".to_owned())?;
    if frozen != expected.digest.to_string() {
        return Err("the model artifact belongs to another model input".to_owned());
    }
    let period = value
        .get("requested_period")
        .and_then(serde_json::Value::as_object)
        .ok_or_else(|| "the model provenance has no requested period".to_owned())?;
    if provenance_period(period, "from")? != expected.period_from.as_deref() {
        return Err("the model artifact belongs to another requested period start".to_owned());
    }
    if provenance_period(period, "to")? != expected.period_to.as_deref() {
        return Err("the model artifact belongs to another requested period end".to_owned());
    }
    let convention = value
        .get("timestamp_convention")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the model provenance has no timestamp convention".to_owned())?;
    if convention != expected.timestamp_convention {
        return Err("the model artifact belongs to another timestamp convention".to_owned());
    }
    Ok(())
}

fn provenance_period<'a>(
    period: &'a serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Result<Option<&'a str>, String> {
    match period.get(name) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::String(value)) => Ok(Some(value.as_str())),
        Some(_) => Err(format!(
            "the model provenance requested_period.{name} is not a string"
        )),
    }
}

/// Verify that the model bundle is the one the run was submitted for.
pub(super) fn verify_manifest(
    manifest: &ModelBundleManifest,
    record: &RunRecord,
) -> Result<(), String> {
    if manifest.schema != MODEL_BUNDLE_SCHEMA {
        return Err(format!(
            "the model bundle schema is {}, not {MODEL_BUNDLE_SCHEMA}",
            manifest.schema
        ));
    }
    if manifest.data_version != record.data_version {
        return Err("the model bundle belongs to another dataset".to_owned());
    }
    if manifest.config_id != record.config_id {
        return Err("the model bundle belongs to another config".to_owned());
    }
    if manifest.config_hash != record.config_hash {
        return Err("the model bundle names a different config hash".to_owned());
    }
    Ok(())
}

/// Verify the single-model bundle names the run's model identity.
pub(super) fn verify_single_model_manifest(
    manifest: &ModelBundleManifest,
    record: &RunRecord,
) -> Result<(), String> {
    verify_manifest(manifest, record)?;
    if manifest.model_version != record.model_version {
        return Err("the model bundle names another model version".to_owned());
    }
    Ok(())
}

/// Verify one model bundle in a multi-model fan-out names the expected model.
pub(super) fn verify_model_manifest(
    manifest: &ModelBundleManifest,
    record: &RunRecord,
    model_id: &str,
) -> Result<(), String> {
    verify_manifest(manifest, record)?;
    if manifest.model_version != model_id {
        return Err(format!(
            "the model bundle names model {} instead of {model_id}",
            manifest.model_version
        ));
    }
    if manifest.artifacts.is_empty() {
        return Err("the model bundle carries no artifacts".to_owned());
    }
    if manifest
        .artifacts
        .windows(2)
        .any(|pair| pair[0].name >= pair[1].name)
    {
        return Err("the model bundle artifacts are not sorted by name".to_owned());
    }
    if !manifest.manifest_key.ends_with("/manifest.json") {
        return Err("the model bundle manifest key is not a bundle manifest".to_owned());
    }
    Ok(())
}

/// Stream one model artifact into the workspace and publish its content address.
///
/// The object store writes the file directly and hashes it while streaming, so
/// the worker never holds a multi-gigabyte artifact in memory. The run's own
/// content-addressed copy is streamed from the same file.
async fn materialize_model_file(
    objects: &Arc<dyn ObjectStore>,
    model_root: &std::path::Path,
    material: &mut ModelMaterial,
    name: String,
    source_key: &str,
    expected_bytes: u64,
    expected_sha256: Digest,
) -> Result<(), ModelRead> {
    crate::backtest::workspace::safe_key(&name)
        .map_err(|error| ModelRead::Store(error.to_string()))?;
    let path = model_root.join(&name);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| {
            ModelRead::Store(format!("create {name} in the model slot: {error}"))
        })?;
    }
    let (bytes, sha256) = objects
        .get_file(source_key, &path)
        .await
        .map_err(|error| ModelRead::Store(error.to_string()))?;
    if bytes != expected_bytes || sha256 != expected_sha256 {
        return Err(ModelRead::Mismatch(format!(
            "the model artifact {name} does not match its manifest"
        )));
    }
    let run_key = quantrule_service_api::RunManifest::blob_key(&sha256);
    let present = objects
        .exists(&run_key)
        .await
        .map_err(|error| ModelRead::Store(error.to_string()))?;
    if !present {
        objects
            .put_file(&run_key, &path)
            .await
            .map_err(|error| ModelRead::Store(error.to_string()))?;
    }
    if name == "provenance.json" {
        material.provenance = std::fs::read(&path)
            .map_err(|error| ModelRead::Store(format!("read the model provenance: {error}")))?;
    }
    material.artifacts.push(ArtifactRef {
        name: name.clone(),
        bytes,
        sha256,
    });
    Ok(())
}

/// Read, verify, and materialize every artifact the model manifest lists.
pub(super) async fn load_model_artifacts(
    objects: &Arc<dyn ObjectStore>,
    manifest: &ModelBundleManifest,
    workspace: &Workspace,
    expected_model_input: &ExpectedModelInput,
) -> Result<ModelMaterial, ModelRead> {
    load_model_artifacts_at(objects, manifest, &workspace.model(), expected_model_input).await
}

/// Read, verify, and materialize every artifact of one model manifest into a
/// specific model slot directory.
pub(super) async fn load_model_artifacts_at(
    objects: &Arc<dyn ObjectStore>,
    manifest: &ModelBundleManifest,
    model_root: &std::path::Path,
    expected_model_input: &ExpectedModelInput,
) -> Result<ModelMaterial, ModelRead> {
    let prefix = manifest
        .manifest_key
        .strip_suffix("/manifest.json")
        .ok_or_else(|| {
            ModelRead::Mismatch(format!(
                "the model manifest key {} is not a bundle manifest",
                manifest.manifest_key
            ))
        })?;
    let mut material = ModelMaterial {
        provenance: Vec::new(),
        artifacts: Vec::with_capacity(manifest.artifacts.len()),
    };
    for artifact in &manifest.artifacts {
        let key = if prefix.is_empty() {
            artifact.name.clone()
        } else {
            format!("{prefix}/{}", artifact.name)
        };
        materialize_model_file(
            objects,
            model_root,
            &mut material,
            artifact.name.clone(),
            &key,
            artifact.bytes,
            artifact.sha256.clone(),
        )
        .await?;
    }
    if material.provenance.is_empty() {
        return Err(ModelRead::Mismatch(
            "the model bundle has no provenance".to_owned(),
        ));
    }
    verify_model_input(&material.provenance, expected_model_input).map_err(ModelRead::Mismatch)?;
    Ok(material)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::Arc;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

    use quantrule_api::{ArtifactRef, Digest};
    use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, StoreError};
    use quantrule_service_api::{MODEL_BUNDLE_SCHEMA, ModelBundleManifest};

    use super::{
        ExpectedModelInput, ModelMaterial, load_model_artifacts, verify_model_input,
        verify_single_model_manifest,
    };
    use crate::backtest::Workspace;
    use quantrule_api::RunId;
    use quantrule_service_api::{NewRun, RunRecord};

    static NEXT: AtomicU64 = AtomicU64::new(1);

    struct StreamingStore {
        files: Mutex<BTreeMap<String, Vec<u8>>>,
        get_calls: AtomicUsize,
        get_file_calls: AtomicUsize,
        put_file_calls: AtomicUsize,
    }

    impl StreamingStore {
        fn new(files: BTreeMap<String, Vec<u8>>) -> Self {
            Self {
                files: Mutex::new(files),
                get_calls: AtomicUsize::new(0),
                get_file_calls: AtomicUsize::new(0),
                put_file_calls: AtomicUsize::new(0),
            }
        }
    }

    impl ObjectStore for StreamingStore {
        fn backend(&self) -> Backend {
            Backend::Filesystem
        }

        fn put(&self, _key: &str, _bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
            Box::pin(async { panic!("the model path must not use put") })
        }

        fn get(&self, _key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
            self.get_calls.fetch_add(1, Ordering::Relaxed);
            Box::pin(async { panic!("the model path must not use get") })
        }

        fn get_file(
            &self,
            key: &str,
            path: &std::path::Path,
        ) -> BoxFuture<Result<(u64, Digest), StoreError>> {
            self.get_file_calls.fetch_add(1, Ordering::Relaxed);
            let bytes = self
                .files
                .lock()
                .expect("store lock")
                .get(key)
                .cloned()
                .ok_or_else(|| StoreError::missing(key));
            let path = path.to_owned();
            Box::pin(async move {
                let bytes = bytes?;
                std::fs::write(&path, &bytes).map_err(|error| StoreError(error.to_string()))?;
                Ok((bytes.len() as u64, Digest::sha256(&bytes)))
            })
        }

        fn put_file(&self, key: &str, path: &std::path::Path) -> BoxFuture<Result<(), StoreError>> {
            self.put_file_calls.fetch_add(1, Ordering::Relaxed);
            let result = std::fs::read(path)
                .map_err(|error| StoreError(error.to_string()))
                .map(|bytes| {
                    self.files
                        .lock()
                        .expect("store lock")
                        .insert(key.to_owned(), bytes);
                });
            Box::pin(async move { result })
        }

        fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
            let present = self.files.lock().expect("store lock").contains_key(key);
            Box::pin(async move { Ok(present) })
        }

        fn delete(&self, _key: &str) -> BoxFuture<Result<(), StoreError>> {
            Box::pin(async { Ok(()) })
        }
    }

    #[tokio::test]
    async fn model_artifacts_stream_and_never_load_a_whole_file() {
        let expected = Digest::sha256(b"the expected model input");
        let expected_input = ExpectedModelInput {
            digest: expected.clone(),
            period_from: Some("2024-01-01".to_owned()),
            period_to: Some("2024-01-02".to_owned()),
            timestamp_convention: "open".to_owned(),
        };
        let provenance = format!(
            r#"{{"config_hash":"{expected}","requested_period":{{"from":"2024-01-01","to":"2024-01-02"}},"timestamp_convention":"open"}}"#
        )
        .into_bytes();
        let readings = vec![7_u8; 1024 * 1024];
        let provenance_sha = Digest::sha256(&provenance);
        let readings_sha = Digest::sha256(&readings);
        let manifest = ModelBundleManifest {
            schema: MODEL_BUNDLE_SCHEMA.to_owned(),
            data_version: Digest::sha256(b"data"),
            config_id: "cfg_test".to_owned(),
            config_hash: expected.clone(),
            model_version: "model:price-core@2026-12-12".to_owned(),
            ladder: vec!["1m".to_owned()],
            manifest_key: "model/bundle/manifest.json".to_owned(),
            artifacts: vec![
                ArtifactRef {
                    name: "provenance.json".to_owned(),
                    bytes: provenance.len() as u64,
                    sha256: provenance_sha,
                },
                ArtifactRef {
                    name: "readings.csv".to_owned(),
                    bytes: readings.len() as u64,
                    sha256: readings_sha,
                },
            ],
        };
        let mut files = BTreeMap::new();
        files.insert(
            "model/bundle/provenance.json".to_owned(),
            provenance.clone(),
        );
        files.insert("model/bundle/readings.csv".to_owned(), readings.clone());
        let store = Arc::new(StreamingStore::new(files));
        let objects: Arc<dyn ObjectStore> = store.clone();
        let root = std::env::temp_dir().join(format!(
            "qr-model-input-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&root).expect("test root");
        let workspace = Workspace::for_test(root.join("workspace"));
        let material: ModelMaterial =
            load_model_artifacts(&objects, &manifest, &workspace, &expected_input)
                .await
                .expect("stream the model artifacts");

        assert_eq!(store.get_calls.load(Ordering::Relaxed), 0);
        assert_eq!(store.get_file_calls.load(Ordering::Relaxed), 2);
        assert_eq!(store.put_file_calls.load(Ordering::Relaxed), 2);
        assert_eq!(material.artifacts.len(), 2);
        assert_eq!(material.provenance, provenance);
        assert_eq!(
            std::fs::read(workspace.model().join("readings.csv")).expect("readings"),
            readings
        );
        let _ = std::fs::remove_dir_all(workspace.model().parent().expect("workspace root"));
    }

    #[test]
    fn a_model_input_provenance_mismatch_is_rejected() {
        let expected_digest = Digest::sha256(b"expected input");
        let expected = ExpectedModelInput {
            digest: expected_digest.clone(),
            period_from: Some("2024-01-01".to_owned()),
            period_to: Some("2024-12-31".to_owned()),
            timestamp_convention: "open".to_owned(),
        };
        let valid = format!(
            r#"{{"config_hash":"{expected_digest}","requested_period":{{"from":"2024-01-01","to":"2024-12-31"}},"timestamp_convention":"open"}}"#
        );
        verify_model_input(valid.as_bytes(), &expected).expect("the matching provenance passes");
        let other_from = valid.replace("2024-01-01", "2024-02-01");
        assert!(
            verify_model_input(other_from.as_bytes(), &expected)
                .expect_err("period start mismatch")
                .contains("period start")
        );
        let other_to = valid.replace("2024-12-31", "2024-06-30");
        assert!(
            verify_model_input(other_to.as_bytes(), &expected)
                .expect_err("period end mismatch")
                .contains("period end")
        );
        let other_convention = valid.replace("\"open\"", "\"close\"");
        assert!(
            verify_model_input(other_convention.as_bytes(), &expected)
                .expect_err("convention mismatch")
                .contains("timestamp convention")
        );
        let other_hash = valid.replace(
            &expected_digest.to_string(),
            &Digest::sha256(b"other").to_string(),
        );
        assert!(
            verify_model_input(other_hash.as_bytes(), &expected)
                .expect_err("hash mismatch")
                .contains("another model input")
        );
    }

    #[test]
    fn a_manifest_model_version_mismatch_is_rejected() {
        let manifest = ModelBundleManifest {
            schema: MODEL_BUNDLE_SCHEMA.to_owned(),
            data_version: Digest::sha256(b"data"),
            config_id: "cfg_test".to_owned(),
            config_hash: Digest::sha256(b"bundle"),
            model_version: "model:price-core@2026-12-12".to_owned(),
            ladder: vec!["1h".to_owned()],
            manifest_key: "model/bundle/manifest.json".to_owned(),
            artifacts: Vec::new(),
        };
        let record = RunRecord::queued(&NewRun {
            run_id: RunId(Digest::sha256(b"run")),
            config_id: manifest.config_id.clone(),
            data_version: manifest.data_version.clone(),
            config_hash: manifest.config_hash.clone(),
            model_version: manifest.model_version.clone(),
            image_digest: Digest::sha256(b"image"),
            model_artifact_id: None,
            lineage: Vec::new(),
            owner: "default".to_owned(),
            submitted_at: "2026-12-30T00:00:00Z".to_owned(),
        });
        verify_single_model_manifest(&manifest, &record).expect("the matching manifest passes");
        let mut tampered = manifest.clone();
        tampered.model_version = "model:other@2026-12-12".to_owned();
        assert!(
            verify_single_model_manifest(&tampered, &record)
                .expect_err("model version mismatch")
                .contains("model version")
        );
    }
}
