//! Materialize and verify the model bundle one artifact at a time.
//!
//! The worker never holds a whole model bundle in memory: each artifact is
//! read, verified, written into the private workspace, uploaded to the
//! content-addressed store, and dropped before the next one is read. Only the
//! small provenance file is retained, because the run needs its identity.

use std::sync::Arc;

use quantrule_api::{ArtifactRef, Digest, StageKind, StageState};
use quantrule_runtime::adapters::ObjectStore;
use quantrule_service_api::{MODEL_BUNDLE_SCHEMA, ModelBundleManifest, RunRecord, StageManifest};

use crate::backtest::Workspace;
use crate::backtest::worker::{WorkerError, WorkerServices, terminal};

/// The verified model bytes a run consumes.
///
/// The artifact names are the model bundle's names, without the run's `model/`
/// prefix.
pub(super) struct ModelMaterial {
    pub(super) provenance: Vec<u8>,
    pub(super) artifacts: Vec<ArtifactRef>,
}

/// Why a model artifact could not be materialized.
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
    expected_model_input: &Digest,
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
        let bytes = services
            .objects
            .get(&StageManifest::blob_key(&file.sha256))
            .await
            .map_err(|error| ModelRead::Store(error.to_string()))?;
        if bytes.len() as u64 != file.bytes || Digest::sha256(&bytes) != file.sha256 {
            return Err(ModelRead::Mismatch(format!(
                "the model stage artifact {} does not match its manifest",
                file.name
            )));
        }
        materialize_model_file(
            &services.objects,
            workspace,
            &mut material,
            file.name.clone(),
            bytes,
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
fn verify_model_input(provenance: &[u8], expected: &Digest) -> Result<(), String> {
    let value: serde_json::Value = serde_json::from_slice(provenance)
        .map_err(|error| format!("the model provenance is not JSON: {error}"))?;
    let frozen = value
        .get("config_hash")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "the model provenance has no model-input hash".to_owned())?;
    if frozen != expected.to_string() {
        return Err("the model artifact belongs to another model input".to_owned());
    }
    Ok(())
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

/// Write one model artifact to the workspace and publish its content address.
async fn materialize_model_file(
    objects: &Arc<dyn ObjectStore>,
    workspace: &Workspace,
    material: &mut ModelMaterial,
    name: String,
    bytes: Vec<u8>,
) -> Result<(), ModelRead> {
    workspace
        .write_model_artifact(&name, &bytes)
        .map_err(|error| ModelRead::Store(error.to_string()))?;
    let sha256 = put_blob(objects, &bytes)
        .await
        .map_err(|error| ModelRead::Store(error.to_string()))?;
    let is_provenance = name == "provenance.json";
    material.artifacts.push(ArtifactRef {
        name: name.clone(),
        bytes: bytes.len() as u64,
        sha256,
    });
    if is_provenance {
        material.provenance = bytes;
    }
    Ok(())
}

/// Read, verify, and materialize every artifact the model manifest lists.
pub(super) async fn load_model_artifacts(
    objects: &Arc<dyn ObjectStore>,
    manifest: &ModelBundleManifest,
    workspace: &Workspace,
    expected_model_input: &Digest,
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
        let bytes = objects
            .get(&key)
            .await
            .map_err(|error| ModelRead::Store(error.to_string()))?;
        if bytes.len() as u64 != artifact.bytes || Digest::sha256(&bytes) != artifact.sha256 {
            return Err(ModelRead::Mismatch(format!(
                "the model bundle artifact {} does not match its manifest",
                artifact.name
            )));
        }
        materialize_model_file(
            objects,
            workspace,
            &mut material,
            artifact.name.clone(),
            bytes,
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

/// Publish one content-addressed blob if it is not already present.
async fn put_blob(objects: &Arc<dyn ObjectStore>, bytes: &[u8]) -> Result<Digest, WorkerError> {
    let sha256 = Digest::sha256(bytes);
    let key = quantrule_service_api::RunManifest::blob_key(&sha256);
    let present = objects
        .exists(&key)
        .await
        .map_err(|error| WorkerError(error.to_string()))?;
    if !present {
        objects
            .put(&key, bytes.to_vec())
            .await
            .map_err(|error| WorkerError(error.to_string()))?;
    }
    Ok(sha256)
}
