//! Run notes and tags.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{Digest, RunAnnotation, RunAnnotations, SubmitRunResponse};
use research_routes_support::{harness, send, succeed_seeded};

#[tokio::test]
async fn annotations_append_and_list_newest_first() {
    let harness = harness();
    let run_id = succeed_seeded(
        &harness,
        b"annotation run",
        Vec::new(),
        Digest::sha256(b"digest"),
    )
    .await;
    let path = format!("/runs/{run_id}/annotations");

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &path,
        Some(serde_json::json!({"note": "  the retest held  ", "tags": ["b", "a", "b"]})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let first: RunAnnotation =
        serde_json::from_slice(&body_bytes(response).await).expect("annotation");
    assert_eq!(first.version, 1);
    assert_eq!(first.note, "the retest held");
    assert_eq!(first.tags, vec!["a", "b"]);

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &path,
        Some(serde_json::json!({"note": "", "tags": ["reviewed"]})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let response = send(harness.state.clone(), "default", Method::GET, &path, None).await;
    assert_eq!(response.status(), StatusCode::OK);
    let history: RunAnnotations =
        serde_json::from_slice(&body_bytes(response).await).expect("history");
    assert_eq!(history.versions.len(), 2);
    assert_eq!(history.versions[0].version, 2);
    assert_eq!(history.versions[1].version, 1);
}

#[tokio::test]
async fn annotations_require_a_visible_run_and_a_nonempty_body() {
    let harness = harness();
    let missing = format!("/runs/{}/annotations", Digest::sha256(b"missing"));
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &missing,
        Some(serde_json::json!({"note": "unknown"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let run_id = succeed_seeded(
        &harness,
        b"validation run",
        Vec::new(),
        Digest::sha256(b"d2"),
    )
    .await;
    let path = format!("/runs/{run_id}/annotations");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &path,
        Some(serde_json::json!({"note": "  ", "tags": []})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &path,
        Some(serde_json::json!({"note": "x".repeat(4_001)})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn annotations_are_profile_scoped() {
    let harness = harness();
    let response = send(
        harness.state.clone(),
        "alpha",
        Method::POST,
        "/runs",
        Some(serde_json::json!({
            "data_version": harness.data_version.to_string(),
            "config_id": "cfg_full"
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let submitted: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");
    let path = format!("/runs/{}/annotations", submitted.run_id);
    let response = send(
        harness.state.clone(),
        "alpha",
        Method::POST,
        &path,
        Some(serde_json::json!({"note": "alpha note"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let response = send(harness.state.clone(), "default", Method::GET, &path, None).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
