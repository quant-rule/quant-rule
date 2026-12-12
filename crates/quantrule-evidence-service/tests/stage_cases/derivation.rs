//! Strategy and portfolio derivation from the upstream stage.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use quantrule_api::{
    Digest, ErrorCode, ErrorEnvelope, PROFILE_HEADER, StageKind, StageRunDetail,
    StageSubmitResponse,
};
use quantrule_evidence_service::router;
use quantrule_service_api::derive_stage_run_id;
use tower::ServiceExt;

use crate::stage_support::{
    completed_stage, completed_stage_with, completed_strategy_stage, digest, harness, json, submit,
};
#[tokio::test]
async fn a_strategy_stage_derives_its_dataset_from_the_upstream_model_stage() {
    let harness = harness();
    let unknown = digest(b"model");
    let body = serde_json::json!({
        "kind": "strategy",
        "config_id": "cfg_valid",
        "input": {
            "kind": "model_artifact",
            "model_artifact_id": unknown,
        },
    });
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageNotFound);

    let (_, upstream) = completed_stage(&harness, &[("readings.csv", b"a\n")]).await;
    let model_artifact = upstream.artifact_id.clone();
    let mut body = serde_json::json!({
        "kind": "strategy",
        "config_id": "cfg_valid",
        "input": {
            "kind": "model_artifact",
            "model_artifact_id": model_artifact,
        },
    });
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: StageSubmitResponse = json(response).await;
    assert_eq!(
        created.stage_run_id,
        derive_stage_run_id(
            StageKind::Strategy,
            &quantrule_api::StageInput::ModelArtifact {
                model_artifact_id: model_artifact.clone(),
            },
            &digest(b"valid"),
            "model:price-core@2026-12-12",
            &Digest::sha256(b"no-image-digest"),
        )
    );
    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{}", created.stage_run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let detail: StageRunDetail = json(response).await;
    assert_eq!(detail.provenance.data_version, digest(b"candles-a"));
    assert_eq!(
        detail.provenance.model_version,
        "model:price-core@2026-12-12"
    );

    body["data_version"] = serde_json::json!(digest(b"other"));
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageInvalid);
}

#[tokio::test]
async fn a_strategy_stage_requires_the_upstream_model_version() {
    let harness = harness();
    let (_, upstream) =
        completed_stage_with(&harness, "cfg_m99", &[("readings.csv", b"a\n")]).await;
    let body = serde_json::json!({
        "kind": "strategy",
        "config_id": "cfg_valid",
        "input": {
            "kind": "model_artifact",
            "model_artifact_id": upstream.artifact_id,
        },
    });
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageInvalid);
    assert!(
        envelope.error.message.contains("model_version"),
        "{}",
        envelope.error.message
    );
}

#[tokio::test]
async fn a_portfolio_stage_derives_its_dataset_from_the_upstream_strategy_stage() {
    let harness = harness();
    let (_, model) = completed_stage(&harness, &[("readings.csv", b"a\n")]).await;
    let (_, strategy) = completed_strategy_stage(&harness, &model.artifact_id, "cfg_valid").await;
    let decisions_artifact = strategy.artifact_id.clone();

    let unknown = digest(b"missing-decisions");
    let body = serde_json::json!({
        "kind": "portfolio",
        "config_id": "cfg_valid",
        "input": {
            "kind": "decisions_artifact",
            "decisions_artifact_id": unknown,
        },
    });
    let response = submit(Arc::clone(&harness.state), "default", "portfolio", &body).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageNotFound);

    let model_artifact = model.artifact_id.clone();
    let wrong_kind = serde_json::json!({
        "kind": "portfolio",
        "config_id": "cfg_valid",
        "input": {
            "kind": "decisions_artifact",
            "decisions_artifact_id": model_artifact,
        },
    });
    let response = submit(
        Arc::clone(&harness.state),
        "default",
        "portfolio",
        &wrong_kind,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageNotFound);

    let mut body = serde_json::json!({
        "kind": "portfolio",
        "config_id": "cfg_valid",
        "input": {
            "kind": "decisions_artifact",
            "decisions_artifact_id": decisions_artifact.clone(),
        },
    });
    let response = submit(Arc::clone(&harness.state), "default", "portfolio", &body).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: StageSubmitResponse = json(response).await;
    assert_eq!(
        created.stage_run_id,
        derive_stage_run_id(
            StageKind::Portfolio,
            &quantrule_api::StageInput::DecisionsArtifact {
                decisions_artifact_id: decisions_artifact.clone(),
            },
            &digest(b"valid"),
            "model:price-core@2026-12-12",
            &Digest::sha256(b"no-image-digest"),
        )
    );
    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{}", created.stage_run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let detail: StageRunDetail = json(response).await;
    assert_eq!(detail.provenance.data_version, digest(b"candles-a"));
    assert_eq!(
        detail.provenance.model_version,
        "model:price-core@2026-12-12"
    );

    body["data_version"] = serde_json::json!(digest(b"other"));
    let response = submit(Arc::clone(&harness.state), "default", "portfolio", &body).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageInvalid);

    let mut wrong_profile = body.clone();
    wrong_profile["data_version"] = serde_json::Value::Null;
    let response = submit(
        Arc::clone(&harness.state),
        "alpha",
        "portfolio",
        &wrong_profile,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_portfolio_stage_requires_the_upstream_strategy_model_version() {
    let harness = harness();
    let (_, model) = completed_stage(&harness, &[("readings.csv", b"a\n")]).await;
    let (_, strategy) = completed_strategy_stage(&harness, &model.artifact_id, "cfg_valid").await;
    let body = serde_json::json!({
        "kind": "portfolio",
        "config_id": "cfg_m99",
        "input": {
            "kind": "decisions_artifact",
            "decisions_artifact_id": strategy.artifact_id,
        },
    });
    let response = submit(Arc::clone(&harness.state), "default", "portfolio", &body).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageInvalid);
    assert!(
        envelope.error.message.contains("model_version"),
        "{}",
        envelope.error.message
    );
}
