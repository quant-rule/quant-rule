//! Coupled multi-model worker fan-out/fan-in cases.

use super::support::*;

use quantrule_api::ModelSelectionManifest;

/// Build one domain model bundle for a selected model identity from the same
/// config bundle and dataset, register it with the fake model service, and
/// return its manifest.
pub async fn model_bundle_for(
    config: &ConfigBundle,
    dataset: &[u8],
    data_version: &Digest,
    profile: &ProfileId,
    objects: &common::MemoryObjects,
    model: &MemoryModel,
    model_id: &str,
) -> ModelBundleManifest {
    let workspace = quantrule_backtest_service::backtest::Workspace::create(config, dataset)
        .expect("the model workspace");
    let mut run_config =
        quantrule_app::config::RunConfig::load(&workspace.run_config()).expect("run config");
    run_config.model_id = Some(model_id.to_owned());
    let out = TempDir::new("multi-model-bundle");
    let run = quantrule_app::pipeline::run_model(&run_config).expect("the model run");
    let built =
        quantrule_app::artifact::model_bundle::model_bundle_from(&run_config, out.path(), &run)
            .expect("the model bundle");
    let prefix = format!("model/{model_id}");
    let mut artifacts = Vec::with_capacity(built.names.len());
    for name in &built.names {
        let bytes = std::fs::read(built.path.join(name)).expect("the model artifact");
        objects
            .put(&format!("{prefix}/{name}"), bytes.clone())
            .await
            .expect("the model object");
        artifacts.push((name.clone(), bytes));
    }
    artifacts.sort_by(|left, right| left.0.cmp(&right.0));
    let manifest = ModelBundleManifest {
        schema: quantrule_service_api::MODEL_BUNDLE_SCHEMA.to_owned(),
        data_version: data_version.clone(),
        config_id: config.config_id.clone(),
        config_hash: config.config_hash.clone().expect("the config hash"),
        model_version: model_id.to_owned(),
        ladder: vec![
            "1m".to_owned(),
            "5m".to_owned(),
            "15m".to_owned(),
            "1h".to_owned(),
        ],
        manifest_key: format!("{prefix}/manifest.json"),
        artifacts: refs(&artifacts),
    };
    model.add_bundle(profile, manifest.clone());
    manifest
}

async fn multi_fixture() -> (Fixture, ConfigBundle, String) {
    let fixture = fixture().await;
    let profile = ProfileId::parse("default").expect("profile");
    let mut files = fixture.config.files.clone();
    let mut run: serde_json::Value =
        serde_json::from_str(files.get("run.json").expect("run.json")).expect("run JSON");
    run["model_id"] = serde_json::json!("model:trend@2026-12-17");
    run["models"] = serde_json::json!(["model:trend@2026-12-17", "model:volatility@2026-12-17"]);
    files.insert("run.json".to_owned(), run.to_string());
    let hash = quantrule_app::config::fingerprint_bundle(&files, &[]).expect("fingerprint");
    let config = ConfigBundle {
        config_id: "cfg_multi".to_owned(),
        references: Vec::new(),
        files,
        valid: true,
        message: None,
        config_hash: Some(hash.clone()),
    };
    fixture.data.add_config(&profile, config.clone());
    let dataset = csv();
    let manifest = model_bundle_for(
        &config,
        &dataset,
        &fixture.data_version,
        &profile,
        &fixture.objects,
        &fixture.model,
        "model:trend@2026-12-17",
    )
    .await;
    model_bundle_for(
        &config,
        &dataset,
        &fixture.data_version,
        &profile,
        &fixture.objects,
        &fixture.model,
        "model:volatility@2026-12-17",
    )
    .await;
    let image = Digest::sha256(b"multi-image");
    let model_version = "model:trend@2026-12-17,model:volatility@2026-12-17";
    let run_id =
        quantrule_service_api::derive_run_id(&fixture.data_version, &hash, model_version, &image);
    fixture
        .runs
        .submit(
            &profile,
            NewRun {
                run_id: run_id.clone(),
                lineage: Vec::new(),
                config_id: config.config_id.clone(),
                data_version: fixture.data_version.clone(),
                config_hash: hash,
                model_version: model_version.to_owned(),
                image_digest: image,
                model_artifact_id: None,
                owner: "default".to_owned(),
                submitted_at: "2026-11-13T00:00:00Z".to_owned(),
            },
        )
        .await
        .expect("submit");
    let _ = manifest;
    (fixture, config, run_id.to_string())
}

#[tokio::test]
async fn a_coupled_run_fans_out_two_models_and_publishes_selection() {
    let (fixture, _config, run_id) = multi_fixture().await;
    assert_eq!(
        process(run_id.clone(), None, &fixture.services)
            .await
            .expect("process"),
        ProcessOutcome::Computed
    );
    let record = fixture
        .runs
        .get_any(run_id)
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.status, RunState::Running);
    assert_eq!(fixture.model.calls(), 2);
    let recorded = record
        .model_selection
        .as_ref()
        .expect("the run row records the model selection");
    assert_eq!(recorded.models.len(), 2);
    let names: Vec<&str> = record
        .artifacts
        .iter()
        .map(|artifact| artifact.name.as_str())
        .collect();
    assert!(names.contains(&"model/selection.json"));
    assert!(names.contains(&"model/provenance.json"));
    assert!(names.contains(&"models/01/provenance.json"));
    let selection_artifact = record
        .artifacts
        .iter()
        .find(|artifact| artifact.name == "model/selection.json")
        .expect("selection artifact");
    let bytes = fixture
        .objects
        .get(&RunManifest::blob_key(&selection_artifact.sha256))
        .await
        .expect("selection bytes");
    let selection: ModelSelectionManifest = serde_json::from_slice(&bytes).expect("selection JSON");
    assert_eq!(selection.models.len(), 2);
    assert_eq!(
        selection
            .models
            .iter()
            .map(|entry| entry.model_id.as_str())
            .collect::<Vec<_>>(),
        vec!["model:trend@2026-12-17", "model:volatility@2026-12-17"]
    );
    assert_eq!(selection.models[0].baseline_ref, None);
    assert!(selection.is_valid());
}

#[tokio::test]
async fn one_missing_required_model_blocks_publication() {
    let (fixture, _config, run_id) = multi_fixture().await;
    // Replace the model service with one that only knows the primary model.
    let partial = MemoryModel::new();
    let profile = ProfileId::parse("default").expect("profile");
    let dataset = csv();
    let config = fixture
        .data
        .config_bundle(profile.clone(), "cfg_multi".to_owned())
        .await
        .expect("config")
        .expect("config present");
    model_bundle_for(
        &config,
        &dataset,
        &fixture.data_version,
        &profile,
        &fixture.objects,
        &partial,
        "model:trend@2026-12-17",
    )
    .await;
    let services = WorkerServices {
        evidence: Arc::clone(&fixture.services.evidence),
        data: Arc::clone(&fixture.services.data),
        model: Arc::new(partial),
        stages: Arc::clone(&fixture.services.stages),
        objects: Arc::clone(&fixture.services.objects),
        queue: Arc::clone(&fixture.services.queue),
        holder: "test-worker".to_owned(),
        image_digest: None,
    };
    let outcome = process(run_id.clone(), None, &services)
        .await
        .expect("process");
    assert!(
        matches!(
            outcome,
            ProcessOutcome::Failed | ProcessOutcome::Exhausted | ProcessOutcome::Retry { .. }
        ),
        "{outcome:?}"
    );
    let record = fixture
        .runs
        .get_any(run_id)
        .await
        .expect("get")
        .expect("record");
    assert!(
        !record
            .artifacts
            .iter()
            .any(|artifact| artifact.name == "model/selection.json")
    );
    assert!(record.model_selection.is_none());
}

#[tokio::test]
async fn the_multi_model_digest_is_scale_invariant() {
    let (first, _config, first_run) = multi_fixture().await;
    let (second, _config2, second_run) = multi_fixture().await;
    assert_eq!(
        process(first_run.clone(), None, &first.services)
            .await
            .expect("first"),
        ProcessOutcome::Computed
    );
    assert_eq!(
        process(second_run.clone(), None, &second.services)
            .await
            .expect("second"),
        ProcessOutcome::Computed
    );
    let one = first
        .runs
        .get_any(first_run)
        .await
        .expect("get")
        .expect("record");
    let two = second
        .runs
        .get_any(second_run)
        .await
        .expect("get")
        .expect("record");
    assert_eq!(one.digest, two.digest);
}
