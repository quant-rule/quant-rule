//! Research route acceptance of run v5 configs and referenced config filenames.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{
    ErrorCode, ErrorEnvelope, ImprovementPartition, ImprovementRunDetail, ImprovementRunState,
    ImprovementTier,
};
use research_routes_support::{
    config_with_custom_filenames, create_body, harness, profile, send, v5_config,
};

#[tokio::test]
async fn research_create_and_submit_accept_a_v5_fold_config_with_custom_data_filename() {
    let harness = harness();
    harness.data.add_config(
        &profile("default"),
        v5_config("cfg_v5_fold", b"v5 fold", "prices.json", false),
    );
    let mut body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    body["config_id"] = serde_json::json!("cfg_v5_fold");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let detail: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{}/submit", detail.improvement_id),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let submitted: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(response).await).expect("submitted");
    assert_eq!(submitted.state, ImprovementRunState::Submitted);
    assert!(submitted.pipeline_run_id.is_some());
    assert_eq!(harness.queue.messages().len(), 1);
}

#[tokio::test]
async fn research_submit_propagates_a_v5_model_artifact_reference() {
    let harness = harness();
    harness.data.add_config(
        &profile("default"),
        v5_config("cfg_v5_model", b"v5 model", "data.json", true),
    );
    let mut body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    body["config_id"] = serde_json::json!("cfg_v5_model");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let detail: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{}/submit", detail.improvement_id),
        None,
    )
    .await;
    // The harness has no stage store; reaching the promoted-run stage lookup
    // proves the v5 model artifact id was propagated instead of staying None.
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let envelope: ErrorEnvelope =
        serde_json::from_slice(&body_bytes(response).await).expect("error");
    assert_eq!(envelope.error.code, ErrorCode::Internal);
    assert!(
        envelope
            .error
            .message
            .contains("no stage store is configured")
    );
}

#[tokio::test]
async fn research_create_and_submit_follow_run_json_data_and_execution_filenames() {
    let harness = harness();
    harness.data.add_config(
        &profile("default"),
        config_with_custom_filenames(
            "cfg_custom",
            b"custom filenames",
            "prices.json",
            "fills.json",
            "2018-01-01",
            "2020-12-31",
        ),
    );
    let mut body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    body["config_id"] = serde_json::json!("cfg_custom");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let detail: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{}/submit", detail.improvement_id),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    assert_eq!(harness.queue.messages().len(), 1);
}
