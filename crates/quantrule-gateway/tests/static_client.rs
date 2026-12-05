//! The gateway's static client, served from the fixture directory.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::body_bytes;
use quantrule_gateway::server::router;
use quantrule_gateway::server::{AppState, Services};
use quantrule_runtime::{Config, HealthRegistry};
use std::path::Path;
use std::sync::Arc;
use tower::ServiceExt;

fn state() -> Arc<AppState> {
    let config = Config {
        static_dir: Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/static")),
        ..Config::default()
    };
    Arc::new(AppState::with_services(
        &config,
        HealthRegistry::new(),
        Services::default(),
    ))
}

async fn get(path: &str) -> axum::response::Response {
    router(state())
        .oneshot(Request::get(path).body(Body::empty()).expect("request"))
        .await
        .expect("response")
}

#[tokio::test]
async fn the_root_serves_the_entry_point() {
    let response = get("/").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("text/html; charset=utf-8")
    );
    let body = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(body.contains("Quant Rule"), "{body}");
}

#[tokio::test]
async fn the_client_refuses_framing_and_sniffing() {
    let response = get("/").await;
    assert_eq!(
        response
            .headers()
            .get("x-frame-options")
            .and_then(|value| value.to_str().ok()),
        Some("DENY")
    );
    assert_eq!(
        response
            .headers()
            .get("content-security-policy")
            .and_then(|value| value.to_str().ok()),
        Some("frame-ancestors 'none'")
    );
    assert_eq!(
        response
            .headers()
            .get("x-content-type-options")
            .and_then(|value| value.to_str().ok()),
        Some("nosniff")
    );
}

#[tokio::test]
async fn an_asset_is_served_as_a_javascript_module() {
    let response = get("/assets/app.js").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("text/javascript; charset=utf-8")
    );
    assert_eq!(
        response
            .headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("public, max-age=31536000, immutable")
    );
}

#[tokio::test]
async fn a_missing_asset_is_not_the_spa() {
    let response = get("/assets/missing.js").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_ne!(
        response
            .headers()
            .get("cache-control")
            .and_then(|value| value.to_str().ok()),
        Some("public, max-age=31536000, immutable")
    );
}

#[tokio::test]
async fn an_unknown_page_falls_back_to_the_entry_point() {
    let response = get("/unknown-page").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(body.contains("Quant Rule"), "{body}");
}

#[tokio::test]
async fn an_api_path_never_falls_back() {
    let response = get("/api/v1/nope").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn an_internal_path_never_falls_back() {
    for path in ["/internal/v1/events", "/internal/v1/model/bundle"] {
        let response = get(path).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn a_write_method_is_not_served_the_spa() {
    let response = router(state())
        .oneshot(
            Request::post("/some/page")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn without_a_static_dir_nothing_is_served() {
    let state = Arc::new(AppState::new(&Config::default(), HealthRegistry::new()));
    let response = router(state)
        .oneshot(Request::get("/").body(Body::empty()).expect("request"))
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
