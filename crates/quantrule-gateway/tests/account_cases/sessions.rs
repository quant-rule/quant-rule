//! Cookie, origin, HTTPS, referrer, and authenticated-account cases.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use quantrule_api::Registration;
use quantrule_gateway::server::router;
use tower::ServiceExt;

use super::support::{fixture, fixture_with, post_with_origin, request_code, verify};

#[tokio::test]
async fn a_browser_cookie_is_httponly_and_a_cookie_mutation_needs_origin() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let response = post_with_origin(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({"code": code, "email": "alice@quantrule.test", "client": "browser"}),
        "http://localhost:8081",
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|value| value.to_str().ok()),
        Some("no-store")
    );
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .expect("cookie")
        .to_owned();
    assert!(cookie.contains("HttpOnly"), "{cookie}");
    assert!(cookie.contains("SameSite=Lax"), "{cookie}");
    let cookie_pair = cookie.split(';').next().expect("cookie pair").to_owned();

    let without_origin = router(Arc::clone(&fixture.state))
        .oneshot(
            Request::post("/api/v1/auth/logout")
                .header(header::COOKIE, &cookie_pair)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(without_origin.status(), StatusCode::UNAUTHORIZED);

    let wrong_origin = router(Arc::clone(&fixture.state))
        .oneshot(
            Request::post("/api/v1/auth/logout")
                .header(header::COOKIE, &cookie_pair)
                .header(header::ORIGIN, "https://evil.example")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(wrong_origin.status(), StatusCode::UNAUTHORIZED);

    let same_origin = router(Arc::clone(&fixture.state))
        .oneshot(
            Request::post("/api/v1/auth/logout")
                .header(header::COOKIE, &cookie_pair)
                .header(header::ORIGIN, "http://localhost:8081")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(same_origin.status(), StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn a_cross_origin_browser_verify_is_rejected_without_consuming_the_code() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let rejected = post_with_origin(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({"code": code, "email": "alice@quantrule.test", "client": "browser"}),
        "https://evil.example",
    )
    .await;
    assert_eq!(rejected.status(), StatusCode::UNAUTHORIZED);
    let accepted = post_with_origin(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({"code": code, "email": "alice@quantrule.test", "client": "browser"}),
        "http://localhost:8081",
    )
    .await;
    assert_eq!(accepted.status(), StatusCode::OK);
}

#[tokio::test]
async fn an_https_public_url_marks_the_cookie_secure() {
    let fixture = fixture_with(None, Registration::Open, None, "https://quantrule.test").await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let response = post_with_origin(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({"code": code, "email": "alice@quantrule.test", "client": "browser"}),
        "https://quantrule.test",
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let cookie = response
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .expect("cookie");
    assert!(cookie.contains("Secure"), "{cookie}");
    assert!(cookie.contains("HttpOnly"), "{cookie}");

    let cookie_pair = cookie.split(';').next().expect("cookie pair").to_owned();
    let logout = router(Arc::clone(&fixture.state))
        .oneshot(
            Request::post("/api/v1/auth/logout")
                .header(header::COOKIE, &cookie_pair)
                .header(header::ORIGIN, "https://quantrule.test")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(logout.status(), StatusCode::NO_CONTENT);
    let cleared = logout
        .headers()
        .get(header::SET_COOKIE)
        .and_then(|value| value.to_str().ok())
        .expect("clearing cookie");
    assert!(cleared.starts_with("qr_session="), "{cleared}");
    assert!(cleared.contains("Max-Age=0"), "{cleared}");
    assert!(cleared.contains("Secure"), "{cleared}");
    assert!(cleared.contains("HttpOnly"), "{cleared}");
}

#[tokio::test]
async fn the_sign_in_page_sends_no_referrer() {
    let directory =
        std::env::temp_dir().join(format!("quantrule-auth-page-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("dir");
    std::fs::write(directory.join("index.html"), "<html></html>").expect("index");
    let fixture = fixture_with(
        None,
        Registration::Open,
        Some(directory.clone()),
        "http://localhost:8081",
    )
    .await;
    let response = router(Arc::clone(&fixture.state))
        .oneshot(Request::get("/auth").body(Body::empty()).expect("request"))
        .await
        .expect("response");
    assert_eq!(
        response
            .headers()
            .get(header::REFERRER_POLICY)
            .and_then(|value| value.to_str().ok()),
        Some("no-referrer")
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[tokio::test]
async fn a_malformed_account_update_returns_account_invalid() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::OK);
    let token = body["session_token"].as_str().expect("cli token");

    let response = router(fixture.state)
        .oneshot(
            Request::patch("/api/v1/account")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"unknown":true}"#))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = axum::body::to_bytes(response.into_body(), 65_536)
        .await
        .expect("body");
    let value: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(value["error"]["code"], "account.invalid");
}
