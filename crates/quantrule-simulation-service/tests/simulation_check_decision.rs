//! A decided simulation is terminal and refuses a later check write.

mod common;
mod simulation_support;

use std::sync::Arc;

use axum::http::StatusCode;
use common::{MemoryObjects, MemoryStore, json, request, state, store_bundle};
use serde_json::json;
use simulation_support::{create, windows};

#[tokio::test]
async fn a_decided_simulation_refuses_a_later_check_run() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;
    windows(Arc::clone(&service), "default", &id).await;
    let (status, first) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/check"),
        "default",
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "{}",
        String::from_utf8_lossy(&first)
    );
    let (status, _) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/decision"),
        "default",
        Some(json!({"decision": "stop", "note": "no edge"})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, refused) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/check"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(String::from_utf8_lossy(&refused).contains("simulation.locked"));
    let (status, stored) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}/check"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json(&stored), json(&first));
}
