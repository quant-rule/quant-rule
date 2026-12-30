//! Multi-model worker fan-out and fan-in.
//!
//! Each selected domain model is requested concurrently as a reference-only
//! model-bundle message (`data_version`, `config_id`, `model_id`). The results
//! are folded in sorted model-identity order; a missing or failed required model
//! blocks the run and nothing is published. The selection manifest records the
//! exact model identities, artifact ids, and baseline references.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use quantrule_api::{ArtifactRef, Digest, ModelSelectionEntry, ModelSelectionManifest, StageInput};
use quantrule_app::config::BundleModelSelection;
use quantrule_runtime::client::{ClientError, ModelClient};
use quantrule_service_api::{ModelBundleManifest, RunRecord};

use crate::backtest::Workspace;
use crate::backtest::model_input::{
    ExpectedModelInput, ModelRead, load_model_artifacts_at, verify_model_manifest,
};
use crate::backtest::worker::WorkerServices;

/// The materialized artifacts of one multi-model run.
pub(super) struct MultiModelRun {
    /// The validated selection manifest recorded on the run row.
    pub selection: ModelSelectionManifest,
    /// The encoded selection manifest written into the run bundle.
    pub selection_bytes: Vec<u8>,
    /// The model slot directories, ordered by model identity.
    pub model_dirs: Vec<PathBuf>,
    /// The primary model's provenance bytes.
    pub primary_provenance: Vec<u8>,
    /// The primary model's artifact references.
    pub primary_artifacts: Vec<ArtifactRef>,
    /// The additional models' artifact references, ordered by model identity.
    pub extra_artifacts: Vec<Vec<ArtifactRef>>,
}

/// Why multi-model preparation could not complete.
#[derive(Debug)]
pub(super) enum MultiRead {
    /// The model service call failed.
    Client(ClientError),
    /// A store or transient worker failure.
    Store(String),
    /// A manifest or artifact disagreed with the expected identity.
    Mismatch(String),
}

/// Fan out model-bundle requests and fold the verified artifacts into slots.
pub(super) async fn prepare(
    services: &WorkerServices,
    record: &RunRecord,
    workspace: &Workspace,
    expected_model_input: &ExpectedModelInput,
    selection: &BundleModelSelection,
) -> Result<MultiModelRun, MultiRead> {
    let manifests = fan_out(
        Arc::clone(&services.model),
        quantrule_api::ProfileId::parse(&record.owner)
            .map_err(|error| MultiRead::Mismatch(format!("the run owner is invalid: {error}")))?,
        record.data_version.clone(),
        record.config_id.clone(),
        &selection.models,
    )
    .await?;
    let mut entries = Vec::with_capacity(manifests.len());
    let mut materials = Vec::with_capacity(manifests.len());
    let mut model_dirs = Vec::with_capacity(manifests.len());
    for (index, (model_id, manifest)) in manifests.into_iter().enumerate() {
        verify_model_manifest(&manifest, record, &model_id).map_err(MultiRead::Mismatch)?;
        let slot = workspace.model_slot(index);
        let material =
            load_model_artifacts_at(&services.objects, &manifest, &slot, expected_model_input)
                .await
                .map_err(|error| match error {
                    ModelRead::Store(message) => MultiRead::Store(message),
                    ModelRead::Mismatch(message) => MultiRead::Mismatch(message),
                })?;
        entries.push(ModelSelectionEntry {
            model_id: model_id.clone(),
            model_version: manifest.model_version.clone(),
            model_artifact_id: manifest.artifact_id(),
            baseline_ref: selection.baselines.get(&model_id).cloned(),
        });
        materials.push(material);
        model_dirs.push(slot);
    }
    let ids: Vec<Digest> = entries
        .iter()
        .map(|entry| entry.model_artifact_id.clone())
        .collect();
    let digest = StageInput::model_artifacts(ids)
        .map_err(|error| MultiRead::Mismatch(error.to_string()))?
        .digest()
        .clone();
    let manifest = ModelSelectionManifest::new(
        record.data_version.clone(),
        record.config_id.clone(),
        record.config_hash.clone(),
        digest,
        entries,
    )
    .map_err(MultiRead::Mismatch)?;
    let selection_bytes =
        serde_json::to_vec(&manifest).map_err(|error| MultiRead::Mismatch(error.to_string()))?;
    let mut materials = materials.into_iter();
    let primary = materials
        .next()
        .ok_or_else(|| MultiRead::Mismatch("the model selection named no model".to_owned()))?;
    Ok(MultiModelRun {
        selection: manifest,
        selection_bytes,
        model_dirs,
        primary_provenance: primary.provenance,
        primary_artifacts: primary.artifacts,
        extra_artifacts: materials.map(|material| material.artifacts).collect(),
    })
}

/// Maximum concurrent model-bundle requests in one worker.
///
/// A fifteen-model strategy therefore cannot occupy unbounded worker tasks or
/// starve unrelated runs; the remaining requests wait for a permit.
pub(super) const MAX_CONCURRENT_MODEL_REQUESTS: usize = 4;

/// Attempts per model request before the required-model failure is returned.
///
/// The model service is idempotent for one `(data_version, config_id, model_id)`
/// request, so a transient retry cannot publish a second artifact.
pub(super) const MODEL_REQUEST_ATTEMPTS: usize = 2;

/// Fan out one reference-only bundle request per selected model with bounded
/// concurrency and per-model retry. Results are collected by model identity and
/// returned in sorted order, so completion timing cannot change fan-in order.
async fn fan_out(
    model: Arc<dyn ModelClient>,
    profile: quantrule_api::ProfileId,
    data_version: Digest,
    config_id: String,
    models: &[String],
) -> Result<Vec<(String, ModelBundleManifest)>, MultiRead> {
    let permits = Arc::new(tokio::sync::Semaphore::new(MAX_CONCURRENT_MODEL_REQUESTS));
    let mut set = tokio::task::JoinSet::new();
    for model_id in models {
        let model = Arc::clone(&model);
        let permits = Arc::clone(&permits);
        let profile = profile.clone();
        let data_version = data_version.clone();
        let config_id = config_id.clone();
        let selected = model_id.clone();
        set.spawn(async move {
            let mut last_error = None;
            for _ in 0..MODEL_REQUEST_ATTEMPTS {
                let permit = match Arc::clone(&permits).acquire_owned().await {
                    Ok(permit) => permit,
                    Err(error) => return (selected, Err(MultiRead::Store(error.to_string()))),
                };
                let result = model
                    .bundle_for_model(
                        profile.clone(),
                        data_version.clone(),
                        config_id.clone(),
                        Some(selected.clone()),
                    )
                    .await;
                drop(permit);
                match result {
                    Ok(manifest) => return (selected, Ok(manifest)),
                    Err(error) => last_error = Some(error),
                }
            }
            (
                selected,
                Err(MultiRead::Client(last_error.unwrap_or_else(|| {
                    ClientError::InvalidResponse {
                        service: quantrule_runtime::client::Service::Model,
                        message: "the model request failed without an error".to_owned(),
                    }
                }))),
            )
        });
    }
    let mut results = BTreeMap::new();
    while let Some(joined) = set.join_next().await {
        match joined {
            Ok((model_id, Ok(manifest))) => {
                results.insert(model_id, manifest);
            }
            Ok((_, Err(error))) => return Err(error),
            Err(error) => return Err(MultiRead::Store(format!("the model task failed: {error}"))),
        }
    }
    let mut ordered = Vec::with_capacity(models.len());
    for model_id in models {
        let manifest = results.remove(model_id).ok_or_else(|| {
            MultiRead::Mismatch(format!("no model bundle was returned for {model_id}"))
        })?;
        ordered.push((model_id.clone(), manifest));
    }
    Ok(ordered)
}

/// Merge local artifacts with the per-model artifact references.
///
/// The primary model keeps the legacy `model/` prefix; each additional model is
/// published under `models/<slot>/`.
pub(super) fn merge_artifacts(
    mut local: Vec<ArtifactRef>,
    primary: Vec<ArtifactRef>,
    extras: Vec<Vec<ArtifactRef>>,
) -> Result<Vec<ArtifactRef>, String> {
    merge_prefixed(&mut local, "model", primary)?;
    for (index, model) in extras.into_iter().enumerate() {
        merge_prefixed(&mut local, &format!("models/{:02}", index + 1), model)?;
    }
    local.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(local)
}

fn merge_prefixed(
    local: &mut Vec<ArtifactRef>,
    prefix: &str,
    model: Vec<ArtifactRef>,
) -> Result<(), String> {
    for reference in model {
        let name = format!("{prefix}/{}", reference.name);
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
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_api::{ArtifactRef, Digest, ProfileId};
    use quantrule_runtime::client::{ClientError, MemoryModel, ModelClient};
    use quantrule_service_api::MODEL_BUNDLE_SCHEMA;

    fn manifest(
        model_id: &str,
        data_version: &Digest,
        config_hash: &Digest,
    ) -> ModelBundleManifest {
        ModelBundleManifest {
            schema: MODEL_BUNDLE_SCHEMA.to_owned(),
            data_version: data_version.clone(),
            config_id: "cfg".to_owned(),
            config_hash: config_hash.clone(),
            model_version: model_id.to_owned(),
            ladder: vec!["1m".to_owned()],
            manifest_key: format!("model/{model_id}/manifest.json"),
            artifacts: vec![ArtifactRef {
                name: "readings.csv".to_owned(),
                bytes: 1,
                sha256: Digest::sha256(model_id.as_bytes()),
            }],
        }
    }

    #[tokio::test]
    async fn fifteen_synthetic_models_fan_out_and_fold_in_sorted_order() {
        let model = MemoryModel::new();
        let profile = ProfileId::parse("default").expect("profile");
        let data = Digest::sha256(b"data");
        let config_hash = Digest::sha256(b"config");
        let models: Vec<String> = (0..15)
            .map(|index| format!("model:synthetic-{index:02}@2026-12-17"))
            .collect();
        for model_id in models.iter().rev() {
            model.add_bundle(&profile, manifest(model_id, &data, &config_hash));
        }
        let first = fan_out(
            Arc::new(model.clone()),
            profile.clone(),
            data.clone(),
            "cfg".to_owned(),
            &models,
        )
        .await
        .expect("fan out");
        let second = fan_out(Arc::new(model), profile, data, "cfg".to_owned(), &models)
            .await
            .expect("fan out again");
        assert_eq!(first, second);
        assert_eq!(first.len(), 15);
        assert_eq!(
            first
                .iter()
                .map(|(model, _)| model.clone())
                .collect::<Vec<_>>(),
            models
        );
    }

    #[tokio::test]
    async fn one_missing_synthetic_model_fails_the_fan_out() {
        let model = MemoryModel::new();
        let profile = ProfileId::parse("default").expect("profile");
        let data = Digest::sha256(b"data");
        let config_hash = Digest::sha256(b"config");
        model.add_bundle(
            &profile,
            manifest("model:present@2026-12-17", &data, &config_hash),
        );
        let models = vec![
            "model:missing@2026-12-17".to_owned(),
            "model:present@2026-12-17".to_owned(),
        ];
        let error = fan_out(Arc::new(model), profile, data, "cfg".to_owned(), &models)
            .await
            .expect_err("missing model");
        assert!(matches!(error, MultiRead::Client(_)));
    }

    struct BoundedModel {
        in_flight: Arc<std::sync::atomic::AtomicUsize>,
        max_in_flight: Arc<std::sync::atomic::AtomicUsize>,
        attempts: Arc<std::sync::atomic::AtomicUsize>,
        failed_once: Arc<std::sync::Mutex<std::collections::BTreeSet<String>>>,
    }

    impl ModelClient for BoundedModel {
        fn bundle_for_model(
            &self,
            _profile: ProfileId,
            data_version: Digest,
            _config_id: String,
            model_id: Option<String>,
        ) -> quantrule_runtime::adapters::BoxFuture<Result<ModelBundleManifest, ClientError>>
        {
            let in_flight = Arc::clone(&self.in_flight);
            let max_in_flight = Arc::clone(&self.max_in_flight);
            let attempts = Arc::clone(&self.attempts);
            let failed_once = Arc::clone(&self.failed_once);
            let model_id = model_id.unwrap_or_default();
            Box::pin(async move {
                let current = in_flight.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                max_in_flight.fetch_max(current, std::sync::atomic::Ordering::SeqCst);
                tokio::task::yield_now().await;
                in_flight.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                attempts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                if model_id.ends_with("synthetic-07@2026-12-17")
                    && failed_once
                        .lock()
                        .expect("failed-once lock")
                        .insert(model_id.clone())
                {
                    return Err(ClientError::InvalidResponse {
                        service: quantrule_runtime::client::Service::Model,
                        message: "transient model failure".to_owned(),
                    });
                }
                Ok(manifest(
                    &model_id,
                    &data_version,
                    &Digest::sha256(b"config"),
                ))
            })
        }
    }

    #[tokio::test]
    async fn bounded_fan_out_limits_concurrency_and_retries_a_transient_model_failure() {
        let profile = ProfileId::parse("default").expect("profile");
        let data = Digest::sha256(b"data");
        let models: Vec<String> = (0..15)
            .map(|index| format!("model:synthetic-{index:02}@2026-12-17"))
            .collect();
        let model = Arc::new(BoundedModel {
            in_flight: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            max_in_flight: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            attempts: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            failed_once: Arc::new(std::sync::Mutex::new(std::collections::BTreeSet::new())),
        });
        let result = fan_out(model.clone(), profile, data, "cfg".to_owned(), &models)
            .await
            .expect("bounded fan out");
        assert_eq!(result.len(), 15);
        assert!(
            model
                .max_in_flight
                .load(std::sync::atomic::Ordering::SeqCst)
                <= MAX_CONCURRENT_MODEL_REQUESTS
        );
        assert_eq!(
            model.attempts.load(std::sync::atomic::Ordering::SeqCst),
            16,
            "one transient failure is retried once"
        );
    }

    #[test]
    fn merge_artifacts_is_deterministic_and_rejects_conflict() {
        let model = |name: &str, bytes: &[u8]| ArtifactRef {
            name: name.to_owned(),
            bytes: bytes.len() as u64,
            sha256: Digest::sha256(bytes),
        };
        let primary = vec![model("readings.csv", b"a")];
        let extras = vec![vec![model("readings.csv", b"b")]];
        let first = merge_artifacts(Vec::new(), primary.clone(), extras.clone()).expect("merge");
        let second = merge_artifacts(Vec::new(), primary.clone(), extras).expect("merge");
        assert_eq!(first, second);
        assert_eq!(first[0].name, "model/readings.csv");
        assert_eq!(first[1].name, "models/01/readings.csv");
        let conflict = merge_artifacts(
            vec![model("model/readings.csv", b"other")],
            primary,
            Vec::new(),
        )
        .expect_err("conflict");
        assert!(conflict.contains("disagrees"));
    }
}
