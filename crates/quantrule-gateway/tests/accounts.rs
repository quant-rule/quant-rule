//! The account boundary: sign-in, one-time credentials, ownership, legacy.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use quantrule_api::{AuthMode, LoginRequest, ProfileId, Registration};
use quantrule_gateway::auth::AuthState;
use quantrule_gateway::auth::mailer::MemoryMailer;
use quantrule_gateway::auth::store::{AuthStore, MemoryAuthStore};
use quantrule_gateway::auth::token::TokenFactory;
use quantrule_gateway::config::{AuthConfig, MailConfig};
use quantrule_gateway::profile::{MemoryProfiles, ProfileRecord, ProfileStore};
use quantrule_gateway::server::{AppState, Services, router};
use quantrule_runtime::{Config, HealthRegistry};
use tower::ServiceExt;

#[derive(Default)]
struct FixedTokens {
    counter: AtomicU64,
}

impl TokenFactory for FixedTokens {
    fn login_token(&self) -> String {
        format!("qrl_fixed_{}", self.next())
    }

    fn session_token(&self, agent: bool) -> String {
        if agent {
            format!("qra_fixed_{}", self.next())
        } else {
            format!("qrs_fixed_{}", self.next())
        }
    }

    fn code(&self) -> String {
        let value = self.next();
        format!("ABCD-EF{value:02}")
    }

    fn id(&self) -> String {
        format!("{:032x}", self.next())
    }
}

impl FixedTokens {
    fn next(&self) -> u64 {
        self.counter.fetch_add(1, Ordering::SeqCst)
    }
}

struct Fixture {
    state: Arc<AppState>,
    mailer: Arc<MemoryMailer>,
    profiles: Arc<MemoryProfiles>,
}

async fn fixture(legacy_owner: Option<&str>) -> Fixture {
    let store: Arc<dyn AuthStore> = Arc::new(MemoryAuthStore::default());
    let mailer = Arc::new(MemoryMailer::default());
    let profiles = Arc::new(MemoryProfiles::default());
    let auth = AuthState {
        store,
        mailer: Some(mailer.clone()),
        config: AuthConfig {
            mode: AuthMode::Accounts,
            registration: Registration::Open,
            public_url: Some("http://localhost:8081".to_owned()),
            mail: MailConfig::File {
                directory: std::env::temp_dir().join("quantrule-accounts-test-mail"),
                from: "no-reply@quantrule.test".to_owned(),
            },
            login_ttl: Duration::from_secs(900),
            session_ttl: Duration::from_secs(86_400),
            login_cooldown: Duration::from_secs(60),
            legacy_owner_email: legacy_owner.map(str::to_owned),
            agent_token_ttl_days: 90,
        },
        tokens: Arc::new(FixedTokens::default()),
    };
    let state = Arc::new(AppState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        Services {
            profiles: Some(profiles.clone()),
            auth_mode: AuthMode::Accounts,
            auth: Some(Arc::new(auth)),
            ..Services::default()
        },
    ));
    Fixture {
        state,
        mailer,
        profiles,
    }
}

async fn post(
    state: &Arc<AppState>,
    path: &str,
    body: serde_json::Value,
) -> axum::response::Response {
    router(Arc::clone(state))
        .oneshot(
            Request::post(path)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("response")
}

async fn verify(state: &Arc<AppState>, code: &str) -> (StatusCode, serde_json::Value) {
    let response = post(
        state,
        "/api/v1/auth/verify",
        serde_json::json!({"code": code, "client": "cli"}),
    )
    .await;
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 65_536)
        .await
        .expect("body");
    (status, serde_json::from_slice(&body).expect("json"))
}

async fn request_code(state: &Arc<AppState>, mailer: &MemoryMailer, email: &str) -> String {
    let response = post(
        state,
        "/api/v1/auth/request",
        serde_json::to_value(LoginRequest {
            email: email.to_owned(),
        })
        .expect("request body"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let message = mailer.last().expect("a sign-in email");
    assert_eq!(message.to, email);
    let line = message
        .text
        .lines()
        .find(|line| line.starts_with("Code: "))
        .expect("a code line");
    line.trim_start_matches("Code: ").to_owned()
}

async fn profiles(
    state: &Arc<AppState>,
    token: &str,
) -> (StatusCode, Vec<quantrule_api::ProfileSummary>) {
    let response = router(Arc::clone(state))
        .oneshot(
            Request::get("/api/v1/profiles")
                .header(header::AUTHORIZATION, format!("Bearer {token}"))
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let body = axum::body::to_bytes(response.into_body(), 65_536)
        .await
        .expect("body");
    let value = serde_json::from_slice(&body).unwrap_or_default();
    (status, value)
}

#[tokio::test]
async fn a_user_can_sign_in_and_only_sees_their_own_profiles() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, body) = verify(&fixture.state, &code).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let token = body["session_token"]
        .as_str()
        .expect("cli token")
        .to_owned();
    let response_profiles = body["profiles"].as_array().expect("profiles");
    assert_eq!(response_profiles.len(), 1);
    assert_eq!(response_profiles[0]["name"], "alice");

    let (status, list) = profiles(&fixture.state, &token).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list.len(), 1);

    let bob_code = request_code(&fixture.state, &fixture.mailer, "bob@quantrule.test").await;
    let (status, bob) = verify(&fixture.state, &bob_code).await;
    assert_eq!(status, StatusCode::OK, "{bob}");
    let bob_token = bob["session_token"].as_str().expect("bob token");
    assert_ne!(token, bob_token);

    let alice_profile = list[0].profile_id.as_str().to_owned();
    let response = router(Arc::clone(&fixture.state))
        .oneshot(
            Request::get("/api/v1/catalog/datasets")
                .header(header::AUTHORIZATION, format!("Bearer {bob_token}"))
                .header("x-quantrule-profile", &alice_profile)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn every_profile_scoped_route_refuses_another_users_profile() {
    let fixture = fixture(None).await;
    let alice_code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (_, alice) = verify(&fixture.state, &alice_code).await;
    let alice_token = alice["session_token"]
        .as_str()
        .expect("alice token")
        .to_owned();
    let alice_profile = alice["profiles"]
        .as_array()
        .and_then(|profiles| profiles.first())
        .and_then(|profile| profile["profile_id"].as_str())
        .expect("alice profile")
        .to_owned();
    let bob_code = request_code(&fixture.state, &fixture.mailer, "bob@quantrule.test").await;
    let (_, bob) = verify(&fixture.state, &bob_code).await;
    let bob_token = bob["session_token"].as_str().expect("bob token").to_owned();
    assert_ne!(alice_token, bob_token);

    let paths = [
        "/runs",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/report",
        "/stages/runs",
        "/stages/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "/research/runs",
        "/research/baselines",
        "/simulation/runs",
        "/catalog/datasets",
        "/catalog/configs",
        "/catalog/packs",
        "/overview",
        "/programme",
        "/hypotheses",
        "/inspect/candles",
        "/inspect/events",
        "/datasets/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/candles",
        "/operations",
        "/signals",
    ];
    for path in paths {
        let response = router(Arc::clone(&fixture.state))
            .oneshot(
                Request::get(path)
                    .header(header::AUTHORIZATION, format!("Bearer {bob_token}"))
                    .header("x-quantrule-profile", &alice_profile)
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(
            response.status(),
            StatusCode::NOT_FOUND,
            "bob was not refused on {path}"
        );
    }
}

#[tokio::test]
async fn a_link_or_code_is_single_use() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, _) = verify(&fixture.state, &code).await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = verify(&fixture.state, &code).await;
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
async fn the_configured_legacy_owner_claims_the_unowned_profile() {
    let fixture = fixture(Some("legacy@quantrule.test")).await;
    fixture
        .profiles
        .create(ProfileRecord {
            profile_id: ProfileId::parse("default").expect("profile"),
            name: "Default".to_owned(),
            created_at: "2026-11-13T00:00:00Z".to_owned(),
            owner_user_id: None,
        })
        .await
        .expect("create default");
    let code = request_code(&fixture.state, &fixture.mailer, "legacy@quantrule.test").await;
    let (status, body) = verify(&fixture.state, &code).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let response_profiles = body["profiles"].as_array().expect("profiles");
    assert!(
        response_profiles
            .iter()
            .any(|profile| profile["profile_id"] == "default"),
        "{body}"
    );
    let token = body["session_token"].as_str().expect("token");
    let (status, list) = profiles(&fixture.state, token).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        list.iter()
            .any(|profile| profile.profile_id.as_str() == "default")
    );
}

#[tokio::test]
async fn an_invalid_code_does_not_create_a_session() {
    let fixture = fixture(None).await;
    let (status, body) = verify(&fixture.state, "NOPE-NOPE").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
}
