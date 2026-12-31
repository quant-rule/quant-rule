//! ELPM model-service integration: flat report variant, bundle, cache identity,
//! canonical digest, shared reporting route, and no partial publication.

mod common;

use std::collections::BTreeMap;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{body_bytes, seed, state, valid_files};
use quantrule_api::{Digest, ELPM_REPORT_VIEW_SCHEMA, ElpmReportView, ModelObject, PROFILE_HEADER};
use quantrule_model_service::router;
use quantrule_service_api::{ConfigBundle, ModelBundleManifest};
use tower::ServiceExt;

fn profile() -> quantrule_api::ProfileId {
    quantrule_api::ProfileId::parse("default").expect("profile")
}

fn elpm_files(mass_scale: u64, grid_min: i32) -> BTreeMap<String, String> {
    let mut files = valid_files();
    let mut run: serde_json::Value =
        serde_json::from_str(files.get("run.json").expect("run.json")).expect("run JSON");
    run["model_id"] = serde_json::json!("model:liquidity@2026-12-31");
    run["model_timeframes"] = serde_json::json!(["5m"]);
    files.insert("run.json".to_owned(), run.to_string());
    let mut model: serde_json::Value =
        serde_json::from_str(files.get("model.json").expect("model.json")).expect("model JSON");
    model["schema"] = serde_json::json!("quantrule.model/v5");
    model["elpm"] = serde_json::json!({
        "grid": {"k_min": grid_min, "k_max": grid_min.abs(), "anchor": 100.0, "multiplier": 1.0025},
        "price_scale": 10000,
        "mass_scale": mass_scale,
        "lookback": {"1m": 3, "5m": 3, "15m": 3, "1h": 3, "4h": 3}
    });
    files.insert("model.json".to_owned(), model.to_string());
    files
}

fn add_elpm_config(
    seed: &common::Seed,
    config_id: &str,
    mass_scale: u64,
    grid_min: i32,
) -> ConfigBundle {
    let files = elpm_files(mass_scale, grid_min);
    let config = ConfigBundle {
        config_id: config_id.to_owned(),
        references: Vec::new(),
        files,
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(
            format!("{config_id}:{mass_scale}:{grid_min}").as_bytes(),
        )),
    };
    seed.data.add_config(&profile(), config.clone());
    config
}

async fn post_json(
    state: std::sync::Arc<quantrule_model_service::ModelState>,
    path: &str,
    value: serde_json::Value,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::post(path)
                .header(PROFILE_HEADER, "default")
                .header("content-type", "application/json")
                .body(Body::from(value.to_string()))
                .expect("request"),
        )
        .await
        .expect("response")
}

async fn get(
    state: std::sync::Arc<quantrule_model_service::ModelState>,
    uri: &str,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::get(uri)
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response")
}

#[tokio::test]
async fn the_public_model_object_is_the_elpm_flat_report_variant() {
    let seed = seed().await;
    add_elpm_config(&seed, "cfg_elpm", 100, -20);
    let state = state(&seed);
    let payload = serde_json::json!({
        "data_version": seed.data_version,
        "config_id": "cfg_elpm",
    });
    let response = post_json(
        std::sync::Arc::clone(&state),
        "/model/compute",
        payload.clone(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let object: ModelObject =
        serde_json::from_slice(&body_bytes(response).await).expect("model object");
    assert_eq!(object.model_version, "model:liquidity@2026-12-31");
    assert_eq!(object.timeframes, vec!["5m".to_owned()]);
    let objects = state.objects.as_ref().expect("objects");
    let bytes = objects.get(&object.object_key).await.expect("object bytes");
    assert_eq!(Digest::sha256(&bytes), object.sha256);
    let value: serde_json::Value = serde_json::from_slice(&bytes).expect("report JSON");
    let elpm = &value["flat_report"]["timeframes"][0]["elpm"];
    assert_eq!(elpm["schema"], "quantrule.elpm-flat-report/v1");
    assert_eq!(elpm["distribution_reference"], "distribution.ndjson");
    assert_eq!(elpm["readings"].as_array().expect("readings").len(), 70);
    assert_eq!(
        elpm["out_of_range"].as_array().expect("accounting").len(),
        10
    );
    assert!(elpm.get("distribution").is_none());
    assert!(elpm["readings"][0][0].is_null() || elpm["readings"][0].is_string());

    let repeat = post_json(state, "/model/compute", payload).await;
    assert_eq!(repeat.status(), StatusCode::OK);
    let repeat: ModelObject =
        serde_json::from_slice(&body_bytes(repeat).await).expect("repeat object");
    assert_eq!(repeat.object_key, object.object_key);
    assert_eq!(repeat.sha256, object.sha256);
}

#[tokio::test]
async fn the_service_bundle_lists_distribution_and_digest_covers_it() {
    let seed = seed().await;
    add_elpm_config(&seed, "cfg_elpm", 100, -20);
    let state = state(&seed);
    let request = serde_json::json!({
        "data_version": seed.data_version,
        "config_id": "cfg_elpm",
    });
    let response = post_json(
        std::sync::Arc::clone(&state),
        "/internal/v1/model/bundle",
        request.clone(),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let manifest: ModelBundleManifest =
        serde_json::from_slice(&body_bytes(response).await).expect("manifest");
    let names: Vec<&str> = manifest
        .artifacts
        .iter()
        .map(|artifact| artifact.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec![
            "distribution.ndjson",
            "events.csv",
            "provenance.json",
            "readings.csv"
        ]
    );
    let prefix = manifest
        .manifest_key
        .strip_suffix("/manifest.json")
        .expect("prefix");
    let objects = state.objects.as_ref().expect("objects");
    let distribution = objects
        .get(&format!("{prefix}/distribution.ndjson"))
        .await
        .expect("distribution");
    assert!(!distribution.is_empty());
    let distribution_ref = manifest
        .artifacts
        .iter()
        .find(|artifact| artifact.name == "distribution.ndjson")
        .expect("distribution ref");
    assert_eq!(Digest::sha256(&distribution), distribution_ref.sha256);

    let refs: Vec<quantrule_api::ArtifactRef> = manifest
        .artifacts
        .iter()
        .map(|artifact| quantrule_api::ArtifactRef {
            name: artifact.name.clone(),
            bytes: artifact.bytes,
            sha256: artifact.sha256.clone(),
        })
        .collect();
    let digest = quantrule_service_api::manifest::canonical_digest(&refs);
    let without_distribution: Vec<_> = refs
        .iter()
        .filter(|artifact| artifact.name != "distribution.ndjson")
        .cloned()
        .collect();
    assert_ne!(
        digest,
        quantrule_service_api::manifest::canonical_digest(&without_distribution)
    );
    let mut changed = refs.clone();
    changed
        .iter_mut()
        .find(|artifact| artifact.name == "distribution.ndjson")
        .expect("distribution")
        .sha256 = Digest::sha256(b"different distribution");
    assert_ne!(
        digest,
        quantrule_service_api::manifest::canonical_digest(&changed)
    );

    let repeat = post_json(state.clone(), "/internal/v1/model/bundle", request).await;
    assert_eq!(repeat.status(), StatusCode::OK);
    let repeat: ModelBundleManifest =
        serde_json::from_slice(&body_bytes(repeat).await).expect("repeat manifest");
    assert_eq!(repeat, manifest);
    assert_eq!(repeat.artifact_id(), manifest.artifact_id());
}

#[tokio::test]
async fn elpm_config_changes_move_the_bundle_key() {
    let seed = seed().await;
    add_elpm_config(&seed, "cfg_elpm_a", 100, -20);
    add_elpm_config(&seed, "cfg_elpm_b", 200, -20);
    add_elpm_config(&seed, "cfg_elpm_c", 100, -21);
    let state = state(&seed);
    let mut manifests = Vec::new();
    for config_id in ["cfg_elpm_a", "cfg_elpm_b", "cfg_elpm_c"] {
        let response = post_json(
            std::sync::Arc::clone(&state),
            "/internal/v1/model/bundle",
            serde_json::json!({"data_version": seed.data_version, "config_id": config_id}),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let manifest: ModelBundleManifest =
            serde_json::from_slice(&body_bytes(response).await).expect("manifest");
        manifests.push(manifest);
    }
    assert_ne!(manifests[0].manifest_key, manifests[1].manifest_key);
    assert_ne!(manifests[0].manifest_key, manifests[2].manifest_key);
    assert_ne!(manifests[1].manifest_key, manifests[2].manifest_key);
}

#[tokio::test]
async fn the_shared_elpm_report_route_serves_available_and_unavailable_bars() {
    let seed = seed().await;
    add_elpm_config(&seed, "cfg_elpm", 100, -20);
    let state = state(&seed);
    let uri = format!(
        "/model/elpm/report?data_version={}&config_id=cfg_elpm&timeframe=5m",
        seed.data_version
    );
    let response = get(std::sync::Arc::clone(&state), &uri).await;
    assert_eq!(response.status(), StatusCode::OK);
    let view: ElpmReportView = serde_json::from_slice(&body_bytes(response).await).expect("report");
    assert_eq!(view.schema, ELPM_REPORT_VIEW_SCHEMA);
    assert_eq!(view.model_version, "model:liquidity@2026-12-31");
    assert_eq!(view.data_version, seed.data_version);
    assert_eq!(view.timeframe, "5m");
    assert_eq!(view.lookback, 3);
    assert!(view.available);
    assert_eq!(view.readings.len(), 70);
    assert_eq!(view.out_of_range.len(), 10);
    assert!(view.readings.iter().all(|field| field.mass_units.is_some()));
    assert!(!view.distribution.is_empty());
    assert!(view.grid.grid_hash.starts_with("sha256:"));
    assert!(
        view.distribution
            .iter()
            .all(|row| row.pressure_mass_units != "0")
    );
    let repeat = get(state.clone(), &uri).await;
    assert_eq!(repeat.status(), StatusCode::OK);
    let repeat: ElpmReportView =
        serde_json::from_slice(&body_bytes(repeat).await).expect("repeat report");
    assert_eq!(repeat, view);

    let early = format!("{uri}&bar=0");
    let response = get(state, &early).await;
    assert_eq!(response.status(), StatusCode::OK);
    let early: ElpmReportView =
        serde_json::from_slice(&body_bytes(response).await).expect("early report");
    assert!(!early.available);
    assert_eq!(early.unavailable_reason_code, Some(1));
    assert!(early.distribution_coverage_code.is_none());
    assert!(
        early
            .readings
            .iter()
            .all(|field| field.mass_units.is_none())
    );
    assert!(
        early
            .out_of_range
            .iter()
            .all(|field| field.mass_units.is_none())
    );
    assert!(early.distribution.is_empty());
}

#[tokio::test]
async fn the_retired_elpm_line_is_refused_while_liquidity_runs_without_elpm() {
    let seed = seed().await;
    let state = state(&seed);
    let before: Vec<String> = seed.objects.keys();
    let refused = post_json(
        state.clone(),
        "/internal/v1/model/bundle",
        serde_json::json!({
            "data_version": seed.data_version,
            "config_id": "cfg_valid",
            "model_id": "model:liquidation-pressure@2026-12-20",
        }),
    )
    .await;
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(refused).await).expect("utf8");
    assert!(text.contains("config.invalid"), "{text}");
    let mut after_refused: Vec<String> = seed.objects.keys();
    let mut before = before;
    before.sort();
    after_refused.sort();
    assert_eq!(
        after_refused, before,
        "a refused bundle must not publish an artifact"
    );

    let accepted = post_json(
        state,
        "/internal/v1/model/bundle",
        serde_json::json!({
            "data_version": seed.data_version,
            "config_id": "cfg_valid",
            "model_id": "model:liquidity@2026-12-31",
        }),
    )
    .await;
    assert_eq!(accepted.status(), StatusCode::OK);
}
