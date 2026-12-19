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

/// Build the real cross-asset panel bundle for the 15-model worker fixture.
async fn cross_asset_model_bundle_for(
    config: &ConfigBundle,
    dataset: &[u8],
    data_version: &Digest,
    profile: &ProfileId,
    objects: &common::MemoryObjects,
    model: &MemoryModel,
    model_id: &str,
) -> ModelBundleManifest {
    use quantrule_app::artifact::model_bundle::{SpecRunArtifacts, model_bundle_with_spec};
    use quantrule_model::events::EventType;
    use quantrule_model::panel::PanelInstrument;
    use quantrule_model::spec::v2::{
        ModelSpecV2, PredictionKind, SPEC_V2_SCHEMA, SpecEventCode, SpecEventRole, SpecPrediction,
        SpecRun,
    };

    let workspace = quantrule_backtest_service::backtest::Workspace::create(config, dataset)
        .expect("the model workspace");
    let mut run_config =
        quantrule_app::config::RunConfig::load(&workspace.run_config()).expect("run config");
    run_config.model_id = Some(model_id.to_owned());
    let model_run = quantrule_app::pipeline::run_model(&run_config).expect("the model run");
    let base = model_run.timeframe(300).expect("5m timeframe");
    let btc = base.candles().to_vec();
    let eth: Vec<_> = btc
        .iter()
        .enumerate()
        .map(|(index, candle)| {
            let close = candle.close() * (1.0 + (index as f64 * 0.1).sin() * 0.01);
            quantrule_data::Candle::new(
                index as u64,
                candle.timestamp(),
                close,
                close + 0.5,
                close - 0.5,
                close,
                Some(10.0),
            )
            .expect("panel candle")
        })
        .collect();
    let event = SpecEventCode {
        id: "signal.leadership_rotation".to_owned(),
        code: 177,
        role: SpecEventRole::Signal,
        event_type: EventType::Signal,
        subtype: 22,
        source: 88,
    };
    let spec = ModelSpecV2 {
        schema: SPEC_V2_SCHEMA.to_owned(),
        id: model_id.to_owned(),
        family: "cross-asset".to_owned(),
        instrument: "EURUSD".to_owned(),
        timeframes: vec![300],
        evaluation_timeframe_secs: 300,
        readings: run_config.model,
        active_events: vec![event.clone()],
        prediction: SpecPrediction {
            kind: PredictionKind::Direction,
            long: Vec::new(),
            short: Vec::new(),
            events: vec![event],
            min_votes: 1,
        },
        conditions: Vec::new(),
        session: None,
        panel_instruments: vec!["EURUSD".to_owned(), "ETHUSD".to_owned()],
        panel_max_staleness_secs: 0,
    };
    let panel = [
        PanelInstrument {
            name: "EURUSD",
            candles: &btc,
        },
        PanelInstrument {
            name: "ETHUSD",
            candles: &eth,
        },
    ];
    let spec_run = SpecRun::compute(&spec, model_run, &panel).expect("panel spec run");
    let out = TempDir::new("multi-model-cross-asset");
    let built = model_bundle_with_spec(
        &run_config,
        out.path(),
        spec_run.base(),
        &[300],
        &run_config.model,
        &SpecRunArtifacts::V2 {
            spec: &spec,
            run: &spec_run,
            file: "spec.json".to_owned(),
            hash: "test".to_owned(),
            panel_sources: Vec::new(),
        },
    )
    .expect("cross-asset model bundle");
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

#[tokio::test]
async fn all_fifteen_real_domain_models_fan_out_and_publish_sorted_selection() {
    let fixture = fixture().await;
    let profile = ProfileId::parse("default").expect("profile");
    let mut files = fixture.config.files.clone();
    let mut run: serde_json::Value =
        serde_json::from_str(files.get("run.json").expect("run.json")).expect("run JSON");
    let models = [
        "model:calendar@2026-12-17",
        "model:cross-asset@2026-12-17",
        "model:flow@2026-12-17",
        "model:liquidity@2026-12-17",
        "model:momentum@2026-12-17",
        "model:participation@2026-12-17",
        "model:path@2026-12-17",
        "model:price-action@2026-12-17",
        "model:progression@2026-12-17",
        "model:risk@2026-12-17",
        "model:session@2026-12-17",
        "model:structure@2026-12-17",
        "model:trend@2026-12-17",
        "model:volatility@2026-12-17",
        "model:volume@2026-12-17",
    ];
    let sorted: Vec<String> = models.iter().map(|model| (*model).to_owned()).collect();
    run["model_id"] = serde_json::json!("model:trend@2026-12-17");
    run["models"] = serde_json::json!(sorted);
    run["model_timeframes"] = serde_json::json!(["5m"]);
    files.insert("run.json".to_owned(), run.to_string());
    let mut strategy: serde_json::Value =
        serde_json::from_str(files.get("strategy.json").expect("strategy.json"))
            .expect("strategy JSON");
    strategy["execution_timeframe"] = serde_json::json!("5m");
    if let Some(entry) = strategy
        .get_mut("entry")
        .and_then(|value| value.as_array_mut())
    {
        for condition in entry {
            if let Some(object) = condition.as_object_mut() {
                object.insert("timeframe".to_owned(), serde_json::json!("5m"));
            }
        }
    }
    files.insert("strategy.json".to_owned(), strategy.to_string());
    let mut execution: serde_json::Value =
        serde_json::from_str(files.get("execution.json").expect("execution.json"))
            .expect("execution JSON");
    execution["fill_timeframe"] = serde_json::json!("5m");
    files.insert("execution.json".to_owned(), execution.to_string());
    let hash = quantrule_app::config::fingerprint_bundle(&files, &[]).expect("fingerprint");
    let config = ConfigBundle {
        config_id: "cfg_multi_15".to_owned(),
        references: Vec::new(),
        files,
        valid: true,
        message: None,
        config_hash: Some(hash.clone()),
    };
    fixture.data.add_config(&profile, config.clone());
    let dataset = csv();
    for model_id in &sorted {
        if model_id == "model:cross-asset@2026-12-17" {
            cross_asset_model_bundle_for(
                &config,
                &dataset,
                &fixture.data_version,
                &profile,
                &fixture.objects,
                &fixture.model,
                model_id,
            )
            .await;
        } else {
            model_bundle_for(
                &config,
                &dataset,
                &fixture.data_version,
                &profile,
                &fixture.objects,
                &fixture.model,
                model_id,
            )
            .await;
        }
    }
    let image = Digest::sha256(b"fifteen-model-image");
    let model_version = sorted.join(",");
    let run_id =
        quantrule_service_api::derive_run_id(&fixture.data_version, &hash, &model_version, &image);
    let run_id_text = run_id.to_string();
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
                model_version: model_version.clone(),
                image_digest: image,
                model_artifact_id: None,
                owner: "default".to_owned(),
                submitted_at: "2026-11-13T00:00:00Z".to_owned(),
            },
        )
        .await
        .expect("submit");
    assert_eq!(
        process(run_id_text.clone(), None, &fixture.services)
            .await
            .expect("process"),
        ProcessOutcome::Computed
    );
    let record = fixture
        .runs
        .get_any(run_id_text)
        .await
        .expect("get")
        .expect("record");
    let selection = record
        .model_selection
        .as_ref()
        .expect("the run row records the model selection");
    assert_eq!(selection.models.len(), 15);
    let selected_ids: Vec<&str> = selection
        .models
        .iter()
        .map(|entry| entry.model_id.as_str())
        .collect();
    assert_eq!(
        selected_ids,
        sorted.iter().map(String::as_str).collect::<Vec<_>>()
    );
    let names: Vec<&str> = record
        .artifacts
        .iter()
        .map(|artifact| artifact.name.as_str())
        .collect();
    assert!(names.contains(&"model/selection.json"));
    assert!(names.contains(&"model/provenance.json"));
    for index in 1..15 {
        assert!(
            names.contains(&format!("models/{index:02}/provenance.json").as_str()),
            "missing slot {index}"
        );
    }
}

#[tokio::test]
async fn a_coupled_two_model_run_is_scale_invariant_across_concurrent_workers() {
    let (fixture, _config, run_id) = multi_fixture().await;
    let (left, right) = tokio::join!(
        process(run_id.clone(), None, &fixture.services),
        process(run_id.clone(), None, &fixture.services),
    );
    let outcomes = [left.expect("left"), right.expect("right")];
    assert!(outcomes.contains(&ProcessOutcome::Computed));
    assert!(
        outcomes
            .iter()
            .all(|outcome| matches!(outcome, ProcessOutcome::Computed | ProcessOutcome::Skipped))
    );
    let record = fixture
        .runs
        .get_any(run_id)
        .await
        .expect("get")
        .expect("record");
    assert!(record.digest.is_some());
    assert_eq!(
        record
            .model_selection
            .as_ref()
            .expect("model selection")
            .models
            .len(),
        2
    );
}
