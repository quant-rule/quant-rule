//! One-time codes, expiry, rate limits, and enumeration-resistance cases.

use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use quantrule_api::{AuthMode, Registration};
use quantrule_gateway::auth::AuthState;
use quantrule_gateway::auth::model::{LoginRecord, UserRecord};
use quantrule_gateway::auth::store::{AuthStore, MemoryAuthStore};
use quantrule_gateway::auth::token::{hash_code, hash_secret};
use quantrule_gateway::config::{AuthConfig, MailConfig};
use quantrule_gateway::server::{AppState, Services};
use quantrule_runtime::{Config, HealthRegistry};

use super::support::{
    FailingMailer, FixedTokens, fixture, fixture_with, fixture_with_limit, post, post_with_origin,
    request_code, request_link_token, verify,
};

#[tokio::test]
async fn a_link_or_code_is_single_use() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, _) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
}

#[tokio::test]
async fn a_second_request_is_rate_limited() {
    let fixture = fixture(None).await;
    let _ = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let response = post(
        &fixture.state,
        "/api/v1/auth/request",
        serde_json::json!({"email": "alice@quantrule.test"}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn an_invalid_code_does_not_create_a_session() {
    let fixture = fixture(None).await;
    let _ = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", "NOPE-NOPE").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
}

#[tokio::test]
async fn five_wrong_codes_consume_the_sign_in_row() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    for attempt in 0..5 {
        let (status, body) = verify(
            &fixture.state,
            "alice@quantrule.test",
            &format!("WRONG-{attempt}"),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    }
    // The correct code is now unreachable: the fifth failure consumed the row.
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
}

#[tokio::test]
async fn a_code_requires_the_address_it_was_sent_to() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let response = post(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({"code": code, "client": "cli"}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_dual_token_and_code_verify_request_is_rejected() {
    let fixture = fixture(None).await;
    let response = post(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({
            "token": "qrl_dual_token",
            "code": "ABCD-EFGH",
            "email": "alice@quantrule.test",
            "client": "cli"
        }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let body = axum::body::to_bytes(response.into_body(), 65_536)
        .await
        .expect("body");
    let body: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(body["error"]["code"], "auth.invalid");
    assert!(
        body["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("not both"))
    );
}

#[tokio::test]
async fn known_and_unknown_addresses_have_the_same_request_status_sequence() {
    let fixture = fixture_with(None, Registration::Closed, None, "http://localhost:8081").await;
    fixture
        .store
        .create_user(UserRecord {
            user_id: "u-known".to_owned(),
            email: "known@quantrule.test".to_owned(),
            status: "active".to_owned(),
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            email_verified_at: Some("2026-12-04T00:00:00Z".to_owned()),
        })
        .await
        .expect("user");
    let mut known = Vec::new();
    let mut unknown = Vec::new();
    for _ in 0..2 {
        let response = post(
            &fixture.state,
            "/api/v1/auth/request",
            serde_json::json!({"email": "known@quantrule.test"}),
        )
        .await;
        known.push(response.status());
    }
    for _ in 0..2 {
        let response = post(
            &fixture.state,
            "/api/v1/auth/request",
            serde_json::json!({"email": "unknown@quantrule.test"}),
        )
        .await;
        unknown.push(response.status());
    }
    assert_eq!(
        known,
        vec![StatusCode::ACCEPTED, StatusCode::TOO_MANY_REQUESTS]
    );
    assert_eq!(unknown, known);
}

#[tokio::test]
async fn an_unknown_address_is_answered_but_not_emailed_when_registration_is_closed() {
    let fixture = fixture_with(None, Registration::Closed, None, "http://localhost:8081").await;
    let response = post(
        &fixture.state,
        "/api/v1/auth/request",
        serde_json::json!({"email": "nobody@quantrule.test"}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    assert!(fixture.mailer.last().is_none());
}

#[tokio::test]
async fn an_expired_login_is_refused() {
    let fixture = fixture(None).await;
    let user = UserRecord {
        user_id: "u-expired".to_owned(),
        email: "alice@quantrule.test".to_owned(),
        status: "active".to_owned(),
        created_at: "2026-12-04T00:00:00Z".to_owned(),
        email_verified_at: Some("2026-12-04T00:00:00Z".to_owned()),
    };
    fixture.store.create_user(user.clone()).await.expect("user");
    fixture
        .store
        .create_login(LoginRecord {
            login_id: "expired".to_owned(),
            email: user.email.clone(),
            user_id: Some(user.user_id.clone()),
            link_hash: hash_secret("expired-link"),
            code_hash: hash_code("test-pepper", "EXPIRED"),
            purpose: "login".to_owned(),
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            expires_at: "2000-01-01T00:00:00Z".to_owned(),
            consumed_at: None,
            attempts: 0,
        })
        .await
        .expect("login");
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", "EXPIRED").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
}

#[tokio::test]
async fn a_code_is_bound_to_the_configured_pepper() {
    let fixture = fixture(None).await;
    let user = UserRecord {
        user_id: "u-pepper".to_owned(),
        email: "alice@quantrule.test".to_owned(),
        status: "active".to_owned(),
        created_at: "2026-12-04T00:00:00Z".to_owned(),
        email_verified_at: Some("2026-12-04T00:00:00Z".to_owned()),
    };
    fixture.store.create_user(user.clone()).await.expect("user");
    let mut login = LoginRecord {
        login_id: "pepper-wrong".to_owned(),
        email: user.email.clone(),
        user_id: Some(user.user_id.clone()),
        link_hash: hash_secret("pepper-link"),
        code_hash: hash_code("another-pepper", "EXPIRED"),
        purpose: "login".to_owned(),
        created_at: "2026-12-04T00:00:00Z".to_owned(),
        expires_at: "2999-01-01T00:00:00Z".to_owned(),
        consumed_at: None,
        attempts: 0,
    };
    fixture
        .store
        .create_login(login.clone())
        .await
        .expect("login");
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", "EXPIRED").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");

    login.login_id = "pepper-right".to_owned();
    login.link_hash = hash_secret("pepper-link-right");
    login.code_hash = hash_code("test-pepper", "EXPIRED");
    login.created_at = "2026-12-04T00:01:00Z".to_owned();
    fixture.store.create_login(login).await.expect("login");
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", "EXPIRED").await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

#[tokio::test]
async fn a_global_limit_refuses_the_next_address() {
    let fixture =
        fixture_with_limit(None, Registration::Open, None, "http://localhost:8081", 2).await;
    for email in ["alice@quantrule.test", "bob@quantrule.test"] {
        let response = post(
            &fixture.state,
            "/api/v1/auth/request",
            serde_json::json!({"email": email}),
        )
        .await;
        assert_eq!(response.status(), StatusCode::ACCEPTED, "{email}");
    }
    let refused = post(
        &fixture.state,
        "/api/v1/auth/request",
        serde_json::json!({"email": "carol@quantrule.test"}),
    )
    .await;
    assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn closed_registration_does_not_email_an_unverified_active_user() {
    let fixture = fixture_with(None, Registration::Closed, None, "http://localhost:8081").await;
    fixture
        .store
        .create_user(UserRecord {
            user_id: "u-unverified".to_owned(),
            email: "unverified@quantrule.test".to_owned(),
            status: "active".to_owned(),
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            email_verified_at: None,
        })
        .await
        .expect("user");
    let response = post(
        &fixture.state,
        "/api/v1/auth/request",
        serde_json::json!({"email": "unverified@quantrule.test"}),
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    assert!(fixture.mailer.last().is_none());
}

#[tokio::test]
async fn a_failing_mailer_does_not_reveal_whether_an_address_is_known() {
    let store = Arc::new(MemoryAuthStore::default());
    store
        .create_user(UserRecord {
            user_id: "u-known".to_owned(),
            email: "known@quantrule.test".to_owned(),
            status: "active".to_owned(),
            created_at: "2026-12-04T00:00:00Z".to_owned(),
            email_verified_at: Some("2026-12-04T00:00:00Z".to_owned()),
        })
        .await
        .expect("user");
    let auth = AuthState {
        store: store.clone(),
        mailer: Some(Arc::new(FailingMailer)),
        config: AuthConfig {
            mode: AuthMode::Accounts,
            registration: Registration::Closed,
            public_url: Some("http://localhost:8081".to_owned()),
            mail: MailConfig::Disabled,
            login_ttl: Duration::from_secs(900),
            session_ttl: Duration::from_secs(86_400),
            login_cooldown: Duration::from_secs(60),
            login_global_per_minute: 60,
            legacy_owner_email: None,
            agent_token_ttl_days: 90,
            code_pepper: "test-pepper".to_owned(),
        },
        tokens: Arc::new(FixedTokens::default()),
        verify_limiter: Arc::new(quantrule_gateway::auth::limiter::AttemptLimiter::default()),
    };
    let state = Arc::new(AppState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        Services {
            auth: Some(Arc::new(auth)),
            auth_mode: AuthMode::Accounts,
            ..Services::default()
        },
    ));
    let known = post(
        &state,
        "/api/v1/auth/request",
        serde_json::json!({"email": "known@quantrule.test"}),
    )
    .await;
    let unknown = post(
        &state,
        "/api/v1/auth/request",
        serde_json::json!({"email": "unknown@quantrule.test"}),
    )
    .await;
    assert_eq!(known.status(), StatusCode::ACCEPTED);
    assert_eq!(unknown.status(), StatusCode::ACCEPTED);
}

#[tokio::test]
async fn verify_attempts_are_rate_limited_before_the_lookup() {
    let fixture = fixture(None).await;
    for attempt in 0..10 {
        let (status, body) = verify(
            &fixture.state,
            "nobody@quantrule.test",
            &format!("WRONG-{attempt}"),
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    }
    let (status, body) = verify(&fixture.state, "nobody@quantrule.test", "WRONG-10").await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
}

#[tokio::test]
async fn invalid_link_token_attempts_do_not_block_a_valid_link_sign_in() {
    let fixture = fixture(None).await;
    let link = request_link_token(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    for attempt in 0..60 {
        let response = post_with_origin(
            &fixture.state,
            "/api/v1/auth/verify",
            serde_json::json!({
                "token": format!("qrl_wrong_{attempt}"),
                "client": "browser",
            }),
            "http://localhost:8081",
        )
        .await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{attempt}");
    }
    let response = post_with_origin(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({"token": link, "client": "browser"}),
        "http://localhost:8081",
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_single_invalid_link_token_is_capped_before_the_lookup() {
    let fixture = fixture(None).await;
    for attempt in 0..10 {
        let response = post_with_origin(
            &fixture.state,
            "/api/v1/auth/verify",
            serde_json::json!({"token": "qrl_same_wrong_token", "client": "browser"}),
            "http://localhost:8081",
        )
        .await;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{attempt}");
    }
    let response = post_with_origin(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({"token": "qrl_same_wrong_token", "client": "browser"}),
        "http://localhost:8081",
    )
    .await;
    assert_eq!(response.status(), StatusCode::TOO_MANY_REQUESTS);
}
