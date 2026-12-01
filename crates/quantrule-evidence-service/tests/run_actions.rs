//! The run record action lists.

mod common;
mod runs_support;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::body_bytes;
use quantrule_api::{PROFILE_HEADER, SubmitRunResponse};
use quantrule_evidence_service::runs::MemoryRuns;
use quantrule_evidence_service::{EvidenceState, router};
use runs_support::{finished_run, harness, seed, state_with, submit};
use std::sync::Arc;
use tower::ServiceExt;

async fn get_run(state: Arc<EvidenceState>, id: &str) -> serde_json::Value {
    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{id}"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_slice(&body_bytes(response).await).expect("detail")
}

async fn list_json(state: Arc<EvidenceState>, path: &str) -> Vec<serde_json::Value> {
    let response = router(state)
        .oneshot(
            Request::get(path)
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_slice(&body_bytes(response).await).expect("list")
}

#[tokio::test]
async fn allowed_actions_follow_the_run_state() {
    let (state, _queue) = harness().await;
    let (data_version, config_id, _) = seed();
    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    let created: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");

    let detail = get_run(Arc::clone(&state), &created.run_id.to_string()).await;
    assert_eq!(
        detail["allowed_actions"],
        serde_json::json!(["cancel"]),
        "a queued detail offers cancel only"
    );
    let rows = list_json(Arc::clone(&state), "/runs").await;
    assert_eq!(
        rows[0]["allowed_actions"],
        serde_json::json!(["cancel", "archive"]),
        "a queued history row offers cancel and archive"
    );

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post(format!("/runs/{}/cancel", created.run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let detail: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(
        detail["allowed_actions"],
        serde_json::json!([]),
        "a cancelled detail offers neither cancel nor fetch"
    );

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post(format!("/runs/{}/archive", created.run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let archived: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("summary");
    assert_eq!(
        archived["allowed_actions"],
        serde_json::json!(["erase"]),
        "an archived cancelled run is erasable"
    );
    let rows = list_json(Arc::clone(&state), "/runs?include_archived=true").await;
    assert_eq!(rows[0]["allowed_actions"], serde_json::json!(["erase"]));
}

#[tokio::test]
async fn a_succeeded_run_publishes_fetch_and_never_erase() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _digest, _bytes) = finished_run(&runs, &objects).await;
    let state = state_with(runs, objects);

    let detail = get_run(Arc::clone(&state), &id).await;
    assert_eq!(
        detail["allowed_actions"],
        serde_json::json!(["fetch"]),
        "a succeeded detail fetches its verified artifacts"
    );
    let rows = list_json(Arc::clone(&state), "/runs").await;
    assert_eq!(
        rows[0]["allowed_actions"],
        serde_json::json!(["fetch", "archive"])
    );

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post(format!("/runs/{id}/archive"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let archived: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("summary");
    assert_eq!(
        archived["allowed_actions"],
        serde_json::json!(["fetch"]),
        "an archived succeeded run is evidence and offers no erase"
    );
}
