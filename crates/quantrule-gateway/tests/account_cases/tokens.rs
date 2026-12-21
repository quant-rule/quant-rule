//! Agent-token and token-mode cases.

use std::sync::Arc;

use crate::common::router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use quantrule_api::AuthMode;
use quantrule_gateway::server::{AppState, Services};
use quantrule_runtime::{Config, HealthRegistry};
use tower::ServiceExt;

use super::support::{fixture, request_code, verify};

#[tokio::test]
async fn an_agent_token_cannot_mint_another_agent_token() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (_, verified) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    let session = verified["session_token"]
        .as_str()
        .expect("session")
        .to_owned();
    let response = router(Arc::clone(&fixture.state))
        .oneshot(
            Request::post("/api/v1/auth/tokens")
                .header(header::AUTHORIZATION, format!("Bearer {session}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{"name":"first-agent"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(response.into_body(), 65_536)
        .await
        .expect("body");
    let value: serde_json::Value = serde_json::from_slice(&body).expect("json");
    let agent = value["token"].as_str().expect("agent token").to_owned();
    let response = router(Arc::clone(&fixture.state))
        .oneshot(
            Request::post("/api/v1/auth/tokens")
                .header(header::AUTHORIZATION, format!("Bearer {agent}"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{"name":"second-agent"}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn token_mode_without_a_source_is_unauthorized() {
    let state = Arc::new(AppState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        Services {
            auth_mode: AuthMode::Token,
            ..Services::default()
        },
    ));
    let response = router(state)
        .oneshot(
            Request::get("/api/v1/profiles")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}
