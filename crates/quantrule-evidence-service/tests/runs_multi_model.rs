//! Multi-model and strategy-selection run submission cases.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::body_bytes;
use quantrule_api::{PROFILE_HEADER, RunDetail, SubmitRunResponse};
use quantrule_evidence_service::router;
use std::sync::Arc;
use tower::ServiceExt;

mod runs_support;
use runs_support::*;

#[tokio::test]
async fn a_multi_model_submission_records_the_joined_model_selection() {
    let (state, _queue) = harness().await;
    let data_version = digest(b"candles-a");
    let response = submit(Arc::clone(&state), "default", &data_version, "cfg_multi").await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");
    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{}", created.run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let detail: RunDetail = serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(
        detail.provenance.model_version,
        "model:trend@2026-12-17,model:volatility@2026-12-17"
    );
}

#[tokio::test]
async fn a_multi_model_submission_rejects_a_model_outside_the_selection() {
    let (state, queue) = harness().await;
    let data_version = digest(b"candles-a");
    let response = submit(state, "default", &data_version, "cfg_multi_bad").await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("not in the models selection"), "{text}");
    assert!(queue.messages().is_empty());
}

#[tokio::test]
async fn a_multi_model_submission_rejects_a_legacy_strategy() {
    let (state, queue) = harness().await;
    let data_version = digest(b"candles-a");
    let response = submit(state, "default", &data_version, "cfg_multi_legacy").await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(
        text.contains("requires a quantrule.strategy/v12 selection"),
        "{text}"
    );
    assert!(queue.messages().is_empty());
}

#[tokio::test]
async fn a_missing_strategy_file_is_refused() {
    let (state, queue) = harness().await;
    let data_version = digest(b"candles-a");
    let response = submit(
        state,
        "default",
        &data_version,
        "cfg_multi_missing_strategy",
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("no strategy file"), "{text}");
    assert!(queue.messages().is_empty());
}

#[tokio::test]
async fn a_single_model_v12_selection_requires_an_accepted_baseline() {
    let (state, queue) = harness().await;
    let data_version = digest(b"candles-a");
    let response = submit(state, "default", &data_version, "cfg_v12_single_unknown").await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("model-baseline-unknown"), "{text}");
    assert!(queue.messages().is_empty());
}

#[tokio::test]
async fn a_single_model_v12_selection_with_an_accepted_baseline_is_accepted() {
    let (state, _queue) = harness().await;
    let data_version = digest(b"candles-a");
    let response = submit(
        Arc::clone(&state),
        "default",
        &data_version,
        "cfg_v12_single_valid",
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");
    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{}", created.run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let detail: RunDetail = serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(detail.provenance.model_version, "model:trend@2026-12-17");
}

#[tokio::test]
async fn a_multi_model_submission_requires_every_baseline_reference() {
    let (state, queue) = harness().await;
    let data_version = digest(b"candles-a");
    for (config_id, expected) in [
        ("cfg_multi_missing_baseline", "model-baseline-missing"),
        ("cfg_multi_unknown_baseline", "model-baseline-unknown"),
        ("cfg_multi_mismatched_baseline", "model-baseline-mismatch"),
    ] {
        let response = submit(Arc::clone(&state), "default", &data_version, config_id).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{config_id}");
        let text = String::from_utf8(body_bytes(response).await).expect("utf8");
        assert!(text.contains(expected), "{config_id}: {text}");
    }
    assert!(queue.messages().is_empty());
}
