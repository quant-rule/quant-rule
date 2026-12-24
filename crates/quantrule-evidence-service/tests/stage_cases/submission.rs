//! Stage submission, validation, and profile-scoping cases.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use quantrule_api::{
    Digest, ErrorCode, ErrorEnvelope, PROFILE_HEADER, StageKind, StageRunDetail, StageRunSummary,
    StageState, StageSubmitResponse,
};
use quantrule_evidence_service::router;
use quantrule_service_api::derive_stage_run_id;
use tower::ServiceExt;

use crate::stage_support::{completed_stage, digest, harness, json, model_body, submit};
#[tokio::test]
async fn a_model_stage_is_content_addressed_queued_and_listed() {
    let harness = harness();
    let data_version = digest(b"candles-a");
    let body = model_body(&data_version);
    let response = submit(Arc::clone(&harness.state), "default", "model", &body).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: StageSubmitResponse = json(response).await;
    assert!(created.created);
    assert_eq!(created.state, StageState::Queued);
    assert_eq!(
        harness.data.reference_ids(
            &quantrule_api::ProfileId::parse("default").expect("profile"),
            &data_version.to_string()
        ),
        vec![format!("stage:{}", created.stage_run_id)]
    );
    assert_eq!(
        created.stage_run_id,
        derive_stage_run_id(
            StageKind::Model,
            &quantrule_api::StageInput::DataVersion {
                data_version: data_version.clone(),
            },
            &digest(b"valid"),
            "model:price-core@2026-12-12",
            &Digest::sha256(b"no-image-digest"),
        )
    );

    let response = submit(Arc::clone(&harness.state), "default", "model", &body).await;
    assert_eq!(response.status(), StatusCode::OK);
    let existing: StageSubmitResponse = json(response).await;
    assert!(!existing.created);
    assert_eq!(existing.stage_run_id, created.stage_run_id);

    let messages = harness.queue.messages();
    assert_eq!(messages.len(), 2);
    for (key, payload) in &messages {
        assert_eq!(key, "stage.requested");
        let value: serde_json::Value = serde_json::from_slice(payload).expect("payload");
        assert_eq!(value["v"], serde_json::json!(1));
        assert_eq!(value["type"], serde_json::json!("stage.requested"));
        assert_eq!(value["payload"], serde_json::json!({}));
        assert_eq!(
            value["stage_run_id"].as_str(),
            Some(created.stage_run_id.to_string().as_str())
        );
        assert_eq!(
            value.as_object().map(serde_json::Map::len),
            Some(4),
            "a stage message carries the envelope and the stage id only"
        );
    }

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get("/stages/runs?kind=model&status=queued&limit=10")
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let listed: Vec<StageRunSummary> = json(response).await;
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].stage_run_id, created.stage_run_id);
    assert_eq!(listed[0].state, StageState::Queued);
    assert!(!listed[0].evidence);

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
    assert_eq!(detail.state, StageState::Queued);
    assert_eq!(
        detail.provenance.model_version,
        "model:price-core@2026-12-12"
    );
    assert_eq!(detail.provenance.data_version, data_version);
    assert_eq!(detail.owner, "default");
    assert!(!detail.evidence);
    assert!(detail.artifact.is_none());
    let text = serde_json::to_string(&detail).expect("detail");
    assert!(!text.contains("\"run_id\""));
    assert!(!text.contains("canonical"));
}

#[tokio::test]
async fn a_stage_is_profile_scoped_and_never_readable_as_a_run() {
    let harness = harness();
    let data_version = digest(b"candles-a");
    let response = submit(
        Arc::clone(&harness.state),
        "default",
        "model",
        &model_body(&data_version),
    )
    .await;
    let created: StageSubmitResponse = json(response).await;

    for (profile, expected) in [
        ("alpha", StatusCode::NOT_FOUND),
        ("default", StatusCode::OK),
    ] {
        let response = router(Arc::clone(&harness.state))
            .oneshot(
                Request::get(format!("/stages/runs/{}", created.stage_run_id))
                    .header(PROFILE_HEADER, profile)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), expected, "{profile}");
    }

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/runs/{}", created.stage_run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::RunNotFound);
}

#[tokio::test]
async fn a_v5_config_is_refused_before_a_strategy_stage_is_queued() {
    let harness = harness();
    let (_, upstream) = completed_stage(&harness, &[("readings.csv", b"a\n")]).await;
    let body = serde_json::json!({
        "kind": "strategy",
        "config_id": "cfg_v5",
        "input": {
            "kind": "model_artifact",
            "model_artifact_id": upstream.artifact_id,
        },
    });
    let queued = harness.queue.messages().len();
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageInvalid);
    assert!(
        envelope.error.message.contains("quantrule.run/v4"),
        "{}",
        envelope.error.message
    );
    assert_eq!(
        harness.queue.messages().len(),
        queued,
        "a refused v5 stage was queued"
    );
}

#[tokio::test]
async fn the_submission_validates_the_config_dataset_kind_and_provenance() {
    let harness = harness();
    let data_version = digest(b"candles-a");

    let mut missing_dataset = model_body(&digest(b"missing"));
    missing_dataset["input"]["data_version"] = serde_json::json!(digest(b"missing"));
    let response = submit(
        Arc::clone(&harness.state),
        "default",
        "model",
        &missing_dataset,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::DatasetNotFound);

    let mut invalid_config = model_body(&data_version);
    invalid_config["config_id"] = serde_json::json!("cfg_invalid");
    let response = submit(
        Arc::clone(&harness.state),
        "default",
        "model",
        &invalid_config,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::ConfigInvalid);

    let response = submit(
        Arc::clone(&harness.state),
        "default",
        "strategy",
        &model_body(&data_version),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageInvalid);

    let mut wrong_hash = model_body(&data_version);
    wrong_hash["config_hash"] = serde_json::json!(digest(b"forged"));
    let response = submit(Arc::clone(&harness.state), "default", "model", &wrong_hash).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let mut wrong_version = model_body(&data_version);
    wrong_version["model_version"] = serde_json::json!("M9.9");
    let response = submit(
        Arc::clone(&harness.state),
        "default",
        "model",
        &wrong_version,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    let mut mismatched_input = model_body(&data_version);
    mismatched_input["data_version"] = serde_json::json!(digest(b"other"));
    let response = submit(
        Arc::clone(&harness.state),
        "default",
        "model",
        &mismatched_input,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
