//! The simulation record action lists.

mod common;
mod simulation_support;

use std::sync::Arc;

use axum::http::StatusCode;
use common::{MemoryObjects, MemoryStore, json, request, state, store_bundle};
use serde_json::json;
use simulation_support::{create, windows};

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
        json!(["check", "decide"]),
        "a draft detail does not offer marking or the oracle before selection"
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
    assert_eq!(rows[0]["allowed_actions"], json!(["check", "decide"]));

    for (path, body) in [
        (
            format!("/simulation/runs/{id}/marks"),
            Some(json!({
                "chart": 0, "bar": 0, "action": "entry", "quality": "good",
                "side": "long", "note": "before selection"
            })),
        ),
        (format!("/simulation/runs/{id}/oracle"), None),
    ] {
        let (status, response) =
            request(Arc::clone(&service), "POST", &path, "default", body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(json(&response)["error"]["code"], "simulation.mark_invalid");
        assert!(
            String::from_utf8_lossy(&response).contains("no selected windows"),
            "{}",
            String::from_utf8_lossy(&response)
        );
    }

    windows(Arc::clone(&service), "default", &id).await;
    let (_, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}"),
        "default",
        None,
    )
    .await;
    assert_eq!(
        json(&body)["allowed_actions"],
        json!(["mark", "oracle", "check", "decide"]),
        "a selected run without marks offers marking and the oracle, not unmark"
    );

    let (status, _) = request(
        Arc::clone(&service),
        "POST",
        &format!("/simulation/runs/{id}/marks"),
        "default",
        Some(json!({
            "chart": 0, "bar": 80, "action": "entry", "quality": "good",
            "side": "long", "note": "after selection"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (_, body) = request(
        Arc::clone(&service),
        "GET",
        &format!("/simulation/runs/{id}"),
        "default",
        None,
    )
    .await;
    assert_eq!(
        json(&body)["allowed_actions"],
        json!(["mark", "unmark", "oracle", "check", "decide"]),
        "a selected run with a mark offers unmark"
    );
    let (_, body) = request(
        Arc::clone(&service),
        "GET",
        "/simulation/runs",
        "default",
        None,
    )
    .await;
    assert_eq!(
        json(&body)[0]["allowed_actions"],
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
