//! The gateway refuses a stale or header-less client before any handler runs.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{body_bytes, state};
use quantrule_api::client_contract_hash::CLIENT_CONTRACT_HASH;
use quantrule_api::{CLIENT_CONTRACT_HEADER, ErrorCode};
use quantrule_gateway::server::router;
use tower::ServiceExt;

async fn request(path: &str, contract: Option<&str>) -> (StatusCode, String) {
    let mut builder = Request::get(path);
    if let Some(value) = contract {
        builder = builder.header(CLIENT_CONTRACT_HEADER, value);
    }
    let response = router(state())
        .oneshot(builder.body(Body::empty()).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    (status, text)
}

#[tokio::test]
async fn probes_stay_open_without_a_contract_header() {
    for path in ["/health", "/version", "/api/v1/health", "/api/v1/version"] {
        let (status, _) = request(path, None).await;
        assert_eq!(status, StatusCode::OK, "{path}");
    }
}

#[tokio::test]
async fn a_missing_contract_header_is_refused_before_the_operation() {
    let (status, text) = request("/api/v1/operations", None).await;
    assert_eq!(status, StatusCode::CONFLICT);
    let envelope: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(
        envelope["error"]["code"].as_str(),
        Some(ErrorCode::ClientContractMismatch.as_str())
    );
    assert!(text.contains(CLIENT_CONTRACT_HEADER), "{text}");
    assert!(text.contains(CLIENT_CONTRACT_HASH), "{text}");
}

#[tokio::test]
async fn a_stale_contract_header_is_refused_and_names_both_hashes() {
    let stale = "sha256:stale";
    let (status, text) = request("/operations", Some(stale)).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(text.contains("client.contract_mismatch"), "{text}");
    assert!(text.contains(stale), "{text}");
    assert!(text.contains(CLIENT_CONTRACT_HASH), "{text}");
}

#[tokio::test]
async fn a_matching_contract_header_reaches_the_route() {
    let (status, text) = request("/api/v1/operations", Some(CLIENT_CONTRACT_HASH)).await;
    // No profile header is supplied, so the handler answers 404 after the gate;
    // reaching the profile check proves the contract gate accepted the header.
    assert_eq!(status, StatusCode::NOT_FOUND, "{text}");
    assert!(text.contains("profile.not_found"), "{text}");
    assert!(!text.contains("client.contract_mismatch"), "{text}");
}
