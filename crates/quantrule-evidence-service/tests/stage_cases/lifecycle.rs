//! Stage lifecycle, failure, cancellation, actions, and deletion cases.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use quantrule_api::{
    ArtifactRef, Digest, ErrorCode, ErrorEnvelope, PROFILE_HEADER, ProfileId, StageArtifact,
    StageRunDetail, StageState, StageSubmitResponse,
};
use quantrule_evidence_service::router;
use quantrule_evidence_service::stage::StageStore;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_service_api::{StageArtifactReferenceKind, StageComputed, StageManifest};
use tower::ServiceExt;

use super::support::{stage_json, stage_list};
use crate::common::body_bytes;
use crate::stage_support::{completed_stage, digest, harness, json, model_body, submit};
#[tokio::test]
async fn the_internal_lifecycle_records_a_verified_artifact() {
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
    let id = created.stage_run_id.to_string();

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::post(format!("/internal/v1/stages/{id}/claim"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "stage_run_id": id,
                        "redelivered": false,
                        "holder": "stage-route-test",
                        "continuation": null,
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let claim: quantrule_service_api::StageClaimOutcome = json(response).await;
    let quantrule_service_api::StageClaimOutcome::Claimed(claim) = claim else {
        panic!("the stage was not claimed");
    };
    let lease_term = claim.lease_term;

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{id}"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let detail: StageRunDetail = json(response).await;
    let bytes = b"{\"coverage\":1}".to_vec();
    let file = ArtifactRef {
        name: "results.json".to_owned(),
        bytes: bytes.len() as u64,
        sha256: Digest::sha256(&bytes),
    };
    let artifact = StageArtifact::from_files(vec![file.clone()]).expect("artifact");
    let manifest = StageManifest::new(
        detail.stage_run_id.clone(),
        detail.kind,
        detail.config_id.clone(),
        &detail.provenance,
        detail.input.clone(),
        artifact.files.clone(),
    )
    .expect("manifest");
    harness
        .objects
        .put(&StageManifest::blob_key(&file.sha256), bytes)
        .await
        .expect("blob");
    harness
        .objects
        .put(
            &StageManifest::term_key(&detail.stage_run_id, lease_term),
            manifest.to_bytes().expect("bytes"),
        )
        .await
        .expect("manifest");

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::post(format!("/internal/v1/stages/{id}/computed"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_string(&StageComputed {
                        lease_term,
                        stage_run_id: detail.stage_run_id.clone(),
                        artifact: artifact.clone(),
                    })
                    .expect("body"),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let record: quantrule_service_api::StageRecord = json(response).await;
    assert_eq!(record.state, StageState::Succeeded);
    assert_eq!(record.artifact, Some(artifact.clone()));
    assert_eq!(record.attempts, 1);
    assert_eq!(record.provenance, detail.provenance);
    assert!(!record.detail().evidence);

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{id}/artifacts"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let exposed: StageArtifact = json(response).await;
    assert_eq!(exposed, artifact);
}

#[tokio::test]
async fn the_internal_failure_route_records_the_failure() {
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
    let id = created.stage_run_id.to_string();
    let quantrule_service_api::StageClaimOutcome::Claimed(claimed) = harness
        .stages
        .claim(id.clone(), "stage-route-test".to_owned(), None)
        .await
        .expect("claim")
    else {
        panic!("the stage was not claimed");
    };
    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::post(format!("/internal/v1/stages/{id}/failed"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::to_string(&quantrule_service_api::StageFailed {
                        stage_run_id: created.stage_run_id.clone(),
                        lease_term: claimed.lease_term,
                        error: "the model failed".to_owned(),
                    })
                    .expect("body"),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let record: quantrule_service_api::StageRecord = json(response).await;
    assert_eq!(record.state, StageState::Failed);
    assert_eq!(record.error.as_deref(), Some("the model failed"));
    assert!(record.artifact.is_none());
}

#[tokio::test]
async fn artifacts_are_exposed_only_after_success_and_cancellation_is_idempotent() {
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
    let id = created.stage_run_id.to_string();

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{id}/artifacts"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::post(format!("/stages/runs/{id}/cancel"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let cancelled: StageRunDetail = json(response).await;
    assert_eq!(cancelled.state, StageState::Cancelled);
    let cancel = harness
        .queue
        .messages()
        .into_iter()
        .filter(|(key, _)| key == "stage.cancelled")
        .collect::<Vec<_>>();
    assert_eq!(cancel.len(), 1);
    let value: serde_json::Value = serde_json::from_slice(&cancel[0].1).expect("payload");
    assert_eq!(value["v"], serde_json::json!(1));
    assert_eq!(value["type"], serde_json::json!("stage.cancelled"));
    assert_eq!(value["payload"], serde_json::json!({}));
    assert_eq!(value["stage_run_id"].as_str(), Some(id.as_str()));
    assert_eq!(value.as_object().map(serde_json::Map::len), Some(4));

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::post(format!("/stages/runs/{id}/cancel"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn a_non_owner_stage_detail_redacts_the_owner_and_hides_cancel() {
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
    let id = created.stage_run_id.to_string();
    let response = submit(
        Arc::clone(&harness.state),
        "alpha",
        "model",
        &model_body(&data_version),
    )
    .await;
    let shared: StageSubmitResponse = json(response).await;
    assert_eq!(shared.stage_run_id.to_string(), id);
    assert!(!shared.created, "the second profile joins the shared stage");

    let owner = stage_json(Arc::clone(&harness.state), &id).await;
    assert_eq!(owner["owner"], "default");
    assert!(
        owner["allowed_actions"]
            .as_array()
            .expect("owner actions")
            .iter()
            .any(|action| action == "cancel"),
        "the owner can cancel"
    );

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{id}"))
                .header(PROFILE_HEADER, "alpha")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let detail: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(
        detail["owner"], "alpha",
        "a non-owner sees its own profile, not the submitter"
    );
    let actions = detail["allowed_actions"].as_array().expect("actions");
    assert!(
        !actions.iter().any(|action| action == "cancel"),
        "a non-owner must not be offered cancel: {actions:?}"
    );
    assert!(actions.iter().any(|action| action == "delete"));

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get("/stages/runs")
                .header(PROFILE_HEADER, "alpha")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let rows: Vec<serde_json::Value> =
        serde_json::from_slice(&body_bytes(response).await).expect("list");
    let row = rows
        .iter()
        .find(|row| row["stage_run_id"] == serde_json::json!(id))
        .expect("the shared stage is visible to the co-submitter");
    assert!(
        !row["allowed_actions"]
            .as_array()
            .expect("actions")
            .iter()
            .any(|action| action == "cancel"),
        "the list must not advertise cancel to a non-owner"
    );
}

#[tokio::test]
async fn allowed_actions_follow_the_stage_state() {
    let harness = harness();
    let data_version = digest(b"candles-b");
    let response = submit(
        Arc::clone(&harness.state),
        "default",
        "model",
        &model_body(&data_version),
    )
    .await;
    let created: StageSubmitResponse = json(response).await;
    let id = created.stage_run_id.to_string();

    let detail = stage_json(Arc::clone(&harness.state), &id).await;
    assert_eq!(
        detail["allowed_actions"],
        serde_json::json!(["cancel", "delete"]),
        "a queued stage offers cancel, delete, and no artifact"
    );
    let rows = stage_list(Arc::clone(&harness.state)).await;
    assert_eq!(
        rows[0]["allowed_actions"],
        serde_json::json!(["cancel", "delete"])
    );

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::post(format!("/stages/runs/{id}/cancel"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let cancelled: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(
        cancelled["allowed_actions"],
        serde_json::json!(["delete"]),
        "a cancelled stage is still deletable"
    );

    let (done, artifact) = completed_stage(&harness, &[("model.json", b"{}")]).await;
    let detail = stage_json(Arc::clone(&harness.state), &done).await;
    assert_eq!(
        detail["allowed_actions"],
        serde_json::json!(["delete", "fetch"]),
        "a succeeded stage fetches its verified artifact"
    );
    assert_eq!(detail["cited"], false);
    let rows = stage_list(Arc::clone(&harness.state)).await;
    let row = rows
        .iter()
        .find(|row| row["stage_run_id"] == serde_json::json!(done))
        .expect("the completed stage row");
    assert_eq!(
        row["allowed_actions"],
        serde_json::json!(["delete", "fetch"])
    );
    assert_eq!(row["cited"], false);

    let owner = ProfileId::parse("default").expect("profile");
    harness
        .stages
        .add_artifact_reference(
            owner.clone(),
            artifact.artifact_id.clone(),
            "run:cited-stage".to_owned(),
            StageArtifactReferenceKind::Run,
        )
        .await
        .expect("cite the stage artifact");
    let detail = stage_json(Arc::clone(&harness.state), &done).await;
    assert_eq!(detail["cited"], true);
    assert_eq!(
        detail["allowed_actions"],
        serde_json::json!(["fetch"]),
        "a cited stage omits the protected delete action"
    );
    let rows = stage_list(Arc::clone(&harness.state)).await;
    let row = rows
        .iter()
        .find(|row| row["stage_run_id"] == serde_json::json!(done))
        .expect("the cited stage row");
    assert_eq!(row["cited"], true);
    assert_eq!(row["allowed_actions"], serde_json::json!(["fetch"]));

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::delete(format!("/stages/runs/{done}"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::HistoryProtected);

    harness
        .stages
        .release_artifact_reference(
            owner,
            artifact.artifact_id.clone(),
            "run:cited-stage".to_owned(),
        )
        .await
        .expect("release the citation");
    let detail = stage_json(Arc::clone(&harness.state), &done).await;
    assert_eq!(detail["cited"], false);
    assert_eq!(
        detail["allowed_actions"],
        serde_json::json!(["delete", "fetch"])
    );
}

#[tokio::test]
async fn an_explicit_delete_removes_only_the_stage_and_its_objects() {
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
    let id = created.stage_run_id.to_string();
    let manifest_key = StageManifest::key(&created.stage_run_id);
    harness
        .state
        .objects
        .as_ref()
        .expect("objects")
        .put(&manifest_key, b"manifest".to_vec())
        .await
        .expect("put");

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::delete(format!("/stages/runs/{id}"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(
        harness
            .data
            .reference_ids(
                &quantrule_api::ProfileId::parse("default").expect("profile"),
                &data_version.to_string()
            )
            .is_empty(),
        "the deleted stage kept its dataset reference"
    );
    assert!(
        harness
            .stages
            .get_any(id.clone())
            .await
            .expect("get")
            .is_none()
    );
    assert!(
        !harness
            .state
            .objects
            .as_ref()
            .expect("objects")
            .exists(&manifest_key)
            .await
            .expect("exists")
    );

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::delete(format!("/stages/runs/{id}"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
