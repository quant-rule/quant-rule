//! Shared response readers for the stage cases.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use quantrule_api::PROFILE_HEADER;
use quantrule_evidence_service::EvidenceState;
use quantrule_evidence_service::router;
use tower::ServiceExt;

use crate::common::body_bytes;

pub(super) async fn stage_json(state: Arc<EvidenceState>, id: &str) -> serde_json::Value {
    let response = router(state)
        .oneshot(
            Request::get(format!("/stages/runs/{id}"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_slice(&body_bytes(response).await).expect("detail")
}

pub(super) async fn stage_list(state: Arc<EvidenceState>) -> Vec<serde_json::Value> {
    let response = router(state)
        .oneshot(
            Request::get("/stages/runs")
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_slice(&body_bytes(response).await).expect("list")
}
