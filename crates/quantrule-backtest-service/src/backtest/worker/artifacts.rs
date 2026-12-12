//! Artifact identity, publication, and stage progress.
//!
//! The run directory carries only the model provenance; the rest of the model
//! bundle is referenced by its content address. Publication walks names and
//! paths only, then reads, hashes, and uploads one file at a time. The manifest
//! is the visible publish point; every non-succeeded attempt removes its own
//! term key.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use quantrule_api::{ArtifactRef, Digest, StageName, StageProgress, StageStatus};
use quantrule_runtime::adapters::{ObjectStore, Queue};
use quantrule_service_api::RunManifest;

use super::WorkerError;

/// Verify every stage provenance names its owning configuration identity.
///
/// The materialized workspace rewrites the data source path, so the hash of
/// the bytes on disk differs from the catalog hash. The worker overrides the
/// loaded identity; this guard fails the run if any artifact still carries the
/// rewritten hash. The strategy provenance names the model input, not the run
/// configuration, because the strategy reads the model artifact.
pub(super) fn verify_artifact_identity(
    root: &Path,
    expected_run: &Digest,
    expected_model: &Digest,
) -> Result<(), String> {
    let expected_run = expected_run.to_string();
    let expected_model = expected_model.to_string();
    for relative in [
        "provenance.json",
        "strategy/provenance.json",
        "execution/provenance.json",
        "portfolio/provenance.json",
    ] {
        let path = root.join(relative);
        let Ok(text) = std::fs::read_to_string(&path) else {
            // A staged model bundle may not carry the model provenance in the
            // local run root; the run and the three downstream stages do.
            continue;
        };
        let value: serde_json::Value = serde_json::from_str(&text)
            .map_err(|error| format!("{relative} is not JSON: {error}"))?;
        if relative == "strategy/provenance.json" {
            // The strategy's own config id is the strategy file identity; the
            // source model artifact is named by the model-input identity.
            let source = value
                .get("source_artifacts")
                .and_then(serde_json::Value::as_array)
                .and_then(|sources| sources.first())
                .and_then(|source| source.get("config_id"))
                .and_then(serde_json::Value::as_str);
            if source != Some(expected_model.as_str()) {
                return Err(format!(
                    "{relative} names the model config {} not the model artifact's {expected_model}",
                    source.unwrap_or("<missing>")
                ));
            }
            continue;
        }
        let config_id = value
            .get("config_id")
            .or_else(|| value.get("config_hash"))
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("{relative} has no config identity"))?;
        if config_id != expected_run {
            return Err(format!(
                "{relative} names config {config_id}, not the run record's {expected_run}"
            ));
        }
    }
    Ok(())
}

/// Remove the manifest a non-succeeded attempt published.
///
/// The blobs are content-addressed and may remain; the manifest is the visible
/// publish point, so no non-succeeded run may leave one behind. Only this
/// attempt's term key is removed: a later attempt owns its own key.
pub(super) async fn remove_run_manifest(objects: &Arc<dyn ObjectStore>, run_id: &str, term: u64) {
    if let Err(error) = objects.delete(&RunManifest::term_key(run_id, term)).await {
        tracing::warn!(%run_id, %error, "the run manifest was not removed");
    }
}

pub(super) async fn publish(
    queue: &Arc<dyn Queue>,
    routing_key: &str,
    run_id: &str,
) -> Result<(), WorkerError> {
    queue
        .publish(
            routing_key,
            serde_json::to_vec(&serde_json::json!({ "run_id": run_id }))
                .map_err(|error| WorkerError(error.to_string()))?,
        )
        .await
        .map_err(|error| WorkerError(error.to_string()))
}

/// Merge the pre-uploaded model references with the local stage artifacts.
///
/// The run directory carries only the model provenance; the rest of the model
/// bundle is referenced by its content address. A name present in both sets
/// must name the same bytes.
pub(super) fn merge_model_artifacts(
    mut local: Vec<ArtifactRef>,
    model: Vec<ArtifactRef>,
) -> Result<Vec<ArtifactRef>, String> {
    for reference in model {
        let name = format!("model/{}", reference.name);
        match local.iter().find(|artifact| artifact.name == name) {
            Some(existing) if existing.sha256 != reference.sha256 => {
                return Err(format!(
                    "the run artifact {name} disagrees with the model bundle"
                ));
            }
            Some(_) => {}
            None => local.push(ArtifactRef {
                name,
                bytes: reference.bytes,
                sha256: reference.sha256,
            }),
        }
    }
    local.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(local)
}

/// Publish one run bundle without holding it in memory.
///
/// The walk collects names and paths only, then reads, hashes, and uploads one
/// file at a time. The blob key is content-addressed, so a retry reuses a blob
/// that is already present. Uploads are sequential by construction, which is
/// the interim memory guard: peak publishing memory is one file, not the whole
/// bundle, until the object-store adapter supports multipart streaming.
pub async fn publish_artifacts(
    objects: &Arc<dyn ObjectStore>,
    root: &Path,
) -> Result<Vec<ArtifactRef>, WorkerError> {
    let mut files = Vec::new();
    walk_paths(root, root, &mut files)?;
    files.sort_by(|left, right| left.0.cmp(&right.0));
    let mut artifacts = Vec::with_capacity(files.len());
    for (name, path) in files {
        let bytes =
            std::fs::read(&path).map_err(|error| WorkerError(format!("read {name}: {error}")))?;
        let size = bytes.len() as u64;
        let sha256 = Digest::sha256(&bytes);
        let key = RunManifest::blob_key(&sha256);
        let present = objects
            .exists(&key)
            .await
            .map_err(|error| WorkerError(error.to_string()))?;
        if !present {
            objects
                .put(&key, bytes)
                .await
                .map_err(|error| WorkerError(error.to_string()))?;
        }
        artifacts.push(ArtifactRef {
            name,
            bytes: size,
            sha256,
        });
    }
    Ok(artifacts)
}

fn walk_paths(
    root: &Path,
    directory: &Path,
    files: &mut Vec<(String, PathBuf)>,
) -> Result<(), WorkerError> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(directory)
        .map_err(|error| WorkerError(format!("read the artifact bundle: {error}")))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()
        .map_err(|error| WorkerError(format!("read the artifact bundle: {error}")))?;
    entries.sort();
    for path in entries {
        if path.is_dir() {
            walk_paths(root, &path, files)?;
        } else if path.is_file() {
            let name = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            files.push((name, path));
        }
    }
    Ok(())
}

pub(super) fn computed_stages() -> Vec<StageProgress> {
    [
        StageName::Data,
        StageName::Model,
        StageName::Backtest,
        StageName::Evidence,
    ]
    .into_iter()
    .map(|name| StageProgress {
        name,
        state: if name == StageName::Evidence {
            StageStatus::Pending
        } else {
            StageStatus::Done
        },
        elapsed_ms: None,
    })
    .collect()
}

pub(super) fn failed_stages(failed: StageName) -> Vec<StageProgress> {
    [
        StageName::Data,
        StageName::Model,
        StageName::Backtest,
        StageName::Evidence,
    ]
    .into_iter()
    .map(|name| StageProgress {
        name,
        state: if name == failed {
            StageStatus::Failed
        } else {
            StageStatus::Pending
        },
        elapsed_ms: None,
    })
    .collect()
}
