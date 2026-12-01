//! The simulation record action lists.

mod common;
mod simulation_support;

use std::sync::Arc;

use axum::http::StatusCode;
use common::{MemoryObjects, MemoryStore, json, request, state, store_bundle};
use serde_json::json;
use simulation_support::create;

#[tokio::test]
async fn allowed_actions_follow_the_simulation_state() {
    let store = Arc::new(MemoryStore::default());
    let objects = Arc::new(MemoryObjects::default());
    let fixture = store_bundle(&objects, 40).await;
    let service = state(store, objects);
    let id = create(Arc::clone(&service), "default", &fixture).await;

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        json(&body)["allowed_actions"],
        json!(["mark", "unmark", "oracle", "check", "decide"]),
        "an undecided detail keeps marking, the oracle, the check, and the decision"
    );

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        "/simulation/runs",
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let rows = json(&body);
    assert_eq!(
        rows[0]["allowed_actions"],
        json!(["mark", "unmark", "oracle", "check", "decide"])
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

    let (status, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        json(&body)["allowed_actions"],
        json!(["check"]),
        "a decided detail keeps the stored check readable"
    );

    let (status, body) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/archive"),
        "default",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json(&body)["allowed_actions"], json!(["check"]));
}
