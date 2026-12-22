//! Shared fixtures and helpers for the account integration tests.
//!
//! The sign-in, limits, session, and token cases share one in-process gateway
//! fixture. The helpers here build it and issue the HTTP requests; the case
//! modules own only their assertions.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use crate::common::router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use quantrule_api::{AuthMode, LoginRequest, ProfileId, Registration};
use quantrule_gateway::auth::AuthState;
use quantrule_gateway::auth::mailer::{MailError, MailMessage, Mailer, MemoryMailer};
use quantrule_gateway::auth::store::MemoryAuthStore;
use quantrule_gateway::auth::token::TokenFactory;
use quantrule_gateway::config::{AuthConfig, MailConfig};
use quantrule_gateway::profile::{MemoryProfiles, ProfileError, ProfileRecord, ProfileStore};
use quantrule_gateway::server::{AppState, Services};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::client::{ClientError, RunCounter, Service};
use quantrule_runtime::{Config, HealthRegistry};
use tower::ServiceExt;

#[derive(Default)]
pub(super) struct FixedTokens {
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

pub(super) struct FailingMailer;

impl Mailer for FailingMailer {
    fn send(&self, _message: MailMessage) -> BoxFuture<Result<(), MailError>> {
        Box::pin(async { Err(MailError("relay down".to_owned())) })
    }
}

pub(super) struct FailingRuns;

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

pub(super) struct Fixture {
    pub(super) state: Arc<AppState>,
    pub(super) mailer: Arc<MemoryMailer>,
    pub(super) profiles: Arc<dyn ProfileStore>,
    pub(super) store: Arc<MemoryAuthStore>,
}

pub(super) struct FailingProfiles;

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

pub(super) async fn fixture(legacy_owner: Option<&str>) -> Fixture {
    fixture_with(
        legacy_owner,
        Registration::Open,
        None,
        "http://localhost:8081",
    )
    .await
}

pub(super) async fn fixture_with(
    legacy_owner: Option<&str>,
    registration: Registration,
    static_dir: Option<std::path::PathBuf>,
    public_url: &str,
) -> Fixture {
    fixture_with_limit(legacy_owner, registration, static_dir, public_url, 60).await
}

pub(super) async fn fixture_with_limit(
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

pub(super) async fn fixture_with_store(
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

pub(super) async fn fixture_with_store_and_runs(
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
        verify_limiter: Arc::new(quantrule_gateway::auth::limiter::AttemptLimiter::default()),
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

pub(super) async fn post(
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

/// POST one JSON body with the browser Origin required by a cookie mutation.
pub(super) async fn post_with_origin(
    state: &Arc<AppState>,
    path: &str,
    body: serde_json::Value,
    origin: &str,
) -> axum::response::Response {
    router(Arc::clone(state))
        .oneshot(
            Request::post(path)
                .header("content-type", "application/json")
                .header(header::ORIGIN, origin)
                .body(Body::from(body.to_string()))
                .expect("request"),
        )
        .await
        .expect("response")
}

pub(super) async fn verify(
    state: &Arc<AppState>,
    email: &str,
    code: &str,
) -> (StatusCode, serde_json::Value) {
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

pub(super) async fn request_link_token(
    state: &Arc<AppState>,
    mailer: &MemoryMailer,
    email: &str,
) -> String {
    let message = request_login_message(state, mailer, email).await;
    let line = message
        .text
        .lines()
        .find(|line| line.starts_with("Link: "))
        .expect("a link line");
    line.trim_start_matches("Link: ")
        .split_once("#token=")
        .map(|(_, token)| token.to_owned())
        .expect("a link token")
}

pub(super) async fn request_code(
    state: &Arc<AppState>,
    mailer: &MemoryMailer,
    email: &str,
) -> String {
    let message = request_login_message(state, mailer, email).await;
    let line = message
        .text
        .lines()
        .find(|line| line.starts_with("Code: "))
        .expect("a code line");
    line.trim_start_matches("Code: ").to_owned()
}

async fn request_login_message(
    state: &Arc<AppState>,
    mailer: &MemoryMailer,
    email: &str,
) -> MailMessage {
    let before = mailer.messages().len();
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
    let message = tokio::time::timeout(std::time::Duration::from_secs(2), async {
        loop {
            let messages = mailer.messages();
            if messages.len() > before
                && let Some(message) = messages.last()
                && message.to == email
            {
                break message.clone();
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("a sign-in email");
    assert_eq!(message.to, email);
    message
}

pub(super) async fn profiles(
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
