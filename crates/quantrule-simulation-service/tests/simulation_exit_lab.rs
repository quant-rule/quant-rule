//! The exit-lab route: the label set is the human marks, the check set is the
//! recorded check event, and the result is deterministic.

mod common;

use std::sync::Arc;

use axum::http::StatusCode;
use common::{MemoryObjects, MemoryStore, json, request, state, store_bundle};
use serde_json::json;

mod simulation_support;
use simulation_support::{create, windows};

/// Add one human entry mark inside the first selected window.
async fn mark_entry(state: Arc<quantrule_simulation_service::SimulationState>, id: &str) {
    let (status, body) = request(
        state,
        "POST",
        &format!("/simulation/runs/{id}/marks"),
        "default",
        Some(json!({
            "chart": 0,
            "bar": 100,
            "action": "entry",
            "quality": "good",
            "side": "long",
            "note": "the fixture entry"
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::CREATED,
        "{}",
        String::from_utf8_lossy(&body)
    );
}

#[tokio::test]
async fn the_exit_lab_compares_the_human_marks_and_the_check_event() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    windows(Arc::clone(&service), "default", &id).await;
    mark_entry(Arc::clone(&service), &id).await;

    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/exit-lab"),
        "default",
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let lab = json(&body);
    assert_eq!(lab["sim_id"], id);
    assert_eq!(lab["horizon_bars"], 60);
    assert_eq!(lab["cost_bps"], 6.0);
    assert!(lab["label_entries"].as_u64().expect("label entries") >= 1);
    assert!(lab["check_entries"].as_u64().expect("check entries") > 0);
    assert!(
        !lab["label_table"]
            .as_array()
            .expect("label table")
            .is_empty()
    );
    assert!(
        !lab["check_table"]
            .as_array()
            .expect("check table")
            .is_empty()
    );
    assert!(
        lab["claim"]
            .as_str()
            .expect("claim")
            .contains("descriptive")
    );
    assert!(
        lab["label_window"]["from"].as_str().expect("label from")
            <= lab["label_window"]["to"].as_str().expect("label to")
    );

    // The same request produces the same bytes.
    let (status, again) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/exit-lab"),
        "default",
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, again);
}

#[tokio::test]
async fn the_exit_lab_reads_the_requested_bracket() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    windows(Arc::clone(&service), "default", &id).await;

    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/exit-lab"),
        "default",
        Some(json!({
            "horizon_bars": 40,
            "target_atr": 3.0,
            "stop_atr": 1.5,
            "partial_atr": 1.0,
            "cost_bps": 2.5
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let lab = json(&body);
    assert_eq!(lab["horizon_bars"], 40);
    assert_eq!(lab["cost_bps"], 2.5);
}

#[tokio::test]
async fn the_exit_lab_refuses_an_unusable_configuration() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    windows(Arc::clone(&service), "default", &id).await;

    for body in [
        json!({"horizon_bars": 0}),
        json!({"target_atr": 0.0}),
        json!({"stop_atr": -1.0}),
        json!({"cost_bps": -0.1}),
        json!({"unexpected": 1}),
    ] {
        let (status, body) = request(
            Arc::clone(&service),
            "POST",
            &format!("/simulation/runs/{id}/exit-lab"),
            "default",
            Some(body),
        )
        .await;
        assert_eq!(
            status,
            StatusCode::BAD_REQUEST,
            "{}",
            String::from_utf8_lossy(&body)
        );
        assert_eq!(json(&body)["error"]["code"], "simulation.mark_invalid");
    }
}

#[tokio::test]
async fn the_exit_lab_needs_a_selection() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;

    let (status, body) = request(
        service,
        "POST",
        &format!("/simulation/runs/{id}/exit-lab"),
        "default",
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(json(&body)["error"]["code"], "simulation.mark_invalid");
    assert!(
        String::from_utf8_lossy(&body).contains("no selected windows"),
        "{}",
        String::from_utf8_lossy(&body)
    );
}

#[tokio::test]
async fn the_exit_lab_is_profile_scoped() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;

    let (status, body) = request(
        service,
        "POST",
        &format!("/simulation/runs/{id}/exit-lab"),
        "alpha",
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(json(&body)["error"]["code"], "simulation.not_found");
}
