//! Stage artifact download, traversal, and identity cases.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use quantrule_api::{ErrorCode, ErrorEnvelope, PROFILE_HEADER};
use quantrule_evidence_service::router;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_service_api::StageManifest;
use tower::ServiceExt;

use crate::common::body_bytes;
use crate::stage_support::{completed_stage, digest, harness, json, state_without_whole_file_get};
#[tokio::test]
async fn a_stage_artifact_is_downloaded_by_its_recorded_hash() {
    let harness = harness();
    let (id, artifact) = completed_stage(
        &harness,
        &[
            ("events.csv", b"timeframe_secs,event_index\n300,0\n"),
            ("report.json", b"{\"timeframes\":[]}"),
        ],
    )
    .await;
    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{id}/artifacts/events.csv"))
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
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("text/csv")
    );
    let expected_etag = format!("\"{}\"", artifact.files[0].sha256);
    assert_eq!(
        response
            .headers()
            .get("etag")
            .and_then(|value| value.to_str().ok()),
        Some(expected_etag.as_str())
    );
    assert_eq!(
        body_bytes(response).await,
        b"timeframe_secs,event_index\n300,0\n"
    );

    for (profile, expected) in [
        ("alpha", StatusCode::NOT_FOUND),
        ("default", StatusCode::OK),
    ] {
        let response = router(Arc::clone(&harness.state))
            .oneshot(
                Request::get(format!("/stages/runs/{id}/artifacts/report.json"))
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
            Request::get(format!("/runs/{id}/artifacts/events.csv"))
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
async fn a_stage_artifact_is_served_without_a_whole_file_get() {
    let harness = harness();
    let (id, artifact) = completed_stage(&harness, &[("events.csv", b"a\n")]).await;
    let response = router(state_without_whole_file_get(&harness))
        .oneshot(
            Request::get(format!("/stages/runs/{id}/artifacts/events.csv"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let expected_etag = format!("\"{}\"", artifact.files[0].sha256);
    assert_eq!(
        response
            .headers()
            .get("etag")
            .and_then(|value| value.to_str().ok()),
        Some(expected_etag.as_str())
    );
    assert_eq!(body_bytes(response).await, b"a\n");
}

#[tokio::test]
async fn a_stage_artifact_download_refuses_unknown_names_and_traversal() {
    let harness = harness();
    let (id, _) = completed_stage(&harness, &[("events.csv", b"a\n")]).await;
    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{id}/artifacts/missing.csv"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    for name in ["../secret", "a//b", "a/./b", "/etc/passwd"] {
        let response = router(Arc::clone(&harness.state))
            .oneshot(
                Request::get(format!(
                    "/stages/runs/{id}/artifacts/{}",
                    name.replace('\\', "%5C")
                ))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{name} was not refused"
        );
    }
    let missing_id = digest(b"missing-stage").to_string();
    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{missing_id}/artifacts/events.csv"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_changed_stage_artifact_is_refused() {
    let harness = harness();
    let (id, artifact) = completed_stage(&harness, &[("events.csv", b"a\n")]).await;
    harness
        .objects
        .put(
            &StageManifest::blob_key(&artifact.files[0].sha256),
            b"changed\n".to_vec(),
        )
        .await
        .expect("overwrite");
    let response = router(Arc::clone(&harness.state))
        .oneshot(
            Request::get(format!("/stages/runs/{id}/artifacts/events.csv"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let envelope: ErrorEnvelope = json(response).await;
    assert_eq!(envelope.error.code, ErrorCode::Internal);
}
