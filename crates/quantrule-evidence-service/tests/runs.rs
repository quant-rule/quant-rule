//! Run submission, listing, detail, sharing, and cancellation.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::body_bytes;
use quantrule_api::{Digest, PROFILE_HEADER, RunDetail, RunDigest, RunState, SubmitRunResponse};
use quantrule_evidence_service::router;
use quantrule_evidence_service::runs::{MemoryRuns, RunStore};
use std::sync::Arc;
use tower::ServiceExt;

mod runs_support;
use runs_support::*;

#[tokio::test]
async fn a_server_without_an_image_digest_refuses_submission() {
    let (state, queue) = harness_with_image(None).await;
    let (data_version, config_id, _) = seed();

    let response = submit(state, "default", &data_version, &config_id).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("image digest"), "{text}");
    assert!(
        queue.messages().is_empty(),
        "a refused run published a message"
    );
}

#[tokio::test]
async fn a_model_only_v3_config_is_refused_as_a_coupled_run() {
    let (state, queue) = harness().await;
    let data_version = digest(b"candles-a");
    let response = submit(state, "default", &data_version, "cfg_v3").await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("config.invalid"), "{text}");
    assert!(text.contains("quantrule.run/v4"), "{text}");
    assert!(
        queue.messages().is_empty(),
        "a refused v3 run published a message"
    );
}

#[tokio::test]
async fn a_failed_publish_leaves_a_durable_intent_and_a_retry_sends_it() {
    let (state, queue) = harness().await;
    let (data_version, config_id, _) = seed();
    queue.set_failing(true);

    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    assert!(
        queue.messages().is_empty(),
        "a failed publish left a message"
    );
    assert_eq!(
        list(Arc::clone(&state), "default").await.len(),
        1,
        "the run row must survive a failed notification"
    );

    queue.set_failing(false);
    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    assert_eq!(response.status(), StatusCode::OK);
    let existing: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");
    assert!(!existing.created);
    let messages = queue.messages();
    assert_eq!(messages.len(), 1, "the retry republished the queued run");
    assert_eq!(messages[0].0, "run.requested");
    assert_eq!(
        list(state, "default").await.len(),
        1,
        "a retry created a second run row"
    );
}

#[tokio::test]
async fn a_submission_is_content_addressed_and_listed() {
    let (state, queue) = harness().await;
    let (data_version, config_id, _) = seed();

    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");
    assert!(created.created);
    assert_eq!(created.status, RunState::Queued);

    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    assert_eq!(response.status(), StatusCode::OK);
    let existing: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");
    assert!(!existing.created);
    assert_eq!(created.run_id, existing.run_id);

    let runs = list(Arc::clone(&state), "default").await;
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].run_id, created.run_id);
    assert_eq!(runs[0].status, RunState::Queued);

    let messages = queue.messages();
    assert_eq!(messages.len(), 2);
    assert!(messages.iter().all(|(key, _)| key == "run.requested"));
    let payload: serde_json::Value = serde_json::from_slice(&messages[0].1).expect("payload");
    assert_eq!(payload["v"], serde_json::json!(1));
    assert_eq!(payload["type"], serde_json::json!("run.requested"));
    assert_eq!(payload["payload"], serde_json::json!({}));
    assert_eq!(
        payload["run_id"].as_str(),
        Some(created.run_id.to_string().as_str())
    );
    assert_eq!(
        payload.as_object().map(serde_json::Map::len),
        Some(4),
        "a queued message carries the envelope and the run id only"
    );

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
    assert_eq!(detail.status, RunState::Queued);
    assert_eq!(detail.stages.len(), 4);
    assert_eq!(
        detail.provenance.model_version,
        "model:price-core@2026-12-12"
    );
    assert_eq!(detail.provenance.data_version, data_version);
}

#[tokio::test]
async fn a_changed_dataset_gets_a_new_run() {
    let (state, _queue) = harness().await;
    let first_version = digest(b"candles-a");
    let second_version = digest(b"candles-b");
    assert_ne!(first_version, second_version);
    let config_id = "cfg_valid";

    let first = submit(Arc::clone(&state), "default", &first_version, config_id).await;
    let first: SubmitRunResponse = serde_json::from_slice(&body_bytes(first).await).expect("first");
    let second = submit(Arc::clone(&state), "default", &second_version, config_id).await;
    let second: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(second).await).expect("second");
    assert_ne!(first.run_id, second.run_id);
    assert_eq!(list(state, "default").await.len(), 2);
}

#[tokio::test]
async fn a_changed_config_gets_a_new_run() {
    let (state, _queue) = harness().await;
    let dataset = digest(b"candles-a");
    let original = "cfg_valid";
    let changed = "cfg_changed";

    let first = submit(Arc::clone(&state), "default", &dataset, original).await;
    assert_eq!(first.status(), StatusCode::ACCEPTED);
    let first: SubmitRunResponse = serde_json::from_slice(&body_bytes(first).await).expect("first");
    let second = submit(Arc::clone(&state), "default", &dataset, changed).await;
    assert_eq!(second.status(), StatusCode::ACCEPTED);
    let second: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(second).await).expect("second");
    assert_ne!(first.run_id, second.run_id);
    assert_eq!(list(state, "default").await.len(), 2);
}

#[tokio::test]
async fn an_invalid_config_creates_nothing() {
    let (state, queue) = harness().await;
    let (data_version, _, invalid) = seed();
    let response = submit(Arc::clone(&state), "default", &data_version, &invalid).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("config.invalid"), "{text}");
    assert!(list(state, "default").await.is_empty());
    assert!(queue.messages().is_empty());
}

#[tokio::test]
async fn an_unknown_dataset_is_not_found() {
    let (state, _queue) = harness().await;
    let (_, config_id, _) = seed();
    let response = submit(
        Arc::clone(&state),
        "default",
        &Digest::sha256(b"missing"),
        &config_id,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("dataset.not_found"), "{text}");
    assert!(list(state, "default").await.is_empty());
}

#[tokio::test]
async fn two_profiles_share_one_run() {
    let (state, _queue) = harness().await;
    let dataset = digest(b"candles-a");
    let config_id = "cfg_valid";

    let first = submit(Arc::clone(&state), "default", &dataset, config_id).await;
    assert_eq!(first.status(), StatusCode::ACCEPTED);
    let first: SubmitRunResponse = serde_json::from_slice(&body_bytes(first).await).expect("first");

    let second = submit(Arc::clone(&state), "alpha", &dataset, config_id).await;
    assert_eq!(second.status(), StatusCode::OK);
    let second: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(second).await).expect("second");
    assert_eq!(first.run_id, second.run_id);

    assert_eq!(list(Arc::clone(&state), "default").await.len(), 1);
    assert_eq!(list(state, "alpha").await.len(), 1);
}

#[tokio::test]
async fn a_profile_that_did_not_submit_cannot_read_the_run() {
    let (state, _queue) = harness().await;
    let (data_version, config_id, _) = seed();
    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    let created: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");

    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{}", created.run_id))
                .header(PROFILE_HEADER, "alpha")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("run.not_found"), "{text}");
}

#[tokio::test]
async fn a_run_can_be_cancelled_once() {
    let (state, queue) = harness().await;
    let (data_version, config_id, _) = seed();
    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    let created: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");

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
    let detail: RunDetail = serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(detail.status, RunState::Cancelled);
    let messages = queue.messages();
    let (key, payload) = messages
        .iter()
        .find(|(key, _)| key == "run.cancelled")
        .expect("cancel message");
    assert_eq!(key, "run.cancelled");
    let payload: serde_json::Value = serde_json::from_slice(payload).expect("payload");
    assert_eq!(
        payload,
        serde_json::json!({
            "v": 1,
            "type": "run.cancelled",
            "run_id": created.run_id.to_string(),
            "payload": {},
        })
    );

    let response = router(state)
        .oneshot(
            Request::post(format!("/runs/{}/cancel", created.run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CONFLICT);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("run.conflict"), "{text}");
}

#[tokio::test]
async fn an_unknown_status_filter_is_rejected() {
    let (state, _queue) = harness().await;
    let response = router(state)
        .oneshot(
            Request::get("/runs?status=bogus")
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("run.invalid"), "{text}");
}

#[tokio::test]
async fn a_queue_less_submission_commits_the_run_and_an_outbox_intent() {
    let state = harness_without_queue().await;
    let (data_version, config_id, _) = seed();
    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");
    let record = state
        .runs
        .as_ref()
        .expect("runs")
        .get_any(created.run_id.to_string())
        .await
        .expect("get");
    assert!(record.is_some(), "the run row was not committed");
    let pending = state
        .outbox
        .as_ref()
        .expect("outbox")
        .pending(10)
        .await
        .expect("pending");
    assert_eq!(pending.len(), 1, "the outbox intent was not committed");
}

#[tokio::test]
async fn a_run_artifact_is_served_by_its_recorded_hash() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _digest, bytes) = finished_run(&runs, &objects).await;
    let response = router(state_with(runs, objects))
        .oneshot(
            Request::get(format!("/runs/{id}/artifacts/results.json"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(axum::http::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("application/json")
    );
    assert!(
        response
            .headers()
            .get(axum::http::header::ETAG)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("\"sha256:"))
    );
    assert_eq!(body_bytes(response).await, bytes);
}

#[tokio::test]
async fn a_run_artifact_is_served_without_a_whole_file_get() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _digest, bytes) = finished_run(&runs, &objects).await;
    let response = router(state_with_objects(
        runs,
        Arc::new(common::NoGetObjects::new(&objects)),
    ))
    .oneshot(
        Request::get(format!("/runs/{id}/artifacts/results.json"))
            .header(PROFILE_HEADER, "default")
            .body(Body::empty())
            .expect("request"),
    )
    .await
    .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_bytes(response).await, bytes);
}

#[tokio::test]
async fn a_nested_run_artifact_is_served_by_its_recorded_hash() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let body = b"fill_id,side,quantity\n1,buy,0.5\n";
    let (id, _digest, bytes) =
        finished_run_named(&runs, &objects, "execution/fills.csv", body).await;
    let response = router(state_with(runs, objects))
        .oneshot(
            Request::get(format!("/runs/{id}/artifacts/execution/fills.csv"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(axum::http::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("text/csv")
    );
    assert!(
        response
            .headers()
            .get(axum::http::header::ETAG)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("\"sha256:"))
    );
    assert_eq!(body_bytes(response).await, bytes);
}

#[tokio::test]
async fn an_unsafe_artifact_name_is_refused() {
    let state = state_with(MemoryRuns::default(), common::MemoryObjects::default());
    let run_id = format!("sha256:{}", "a".repeat(64));
    for name in [
        "../secret",
        "execution/../secret",
        "execution//fills.csv",
        "/etc/passwd",
        "execution%5Cfills.csv",
    ] {
        let response = router(Arc::clone(&state))
            .oneshot(
                Request::get(format!("/runs/{run_id}/artifacts/{name}"))
                    .header(PROFILE_HEADER, "default")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{name}");
        let text = String::from_utf8(body_bytes(response).await).expect("utf8");
        assert!(text.contains("run.invalid"), "{name}: {text}");
    }
}

#[tokio::test]
async fn a_run_artifact_is_profile_scoped() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _digest, _bytes) = finished_run(&runs, &objects).await;
    let response = router(state_with(runs, objects))
        .oneshot(
            Request::get(format!("/runs/{id}/artifacts/results.json"))
                .header(PROFILE_HEADER, "alpha")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("run.not_found"), "{text}");
}

#[tokio::test]
async fn a_changed_artifact_blob_is_refused() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _digest, _bytes) = finished_run(&runs, &objects).await;
    use quantrule_service_api::RunManifest;
    let key = RunManifest::blob_key(&Digest::sha256(b"{\"profit\":1}"));
    objects
        .store(&key, b"{\"profit\":9}".to_vec())
        .await
        .expect("store the forged artifact");
    let response = router(state_with(runs, objects))
        .oneshot(
            Request::get(format!("/runs/{id}/artifacts/results.json"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("does not match"), "{text}");
}

#[tokio::test]
async fn a_run_digest_is_served_within_the_profile() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, digest, _bytes) = finished_run(&runs, &objects).await;
    let state = state_with(runs, objects);
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get(format!("/runs/{id}/digest"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let value: quantrule_api::RunDigest =
        serde_json::from_slice(&body_bytes(response).await).expect("digest");
    assert_eq!(value.digest, Some(digest));

    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{id}/digest"))
                .header(PROFILE_HEADER, "alpha")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_missing_profile_header_is_refused() {
    let response = router(state_with(
        MemoryRuns::default(),
        common::MemoryObjects::default(),
    ))
    .oneshot(Request::get("/runs").body(Body::empty()).expect("request"))
    .await
    .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("profile.not_found"), "{text}");
}

#[tokio::test]
async fn the_internal_lifecycle_serves_claim_read_computed_and_failed() {
    let runs = MemoryRuns::default();
    let submitted = runs
        .submit(common::profile("default"), new_run(b"internal"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let objects = common::MemoryObjects::default();
    let state = state_with(runs, objects.clone());

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post(format!("/internal/v1/runs/{id}/claim"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({"run_id": id, "redelivered": false, "holder": "test-worker"})
                        .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let outcome: quantrule_service_api::RunClaimOutcome =
        serde_json::from_slice(&body_bytes(response).await).expect("claim");
    let quantrule_service_api::RunClaimOutcome::Claimed(claimed) = outcome else {
        panic!("the run was not claimable");
    };
    let term = claimed.lease_term;

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get(format!("/internal/v1/runs/{id}"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let record: quantrule_service_api::RunRecord =
        serde_json::from_slice(&body_bytes(response).await).expect("record");
    assert_eq!(record.status, RunState::Running);
    assert_eq!(record.attempts, 1);

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post(format!("/internal/v1/runs/{id}/heartbeat"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "run_id": id,
                        "holder": "test-worker",
                        "term": term,
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post(format!("/internal/v1/runs/{id}/heartbeat"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "run_id": id,
                        "holder": "test-worker",
                        "term": term + 1,
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CONFLICT);

    let digest = Digest::sha256(b"canonical");
    let artifact = quantrule_api::ArtifactRef {
        name: "results.json".to_owned(),
        bytes: 2,
        sha256: Digest::sha256(b"{}"),
    };
    objects
        .store(
            &quantrule_service_api::RunManifest::blob_key(&artifact.sha256),
            b"{}".to_vec(),
        )
        .await
        .expect("the artifact blob");
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post(format!("/internal/v1/runs/{id}/computed"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "run_id": id,
                        "term": term,
                        "digest": digest,
                        "artifacts": [artifact],
                        "stages": computed_stages(),
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let record: quantrule_service_api::RunRecord =
        serde_json::from_slice(&body_bytes(response).await).expect("computed");
    assert_eq!(record.digest, Some(digest.clone()));

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post(format!("/internal/v1/runs/{id}/failed"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "run_id": id,
                        "term": term,
                        "error": "late failure",
                        "stages": computed_stages(),
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let record: quantrule_service_api::RunRecord =
        serde_json::from_slice(&body_bytes(response).await).expect("failed");
    assert_eq!(record.status, RunState::Failed);
    assert_eq!(record.digest, None);
    assert_eq!(record.detail().artifacts.len(), 1);
    assert_eq!(record.error.as_deref(), Some("late failure"));

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get(format!("/runs/{id}/digest"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let digest: RunDigest = serde_json::from_slice(&body_bytes(response).await).expect("digest");
    assert_eq!(digest.digest, None);

    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{id}/artifacts/results.json"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_computed_run_refuses_a_missing_artifact_without_recording_it() {
    let runs = MemoryRuns::default();
    let submitted = runs
        .submit(common::profile("default"), new_run(b"missing-artifact"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let state = state_with(runs, common::MemoryObjects::default());
    let claimed = state
        .runs
        .as_ref()
        .expect("runs")
        .claim(id.clone(), "route-worker".to_owned(), None)
        .await
        .expect("claim");
    let quantrule_evidence_service::runs::ClaimOutcome::Claimed(claimed) = claimed else {
        panic!("the run was not claimable");
    };
    let artifact = quantrule_api::ArtifactRef {
        name: "results.json".to_owned(),
        bytes: 2,
        sha256: Digest::sha256(b"{}"),
    };
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::post(format!("/internal/v1/runs/{id}/computed"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "run_id": id,
                        "term": claimed.lease_term,
                        "digest": Digest::sha256(b"canonical"),
                        "artifacts": [artifact],
                        "stages": computed_stages(),
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let record = state
        .runs
        .as_ref()
        .expect("runs")
        .get_any(id)
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.status, RunState::Running);
    assert!(record.artifacts.is_empty());
    assert_eq!(record.digest, None);
}

#[tokio::test]
async fn an_internal_claim_for_another_run_is_refused() {
    let runs = MemoryRuns::default();
    let submitted = runs
        .submit(common::profile("default"), new_run(b"claim-mismatch"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let response = router(state_with(runs, common::MemoryObjects::default()))
        .oneshot(
            Request::post(format!("/internal/v1/runs/{id}/claim"))
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "run_id": Digest::sha256(b"other"),
                        "redelivered": false,
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("run.invalid"), "{text}");
}

#[tokio::test]
async fn a_computed_run_publishes_one_durable_notification() {
    let (state, queue) = harness().await;
    let (data_version, config_id, _) = seed();
    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");
    let id = created.run_id.to_string();
    let claimed = state
        .runs
        .as_ref()
        .expect("runs")
        .claim(id.clone(), "route-worker".to_owned(), None)
        .await
        .expect("claim");
    let quantrule_evidence_service::runs::ClaimOutcome::Claimed(record) = claimed else {
        panic!("the run was not claimable");
    };

    let body = serde_json::json!({
        "run_id": created.run_id,
        "term": record.lease_term,
        "digest": Digest::sha256(b"canonical"),
        "artifacts": [],
        "stages": [],
    })
    .to_string();
    for _ in 0..2 {
        let response = router(Arc::clone(&state))
            .oneshot(
                Request::post(format!("/internal/v1/runs/{id}/computed"))
                    .header("content-type", "application/json")
                    .body(Body::from(body.clone()))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
    }

    let computed: Vec<_> = queue
        .messages()
        .into_iter()
        .filter(|(key, _)| key == "run.computed")
        .collect();
    assert_eq!(
        computed.len(),
        1,
        "a repeated computed call repeated the notification"
    );
    let record = state
        .runs
        .as_ref()
        .expect("runs")
        .get_any(id)
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.status, RunState::Running);
    assert_eq!(record.digest, Some(Digest::sha256(b"canonical")));
}

#[tokio::test]
async fn a_non_owner_shared_run_detail_does_not_publish_cancel() {
    let (state, _queue) = harness().await;
    let (data_version, config_id, _) = seed();
    let response = submit(Arc::clone(&state), "default", &data_version, &config_id).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");

    let response = submit(Arc::clone(&state), "alpha", &data_version, &config_id).await;
    assert_eq!(response.status(), StatusCode::OK);

    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get(format!("/runs/{}", created.run_id))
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
        "a shared run must mask the first submitter"
    );
    let actions = detail["allowed_actions"]
        .as_array()
        .expect("the detail has actions");
    assert!(
        !actions.iter().any(|action| action == "cancel"),
        "a non-owner shared run published cancel: {actions:?}"
    );

    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{}", created.run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let detail: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("owner detail");
    let actions = detail["allowed_actions"]
        .as_array()
        .expect("the owner detail has actions");
    assert!(
        actions.iter().any(|action| action == "cancel"),
        "the owner lost the cancel action: {actions:?}"
    );
}

#[tokio::test]
async fn a_run_detail_exposes_the_recorded_model_selection() {
    use quantrule_api::{ModelSelectionEntry, ModelSelectionManifest, StageInput};
    use quantrule_evidence_service::runs::RunStore;

    let runs = MemoryRuns::default();
    let submitted = runs
        .submit(
            quantrule_api::ProfileId::parse("default").expect("profile"),
            new_run(b"selection"),
        )
        .await
        .expect("submit");
    let run_id = submitted.record().run_id.to_string();
    let _ = runs
        .claim(run_id.clone(), "worker".to_owned(), None)
        .await
        .expect("claim");
    let data_version = runs
        .get_any(run_id.clone())
        .await
        .expect("get")
        .expect("record")
        .data_version;
    let entries = vec![
        ModelSelectionEntry {
            model_id: "model:trend@2026-12-17".to_owned(),
            model_version: "model:trend@2026-12-17".to_owned(),
            model_artifact_id: digest(b"trend-artifact"),
            baseline_ref: None,
        },
        ModelSelectionEntry {
            model_id: "model:volatility@2026-12-17".to_owned(),
            model_version: "model:volatility@2026-12-17".to_owned(),
            model_artifact_id: digest(b"vol-artifact"),
            baseline_ref: None,
        },
    ];
    let selection_digest = StageInput::model_artifacts(
        entries
            .iter()
            .map(|entry| entry.model_artifact_id.clone())
            .collect(),
    )
    .expect("selection input")
    .digest()
    .clone();
    let manifest = ModelSelectionManifest::new(
        data_version,
        "cfg_abc".to_owned(),
        Digest::sha256(b"config"),
        selection_digest,
        entries,
    )
    .expect("selection manifest");
    let record = runs
        .computed_with_selection(
            run_id.clone(),
            1,
            digest(b"digest"),
            Vec::new(),
            Vec::new(),
            Some(manifest.clone()),
        )
        .await
        .expect("computed");
    assert_eq!(record.model_selection, Some(manifest.clone()));
    let state = state_with(runs, crate::common::MemoryObjects::default());
    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{run_id}"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let detail: RunDetail = serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(detail.model_selection, Some(manifest));
}
