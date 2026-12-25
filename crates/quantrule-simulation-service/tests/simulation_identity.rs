//! The simulation identity and partition contract.
//!
//! A run records the bundle's data, model, and registry version, and it may
//! read only the declared `strategy_dev` 2018–2022 partition. The tests use the
//! in-memory repository and object store, so they need no database.

mod common;

use std::sync::Arc;

use axum::http::StatusCode;
use common::{
    Fixture, MemoryObjects, MemoryStore, json, request, state, store_bundle, store_bundle_variant,
};
use quantrule_simulation_service::store::SimulationStore;
use serde_json::json;

fn create_body(fixture: &Fixture) -> serde_json::Value {
    json!({
        "premise": "A fib level test needs a close back on the entry side",
        "bundle": fixture.digest.to_string(),
        "inputs": "EMA stack and RSI zone",
        "seed": 0,
        "criteria": "min_events=30; mean net > 0; hit rate > 0.5"
    })
}

async fn create(
    state: Arc<quantrule_simulation_service::SimulationState>,
    profile: &str,
    fixture: &Fixture,
) -> String {
    let (status, body) = request(
        state,
        "POST",
        "/simulation/runs",
        profile,
        Some(create_body(fixture)),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&body)
    );
    json(&body)["sim_id"].as_str().expect("sim_id").to_owned()
}

#[tokio::test]
async fn a_bundle_from_another_model_is_refused() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle_variant(&objects, 40, |body| {
        body["provenance"]["model_version"] = json!("M9.9");
    })
    .await;
    let service = state(store, objects);
    let (status, body) = request(
        service,
        "POST",
        "/simulation/runs",
        "default",
        Some(create_body(&fixture)),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body = String::from_utf8_lossy(&body);
    assert!(body.contains("simulation.mark_invalid"), "{body}");
    assert!(body.contains("M9.9"), "{body}");
}

#[tokio::test]
async fn a_legacy_identity_is_refused() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle_variant(&objects, 40, |body| {
        body["provenance"]["model_version"] = json!("model:price-core@2026-12-13");
        body["provenance"]["registry_version"] = json!("2026-12-20.1");
    })
    .await;
    let service = state(store, objects);
    let (status, body) = request(
        service,
        "POST",
        "/simulation/runs",
        "default",
        Some(create_body(&fixture)),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body = String::from_utf8_lossy(&body);
    assert!(body.contains("simulation.mark_invalid"), "{body}");
    assert!(body.contains("model:price-core@2026-12-13"), "{body}");
}

#[tokio::test]
async fn a_bundle_without_registry_identity_is_refused() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle_variant(&objects, 40, |body| {
        body["provenance"]
            .as_object_mut()
            .expect("provenance")
            .remove("registry_version");
    })
    .await;
    let service = state(store, objects);
    let (status, body) = request(
        service,
        "POST",
        "/simulation/runs",
        "default",
        Some(create_body(&fixture)),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body = String::from_utf8_lossy(&body);
    assert!(body.contains("registry_version"), "{body}");
}

#[tokio::test]
async fn a_bundle_covering_2025_is_refused() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle_variant(&objects, 40, |body| {
        let bars = body["bars"].as_array_mut().expect("bars");
        bars.last_mut().expect("last bar")["timestamp"] = json!(1_748_736_000_i64);
    })
    .await;
    let service = state(store, objects);
    let (status, body) = request(
        service,
        "POST",
        "/simulation/runs",
        "default",
        Some(create_body(&fixture)),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let body = String::from_utf8_lossy(&body);
    assert!(body.contains("strategy_dev"), "{body}");
    assert!(body.contains("2025"), "{body}");
}

#[tokio::test]
async fn the_run_detail_names_the_bundle_identity() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    let (status, body) = request(
        service,
        "GET",
        &format!("/simulation/runs/{id}"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let detail = json(&body);
    assert_eq!(detail["data_version"], "fixture-btcusdt-15m");
    assert_eq!(detail["model_version"], "model:price-core@2026-12-25");
    assert_eq!(detail["registry_version"], "2026-12-25.1");
    assert_eq!(detail["partition"], "strategy_dev");
}

#[tokio::test]
async fn prose_criteria_default_to_the_declared_partition() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle_variant(&objects, 40, |body| {
        for (index, event) in body["events"]
            .as_array_mut()
            .expect("events")
            .iter_mut()
            .enumerate()
        {
            let bar = 300 + index;
            event["occurred_bar"] = json!(bar);
            event["available_bar"] = json!(bar);
        }
    })
    .await;
    let service = state(Arc::clone(&store), Arc::clone(&objects));
    let id = create(Arc::clone(&service), "default", &fixture).await;
    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/windows"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        json(&body).as_array().expect("windows").is_empty(),
        "a label window must not select a 2020 event"
    );

    let fixture = store_bundle(&objects, 40).await;
    let id = create(Arc::clone(&service), "default", &fixture).await;
    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/windows"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let (status, body) = request(
        service,
        "POST",
        &format!("/simulation/runs/{id}/check"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let profile = quantrule_api::ProfileId::parse("default").expect("profile");
    let run = store.get(profile, id).await.expect("get run").expect("run");
    assert_eq!(run.check_config.from_text, "2020-01-01T00:00:00Z");
    assert_eq!(run.check_config.to_text, "2022-12-31T23:59:59Z");
}
