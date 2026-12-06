//! The account boundary: sign-in, one-time credentials, ownership, legacy.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use quantrule_api::{AuthMode, LoginRequest, ProfileId, Registration};
use quantrule_gateway::auth::AuthState;
use quantrule_gateway::auth::mailer::{MailError, MailMessage, Mailer, MemoryMailer};
use quantrule_gateway::auth::model::{LoginRecord, UserRecord};
use quantrule_gateway::auth::store::{AuthStore, MemoryAuthStore};
use quantrule_gateway::auth::token::TokenFactory;
use quantrule_gateway::auth::token::{hash_code, hash_secret};
use quantrule_gateway::config::{AuthConfig, MailConfig};
use quantrule_gateway::profile::{MemoryProfiles, ProfileError, ProfileRecord, ProfileStore};
use quantrule_gateway::server::{AppState, Services, router};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::client::{ClientError, RunCounter, Service};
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

struct FailingMailer;

impl Mailer for FailingMailer {
    fn send(&self, _message: MailMessage) -> BoxFuture<Result<(), MailError>> {
        Box::pin(async { Err(MailError("relay down".to_owned())) })
    }
}

struct FailingRuns;

impl RunCounter for FailingRuns {
    fn run_count(&self, _profile: ProfileId) -> BoxFuture<Result<u64, ClientError>> {
        Box::pin(async {
            Err(ClientError::Unreachable {
                service: Service::Evidence,
                message: "evidence is down".to_owned(),
            })
        })
    }
}

struct Fixture {
    state: Arc<AppState>,
    mailer: Arc<MemoryMailer>,
    profiles: Arc<dyn ProfileStore>,
    store: Arc<MemoryAuthStore>,
}

struct FailingProfiles;

impl ProfileStore for FailingProfiles {
    fn create(&self, _record: ProfileRecord) -> BoxFuture<Result<(), ProfileError>> {
        Box::pin(async { Err(ProfileError::Store("profile store unavailable".to_owned())) })
    }

    fn get(
        &self,
        _profile_id: ProfileId,
    ) -> BoxFuture<Result<Option<ProfileRecord>, ProfileError>> {
        Box::pin(async { Err(ProfileError::Store("profile store unavailable".to_owned())) })
    }

    fn get_owned(
        &self,
        _profile_id: ProfileId,
        _user_id: &str,
    ) -> BoxFuture<Result<Option<ProfileRecord>, ProfileError>> {
        Box::pin(async { Err(ProfileError::Store("profile store unavailable".to_owned())) })
    }

    fn list(&self) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn list_owned(&self, _user_id: &str) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>> {
        Box::pin(async { Ok(Vec::new()) })
    }

    fn claim_unowned(&self, _user_id: &str) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>> {
        Box::pin(async { Err(ProfileError::Store("profile store unavailable".to_owned())) })
    }
}

async fn fixture(legacy_owner: Option<&str>) -> Fixture {
    fixture_with(
        legacy_owner,
        Registration::Open,
        None,
        "http://localhost:8081",
    )
    .await
}

async fn fixture_with(
    legacy_owner: Option<&str>,
    registration: Registration,
    static_dir: Option<std::path::PathBuf>,
    public_url: &str,
) -> Fixture {
    fixture_with_limit(legacy_owner, registration, static_dir, public_url, 60).await
}

async fn fixture_with_limit(
    legacy_owner: Option<&str>,
    registration: Registration,
    static_dir: Option<std::path::PathBuf>,
    public_url: &str,
    login_global_per_minute: u32,
) -> Fixture {
    fixture_with_store(
        legacy_owner,
        registration,
        static_dir,
        public_url,
        login_global_per_minute,
        Arc::new(MemoryProfiles::default()),
    )
    .await
}

async fn fixture_with_store(
    legacy_owner: Option<&str>,
    registration: Registration,
    static_dir: Option<std::path::PathBuf>,
    public_url: &str,
    login_global_per_minute: u32,
    profiles: Arc<dyn ProfileStore>,
) -> Fixture {
    fixture_with_store_and_runs(
        legacy_owner,
        registration,
        static_dir,
        public_url,
        login_global_per_minute,
        profiles,
        None,
    )
    .await
}

async fn fixture_with_store_and_runs(
    legacy_owner: Option<&str>,
    registration: Registration,
    static_dir: Option<std::path::PathBuf>,
    public_url: &str,
    login_global_per_minute: u32,
    profiles: Arc<dyn ProfileStore>,
    runs: Option<Arc<dyn RunCounter>>,
) -> Fixture {
    let store = Arc::new(MemoryAuthStore::default());
    let mailer = Arc::new(MemoryMailer::default());
    let auth = AuthState {
        store: store.clone(),
        mailer: Some(mailer.clone()),
        config: AuthConfig {
            mode: AuthMode::Accounts,
            registration,
            public_url: Some(public_url.to_owned()),
            mail: MailConfig::File {
                directory: std::env::temp_dir().join("quantrule-accounts-test-mail"),
                from: "no-reply@quantrule.test".to_owned(),
            },
            login_ttl: Duration::from_secs(900),
            session_ttl: Duration::from_secs(86_400),
            login_cooldown: Duration::from_secs(60),
            login_global_per_minute,
            legacy_owner_email: legacy_owner.map(str::to_owned),
            agent_token_ttl_days: 90,
            code_pepper: "test-pepper".to_owned(),
        },
        tokens: Arc::new(FixedTokens::default()),
    };
    let config = Config {
        static_dir,
        ..Config::default()
    };
    let state = Arc::new(AppState::with_services(
        &config,
        HealthRegistry::new(),
        Services {
            profiles: Some(profiles.clone()),
            runs,
            auth_mode: AuthMode::Accounts,
            auth: Some(Arc::new(auth)),
            ..Services::default()
        },
    ));
    Fixture {
        state,
        mailer,
        profiles,
        store,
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

async fn verify(state: &Arc<AppState>, email: &str, code: &str) -> (StatusCode, serde_json::Value) {
    let response = post(
        state,
        "/api/v1/auth/verify",
        serde_json::json!({"code": code, "email": email, "client": "cli"}),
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
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", &code).await;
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
    let (status, bob) = verify(&fixture.state, "bob@quantrule.test", &bob_code).await;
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
async fn every_profile_scoped_route_family_refuses_another_users_profile() {
    let fixture = fixture(None).await;
    let alice_code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (_, alice) = verify(&fixture.state, "alice@quantrule.test", &alice_code).await;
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
    let (_, bob) = verify(&fixture.state, "bob@quantrule.test", &bob_code).await;
    let bob_token = bob["session_token"].as_str().expect("bob token").to_owned();
    assert_ne!(alice_token, bob_token);

    let paths = [
        "/catalog",
        "/catalog/datasets",
        "/catalog/configs",
        "/catalog/packs",
        "/datasets/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "/datasets/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/candles",
        "/hypotheses",
        "/hypotheses/deadbeef",
        "/inspect/candles",
        "/inspect/timeframes",
        "/inspect/coverage",
        "/inspect/events",
        "/model/status",
        "/operations",
        "/operations/retention",
        "/overview",
        "/programme",
        "/research/runs",
        "/research/runs/MODEL-2026-12-04-01",
        "/research/baselines",
        "/research/invalidations",
        "/runs",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/annotations",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/artifacts/results.json",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/compare",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/digest",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/equity",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/lineage",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/report",
        "/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/trades",
        "/signals",
        "/signals/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "/signals/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/bytes",
        "/simulation/runs",
        "/simulation/runs/sim-1",
        "/stages/runs",
        "/stages/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "/stages/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/artifacts",
        "/stages/runs/sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/artifacts/report.json",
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
    let (status, body) = verify(&fixture.state, "legacy@quantrule.test", &code).await;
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
async fn the_legacy_claim_keeps_the_profile_identity() {
    let fixture = fixture(Some("legacy@quantrule.test")).await;
    let before = ProfileRecord {
        profile_id: ProfileId::parse("default").expect("profile"),
        name: "Default".to_owned(),
        created_at: "2026-11-13T00:00:00Z".to_owned(),
        owner_user_id: None,
    };
    fixture
        .profiles
        .create(before.clone())
        .await
        .expect("create default");
    let code = request_code(&fixture.state, &fixture.mailer, "legacy@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "legacy@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let after = fixture
        .profiles
        .get(before.profile_id.clone())
        .await
        .expect("read default")
        .expect("default");
    assert_eq!(after.profile_id, before.profile_id);
    assert_eq!(after.name, before.name);
    assert_eq!(after.created_at, before.created_at);
    assert!(after.owner_user_id.is_some());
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
async fn a_profile_create_failure_fails_the_sign_in() {
    let fixture = fixture_with_store(
        None,
        Registration::Open,
        None,
        "http://localhost:8081",
        60,
        Arc::new(FailingProfiles),
    )
    .await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
}

#[tokio::test]
async fn a_browser_cookie_is_httponly_and_a_cookie_mutation_needs_origin() {
    let fixture = fixture(None).await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let response = post(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({"code": code, "email": "alice@quantrule.test", "client": "browser"}),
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
async fn an_https_public_url_marks_the_cookie_secure() {
    let fixture = fixture_with(None, Registration::Open, None, "https://quantrule.test").await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let response = post(
        &fixture.state,
        "/api/v1/auth/verify",
        serde_json::json!({"code": code, "email": "alice@quantrule.test", "client": "browser"}),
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
async fn a_profile_count_failure_does_not_burn_the_sign_in() {
    let fixture = fixture_with_store_and_runs(
        None,
        Registration::Open,
        None,
        "http://localhost:8081",
        60,
        Arc::new(MemoryProfiles::default()),
        Some(Arc::new(FailingRuns)),
    )
    .await;
    let code = request_code(&fixture.state, &fixture.mailer, "alice@quantrule.test").await;
    let (status, body) = verify(&fixture.state, "alice@quantrule.test", &code).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["session_token"].is_string());
    let profiles = body["profiles"].as_array().expect("profiles");
    assert_eq!(profiles.len(), 1);
    assert_eq!(profiles[0]["name"], "alice");
    assert!(
        profiles[0].get("datasets").is_none(),
        "the sign-in response carries a light profile"
    );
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
