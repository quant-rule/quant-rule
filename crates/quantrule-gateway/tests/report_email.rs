//! The on-demand report-email route.
//!
//! The tests bind a real gateway router to a fake evidence upstream and an
//! in-memory account store. The mailer is scripted, so no socket and no live
//! mailbox is needed.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use common::router;
use quantrule_api::{
    AuthMode, Digest, NotificationPreferences, PROFILE_HEADER, ProfileId, Registration, SessionKind,
};
use quantrule_gateway::auth::mailer::{MailError, MailMessage, Mailer, MemoryMailer};
use quantrule_gateway::auth::model::{SessionRecord, UserRecord};
use quantrule_gateway::auth::store::{AuthStore, MemoryAuthStore};
use quantrule_gateway::auth::token::{TokenFactory, hash_secret};
use quantrule_gateway::auth::{AuthState, now_seconds, shifted};
use quantrule_gateway::config::{AuthConfig, MailConfig};
use quantrule_gateway::profile::{MemoryProfiles, ProfileRecord, ProfileStore};
use quantrule_gateway::server::{AppState, Services};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::client::{HttpServiceClient, Service};
use quantrule_runtime::{Config, HealthRegistry};
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN: &str = "qrs_report_test";

fn valid_run_id(index: u64) -> String {
    format!("sha256:{index:064x}")
}

#[derive(Default)]
struct FixedTokens {
    counter: AtomicU64,
}

impl TokenFactory for FixedTokens {
    fn login_token(&self) -> String {
        format!("qrl_{}", self.next())
    }

    fn session_token(&self, agent: bool) -> String {
        if agent {
            format!("qra_{}", self.next())
        } else {
            format!("qrs_{}", self.next())
        }
    }

    fn code(&self) -> String {
        format!("CODE-{:04}", self.next())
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

#[derive(Clone)]
struct FakeArtifact {
    name: String,
    bytes: Vec<u8>,
    declared_sha256: String,
}

#[derive(Clone)]
struct FakeEvidence {
    status: String,
    missing: bool,
    config_failure: bool,
    report_failure: bool,
    pdf: Vec<u8>,
    config_files: Vec<(String, String)>,
    artifacts: Vec<FakeArtifact>,
}

impl FakeEvidence {
    fn new(status: &str, missing: bool) -> Self {
        Self {
            status: status.to_owned(),
            missing,
            config_failure: false,
            report_failure: false,
            pdf: b"%PDF-1.7\nfake document bytes".to_vec(),
            config_files: Vec::new(),
            artifacts: Vec::new(),
        }
    }
}

async fn evidence(State(fake): State<FakeEvidence>, uri: Uri) -> Response {
    let path = uri.path();
    if fake.missing {
        return StatusCode::NOT_FOUND.into_response();
    }
    if path.ends_with("/report.pdf") {
        return (
            [(axum::http::header::CONTENT_TYPE, "application/pdf")],
            fake.pdf.clone(),
        )
            .into_response();
    }
    if path.starts_with("/internal/v1/configs/") {
        if fake.config_failure {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
        if fake.config_files.is_empty() {
            return StatusCode::NOT_FOUND.into_response();
        }
        let files: serde_json::Map<String, Value> = fake
            .config_files
            .iter()
            .map(|(name, body)| (name.clone(), json!(body)))
            .collect();
        return Json(json!({ "files": files })).into_response();
    }
    if let Some((_, name)) = path.split_once("/artifacts/") {
        if name == "missing.json" {
            return StatusCode::NOT_FOUND.into_response();
        }
        let Some(artifact) = fake.artifacts.iter().find(|item| item.name == name) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        return (
            [(axum::http::header::CONTENT_TYPE, "application/octet-stream")],
            artifact.bytes.clone(),
        )
            .into_response();
    }
    if path.ends_with("/report") {
        if fake.report_failure {
            return StatusCode::SERVICE_UNAVAILABLE.into_response();
        }
        return StatusCode::NOT_FOUND.into_response();
    }
    if path.contains("/runs/") {
        let artifacts: Vec<Value> = fake
            .artifacts
            .iter()
            .map(|artifact| {
                json!({
                    "name": artifact.name,
                    "bytes": artifact.bytes.len(),
                    "sha256": artifact.declared_sha256,
                })
            })
            .collect();
        return Json(json!({
            "run_id": format!("sha256:{}", "b".repeat(64)),
            "status": fake.status,
            "owner": "alice",
            "config_id": "cfg_1",
            "stages": [],
            "provenance": {
                "data_version": format!("sha256:{}", "c".repeat(64)),
                "config_hash": format!("sha256:{}", "d".repeat(64)),
                "model_version": "model:price-core@2026-12-12",
                "image_digest": format!("sha256:{}", "e".repeat(64))
            },
            "artifacts": artifacts,
            "digest": format!("sha256:{}", "a".repeat(64)),
            "error": null,
            "allowed_actions": []
        }))
        .into_response();
    }
    StatusCode::NOT_FOUND.into_response()
}

async fn start_evidence(fake: FakeEvidence) -> SocketAddr {
    let app = Router::new().fallback(evidence).with_state(fake);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("upstream");
    });
    address
}

struct FlakyMailer {
    failures: AtomicUsize,
    sent: MemoryMailer,
}

impl Mailer for FlakyMailer {
    fn send(&self, message: MailMessage) -> BoxFuture<Result<(), MailError>> {
        if self
            .failures
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            })
            .is_ok()
        {
            return Box::pin(async { Err(MailError("relay down".to_owned())) });
        }
        self.sent.send(message)
    }
}

struct Fixture {
    state: Arc<AppState>,
    store: Arc<MemoryAuthStore>,
}

async fn build(
    verified: bool,
    owner: &str,
    status: &str,
    missing: bool,
    mailer: Option<Arc<dyn Mailer>>,
) -> Fixture {
    build_fake(verified, owner, FakeEvidence::new(status, missing), mailer).await
}

async fn build_fake(
    verified: bool,
    owner: &str,
    fake: FakeEvidence,
    mailer: Option<Arc<dyn Mailer>>,
) -> Fixture {
    let address = start_evidence(fake).await;
    let store = Arc::new(MemoryAuthStore::default());
    store
        .create_user(UserRecord {
            user_id: "user-1".to_owned(),
            email: "alice@quantrule.test".to_owned(),
            status: "active".to_owned(),
            created_at: "2026-12-06T00:00:00Z".to_owned(),
            email_verified_at: verified.then(|| "2026-12-06T00:00:00Z".to_owned()),
        })
        .await
        .expect("the user");
    store
        .set_preferences(
            "user-1",
            NotificationPreferences {
                run_succeeded: false,
                run_failed: false,
                research_decided: false,
            },
            "2026-12-06T00:00:00Z",
        )
        .await
        .expect("the preferences");
    store
        .create_session(SessionRecord {
            session_id: "session-1".to_owned(),
            user_id: "user-1".to_owned(),
            token_hash: hash_secret(TOKEN),
            kind: SessionKind::Cli,
            label: None,
            created_at: "2026-12-06T00:00:00Z".to_owned(),
            last_used_at: None,
            expires_at: shifted(now_seconds().expect("the clock"), 86_400),
            revoked_at: None,
        })
        .await
        .expect("the session");
    let profiles = Arc::new(MemoryProfiles::default());
    profiles
        .create(ProfileRecord {
            profile_id: ProfileId::parse("alice").expect("the profile id"),
            name: "Alice research".to_owned(),
            created_at: "2026-12-06T00:00:00Z".to_owned(),
            owner_user_id: Some(owner.to_owned()),
        })
        .await
        .expect("the profile");
    let auth = AuthState {
        store: store.clone(),
        mailer,
        config: AuthConfig {
            mode: AuthMode::Accounts,
            registration: Registration::Open,
            public_url: Some("http://localhost:8081".to_owned()),
            mail: MailConfig::File {
                directory: std::env::temp_dir().join("quantrule-report-email-test"),
                from: "no-reply@quantrule.test".to_owned(),
            },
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
    let upstream = HttpServiceClient::new(Service::Evidence, &format!("http://{address}"))
        .expect("the evidence client");
    let state = Arc::new(AppState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        Services {
            profiles: Some(profiles),
            upstream: Some(Arc::new(
                HttpServiceClient::new(Service::Data, &format!("http://{address}"))
                    .expect("the data client"),
            )),
            evidence_upstream: Some(Arc::new(upstream)),
            auth_mode: AuthMode::Accounts,
            auth: Some(Arc::new(auth)),
            ..Services::default()
        },
    ));
    Fixture { state, store }
}

async fn fixture(
    verified: bool,
    owner: &str,
    status: &str,
    missing: bool,
) -> (Fixture, Arc<MemoryMailer>) {
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build(verified, owner, status, missing, Some(mailer.clone())).await;
    (fixture, mailer)
}

async fn request(
    state: Arc<AppState>,
    token: Option<&str>,
    profile: &str,
    run_id: &str,
) -> (StatusCode, Value) {
    let mut builder = Request::post(format!("/api/v1/runs/{run_id}/email"));
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    if !profile.is_empty() {
        builder = builder.header(PROFILE_HEADER, profile);
    }
    let response = router(state)
        .oneshot(builder.body(Body::empty()).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body")
        .to_vec();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

async fn get_request(state: Arc<AppState>, profile: &str, path: &str) -> (StatusCode, Value) {
    let request = Request::get(path)
        .header("authorization", format!("Bearer {TOKEN}"))
        .header(PROFILE_HEADER, profile)
        .body(Body::empty())
        .expect("request");
    let response = router(state).oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body")
        .to_vec();
    let value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, value)
}

#[tokio::test]
async fn a_preview_is_read_only_and_reports_the_plan() {
    let (fixture, mailer) = fixture(true, "user-1", "succeeded", false).await;
    let (status, body) = get_request(
        fixture.state.clone(),
        "alice",
        &format!("/api/v1/runs/{}/email/preview", valid_run_id(1)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["document_kind"], "run_report");
    assert_eq!(body["source_id"], valid_run_id(1));
    assert_eq!(body["recipient"], "alice@quantrule.test");
    assert_eq!(body["already_sent"], false);
    assert!(body["message_bytes"].as_u64().is_some());
    assert_eq!(body["attachments"][0]["name"], "run-report.pdf");
    assert_eq!(mailer.messages().len(), 0, "preview never sends");
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", "1970-01-01T00:00:00Z", None)
            .await
            .expect("count"),
        0,
        "preview never claims an email"
    );
    let (status, sent) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(sent["sent"], true);
    assert_eq!(mailer.messages().len(), 1);
}

#[tokio::test]
async fn the_first_request_sends_and_a_repeat_sends_nothing() {
    let (fixture, mailer) = fixture(true, "user-1", "succeeded", false).await;
    let (status, body) = request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        &valid_run_id(1),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["sent"], true);
    assert_eq!(body["recipient"], "alice@quantrule.test");
    assert!(body["email_id"].as_str().is_some());
    assert!(body["sent_at"].as_str().is_some());
    assert!(body["message_bytes"].as_u64().is_some(), "{body}");
    let attachments = body["attachments"].as_array().expect("attachments");
    assert_eq!(attachments.len(), 1, "{body}");
    assert_eq!(attachments[0]["name"], "run-report.pdf");
    assert_eq!(attachments[0]["kind"], "run_report_pdf");
    assert_eq!(attachments[0]["included"], true);
    assert_eq!(mailer.messages().len(), 1);
    assert_eq!(mailer.messages()[0].to, "alice@quantrule.test");
    assert!(mailer.messages()[0].subject.contains(&valid_run_id(1)));
    assert_eq!(mailer.messages()[0].attachments.len(), 1);
    assert_eq!(mailer.messages()[0].attachments[0].name, "run-report.pdf");
    assert_eq!(
        mailer.messages()[0].attachments[0].content_type,
        "application/pdf"
    );

    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["sent"], false);
    assert_eq!(body["reason"], "already_sent");
    assert_eq!(body["message_bytes"], Value::Null);
    assert_eq!(body["attachments"], json!([]));
    assert_eq!(mailer.messages().len(), 1, "a repeat sends once");
    let since = shifted(now_seconds().expect("the clock"), -3_600);
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", &since, None)
            .await
            .expect("the count"),
        1,
        "the email log is the audit record"
    );
}

#[tokio::test]
async fn the_eleventh_report_email_in_an_hour_is_rate_limited() {
    let (fixture, mailer) = fixture(true, "user-1", "succeeded", false).await;
    let now = shifted(now_seconds().expect("the clock"), 0);
    for index in 0..10 {
        let claimed = fixture
            .store
            .claim_email(
                &format!("email-{index}"),
                "user-1",
                "report",
                &valid_run_id(index),
                &now,
                &now,
            )
            .await
            .expect("the claim");
        assert!(claimed);
    }
    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(10)).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "report.rate_limited");
    assert_eq!(mailer.messages().len(), 0);
}

#[tokio::test]
async fn an_unverified_email_and_a_missing_mailer_are_mail_unavailable() {
    let (unverified, _) = fixture(false, "user-1", "succeeded", false).await;
    let (status, body) = request(unverified.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"]["code"], "mail.unavailable");

    let missing = build(true, "user-1", "succeeded", false, None).await;
    let (status, body) = request(missing.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"]["code"], "mail.unavailable");
}

#[tokio::test]
async fn another_users_profile_is_not_found() {
    let (fixture, _) = fixture(true, "user-2", "succeeded", false).await;
    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "profile.not_found");
}

#[tokio::test]
async fn an_unknown_run_and_a_non_succeeded_run_are_refused() {
    let (missing, _) = fixture(true, "user-1", "succeeded", true).await;
    let (status, body) = request(missing.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "run.not_found");

    let (running, _) = fixture(true, "user-1", "running", false).await;
    let (status, body) = request(running.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "run.invalid");
}

#[tokio::test]
async fn an_unauthenticated_request_is_401() {
    let (fixture, _) = fixture(true, "user-1", "succeeded", false).await;
    let (status, body) = request(fixture.state, None, "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "auth.required");
}

#[tokio::test]
async fn a_failed_send_can_be_reclaimed_and_sent_once() {
    let mailer = Arc::new(FlakyMailer {
        failures: AtomicUsize::new(1),
        sent: MemoryMailer::default(),
    });
    let fixture = build(
        true,
        "user-1",
        "succeeded",
        false,
        Some(mailer.clone() as Arc<dyn Mailer>),
    )
    .await;
    let (status, body) = request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        &valid_run_id(1),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["error"]["code"], "mail.unavailable");
    assert_eq!(mailer.sent.messages().len(), 0);

    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["sent"], true);
    assert_eq!(
        mailer.sent.messages().len(),
        1,
        "the failed row is reclaimed"
    );
}

#[tokio::test]
async fn the_email_attaches_pdf_configs_and_artifacts_in_priority_order() {
    let mut fake = FakeEvidence::new("succeeded", false);
    fake.pdf = b"%PDF-1.7\nserver document\n".to_vec();
    fake.config_files = vec![
        ("a.json".to_owned(), "{\"a\":1}".to_owned()),
        ("b.json".to_owned(), "{\"b\":2}".to_owned()),
    ];
    let artifact_bytes = b"{\"ok\":true}\n".to_vec();
    let artifact_sha = Digest::sha256(&artifact_bytes).to_string();
    fake.artifacts.push(FakeArtifact {
        name: "results.json".to_owned(),
        bytes: artifact_bytes.clone(),
        declared_sha256: artifact_sha,
    });
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build_fake(
        true,
        "user-1",
        fake,
        Some(mailer.clone() as Arc<dyn Mailer>),
    )
    .await;
    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let attachments = body["attachments"].as_array().expect("attachments");
    let names: Vec<&str> = attachments
        .iter()
        .map(|item| item["name"].as_str().expect("name"))
        .collect();
    assert_eq!(
        names,
        vec![
            "run-report.pdf",
            "config/a.json",
            "config/b.json",
            "results.json"
        ],
        "{body}"
    );
    assert!(attachments.iter().all(|item| item["included"] == true));
    let message = &mailer.messages()[0];
    assert_eq!(
        message
            .attachments
            .iter()
            .map(|item| item.name.as_str())
            .collect::<Vec<_>>(),
        names
    );
    assert_eq!(message.attachments[3].bytes, artifact_bytes);
    let pdf = &message.attachments[0];
    assert_eq!(pdf.bytes, b"%PDF-1.7\nserver document\n");
    assert!(body["message_bytes"].as_u64().expect("message_bytes") > 0);
}

#[tokio::test]
async fn an_omitted_or_mismatched_candidate_is_listed_and_manifested() {
    let mut fake = FakeEvidence::new("succeeded", false);
    fake.pdf = b"%PDF-1.7\nserver document\n".to_vec();
    let actual = b"{\"ok\":true}\n".to_vec();
    fake.artifacts.push(FakeArtifact {
        name: "results.json".to_owned(),
        bytes: actual,
        declared_sha256: format!("sha256:{}", "0".repeat(64)),
    });
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build_fake(
        true,
        "user-1",
        fake,
        Some(mailer.clone() as Arc<dyn Mailer>),
    )
    .await;
    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let attachments = body["attachments"].as_array().expect("attachments");
    assert_eq!(attachments.len(), 3, "{body}");
    assert_eq!(attachments[0]["name"], "run-report.pdf");
    assert_eq!(attachments[1]["name"], "results.json");
    assert_eq!(attachments[1]["included"], false);
    assert_eq!(attachments[1]["reason"], "hash_mismatch");
    assert_eq!(attachments[2]["name"], "delivery-manifest.json");
    assert_eq!(attachments[2]["kind"], "delivery_manifest");
    assert_eq!(attachments[2]["included"], true);
    let message = &mailer.messages()[0];
    assert!(
        message
            .text
            .contains("1 attachment candidate(s) were omitted")
    );
    assert_eq!(message.attachments.len(), 2);
    let manifest = message
        .attachments
        .iter()
        .find(|attachment| attachment.name == "delivery-manifest.json")
        .expect("manifest attachment");
    let manifest_value: Value = serde_json::from_slice(&manifest.bytes).expect("manifest JSON");
    assert_eq!(
        manifest_value["schema"],
        "quantrule.email-delivery-manifest/v1"
    );
    assert_eq!(
        manifest_value["attachments"].as_array().map(Vec::len),
        Some(2)
    );
    assert_eq!(manifest_value["attachments"][1]["included"], false);
    assert_eq!(manifest_value["attachments"][1]["reason"], "hash_mismatch");
}

#[tokio::test]
async fn an_artifact_over_the_encoded_message_cap_is_omitted_with_the_manifest() {
    let mut fake = FakeEvidence::new("succeeded", false);
    fake.pdf = b"%PDF-1.7\nsmall document\n".to_vec();
    let large = vec![b'x'; 11 * 1024 * 1024];
    let large_sha = Digest::sha256(&large).to_string();
    fake.artifacts.push(FakeArtifact {
        name: "large.bin".to_owned(),
        bytes: large,
        declared_sha256: large_sha,
    });
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build_fake(
        true,
        "user-1",
        fake,
        Some(mailer.clone() as Arc<dyn Mailer>),
    )
    .await;
    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let attachments = body["attachments"].as_array().expect("attachments");
    assert_eq!(attachments[1]["name"], "large.bin");
    assert_eq!(attachments[1]["included"], false);
    assert_eq!(attachments[1]["reason"], "message_cap");
    assert_eq!(attachments[2]["name"], "delivery-manifest.json");
    assert_eq!(attachments[2]["included"], true);
    let message_bytes = body["message_bytes"].as_u64().expect("message_bytes");
    assert!(message_bytes <= 10 * 1024 * 1024, "{message_bytes}");
    let message = &mailer.messages()[0];
    assert!(
        !message
            .attachments
            .iter()
            .any(|attachment| attachment.name == "large.bin")
    );
}

#[tokio::test]
async fn a_pdf_that_cannot_fit_the_message_cap_fails_closed() {
    let mut fake = FakeEvidence::new("succeeded", false);
    let mut pdf = b"%PDF-1.7\n".to_vec();
    pdf.resize(10 * 1024 * 1024 - 1024, b'x');
    fake.pdf = pdf;
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build_fake(
        true,
        "user-1",
        fake,
        Some(mailer.clone() as Arc<dyn Mailer>),
    )
    .await;
    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["error"]["code"], "service.unavailable");
    assert_eq!(mailer.messages().len(), 0, "no partial message is sent");
}

#[tokio::test]
async fn an_unavailable_artifact_is_omitted_with_its_reason_and_manifest() {
    let mut fake = FakeEvidence::new("succeeded", false);
    let missing = b"{\"missing\":true}\n".to_vec();
    let missing_sha = Digest::sha256(&missing).to_string();
    fake.artifacts.push(FakeArtifact {
        name: "missing.json".to_owned(),
        bytes: missing,
        declared_sha256: missing_sha,
    });
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build_fake(
        true,
        "user-1",
        fake,
        Some(mailer.clone() as Arc<dyn Mailer>),
    )
    .await;
    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let attachments = body["attachments"].as_array().expect("attachments");
    assert_eq!(attachments[1]["name"], "missing.json");
    assert_eq!(attachments[1]["included"], false);
    assert_eq!(attachments[1]["reason"], "unavailable");
    assert_eq!(attachments[2]["name"], "delivery-manifest.json");
    let message = &mailer.messages()[0];
    assert_eq!(message.attachments.len(), 2);
}

#[tokio::test]
async fn a_config_upstream_failure_fails_closed_without_sending() {
    let mut fake = FakeEvidence::new("succeeded", false);
    fake.config_failure = true;
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build_fake(
        true,
        "user-1",
        fake,
        Some(mailer.clone() as Arc<dyn Mailer>),
    )
    .await;
    for _ in 0..2 {
        let (status, body) = request(
            Arc::clone(&fixture.state),
            Some(TOKEN),
            "alice",
            &valid_run_id(1),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
        assert_eq!(body["error"]["code"], "service.unavailable");
    }
    assert_eq!(mailer.messages().len(), 0, "no partial message is sent");
}

#[tokio::test]
async fn a_report_upstream_failure_fails_closed_without_sending() {
    let mut fake = FakeEvidence::new("succeeded", false);
    fake.report_failure = true;
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build_fake(
        true,
        "user-1",
        fake,
        Some(mailer.clone() as Arc<dyn Mailer>),
    )
    .await;
    for _ in 0..2 {
        let (status, body) = request(
            Arc::clone(&fixture.state),
            Some(TOKEN),
            "alice",
            &valid_run_id(1),
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
        assert_eq!(body["error"]["code"], "service.unavailable");
    }
    assert_eq!(mailer.messages().len(), 0, "no partial message is sent");
}

#[tokio::test]
async fn a_missing_config_and_report_are_stated_in_the_body() {
    let (fixture, mailer) = fixture(true, "user-1", "succeeded", false).await;
    let (status, body) = request(fixture.state, Some(TOKEN), "alice", &valid_run_id(1)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let text = &mailer.messages()[0].text;
    assert!(text.contains("Config files: unavailable"), "{text}");
    assert!(
        text.contains("Portfolio metrics: unavailable (the report record was not found)"),
        "{text}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn eleven_concurrent_report_requests_accept_exactly_ten_subjects() {
    let (fixture, mailer) = fixture(true, "user-1", "succeeded", false).await;
    let barrier = Arc::new(tokio::sync::Barrier::new(11));
    let mut tasks = Vec::new();
    for index in 0..11 {
        let state = Arc::clone(&fixture.state);
        let barrier = Arc::clone(&barrier);
        tasks.push(tokio::spawn(async move {
            barrier.wait().await;
            let run_id = valid_run_id(index);
            request(state, Some(TOKEN), "alice", &run_id).await
        }));
    }
    let mut accepted = 0;
    let mut rate_limited = 0;
    for task in tasks {
        let (status, body) = task.await.expect("the request task");
        if status == StatusCode::OK {
            accepted += 1;
            assert_eq!(body["sent"], true, "{body}");
        } else if status == StatusCode::TOO_MANY_REQUESTS {
            rate_limited += 1;
            assert_eq!(body["error"]["code"], "report.rate_limited", "{body}");
        } else {
            panic!("unexpected status {status}: {body}");
        }
    }
    assert_eq!(accepted, 10, "the hourly cap did not admit ten subjects");
    assert_eq!(rate_limited, 1, "the eleventh subject was not rate limited");
    assert_eq!(mailer.messages().len(), 10);
    let since = shifted(now_seconds().expect("the clock"), -3_600);
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", &since, None)
            .await
            .expect("the count"),
        10
    );
}
