//! Research-comparison and simulation-review document email previews and sends.
//!
//! The tests bind a real gateway router to fake evidence and simulation
//! upstreams and an in-memory account store. No socket to a real service and no
//! live mailbox is needed beyond loopback listeners.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use axum::body::Body;
use axum::extract::State;
use axum::http::{Request, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use common::router;
use quantrule_api::{
    AuthMode, NotificationPreferences, PROFILE_HEADER, ProfileId, Registration, SessionKind,
};
use quantrule_gateway::auth::mailer::MemoryMailer;
use quantrule_gateway::auth::model::{SessionRecord, UserRecord};
use quantrule_gateway::auth::store::{AuthStore, MemoryAuthStore};
use quantrule_gateway::auth::token::{TokenFactory, hash_secret};
use quantrule_gateway::auth::{AuthState, now_seconds, shifted};
use quantrule_gateway::config::{AuthConfig, MailConfig};
use quantrule_gateway::profile::{MemoryProfiles, ProfileRecord, ProfileStore};
use quantrule_gateway::server::{AppState, Services};
use quantrule_runtime::client::{HttpServiceClient, Service};
use quantrule_runtime::{Config, HealthRegistry};
use serde_json::{Value, json};
use tower::ServiceExt;

const TOKEN: &str = "qrs_document_email_test";
const PDF_BYTES: &[u8] = b"%PDF-1.7\nserver document bytes\n";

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

#[derive(Clone, Default)]
struct FakeUpstream {
    comparison_missing: bool,
    simulation_missing: bool,
    non_pdf: bool,
    non_pdf_once: Option<Arc<AtomicBool>>,
    compare_barrier: Option<Arc<tokio::sync::Barrier>>,
    hits: Arc<AtomicUsize>,
    pdf_hits: Arc<AtomicUsize>,
}

async fn evidence(State(fake): State<FakeUpstream>, uri: Uri) -> Response {
    fake.hits.fetch_add(1, Ordering::SeqCst);
    let path = uri.path();
    if path.ends_with("/comparison.pdf") {
        fake.pdf_hits.fetch_add(1, Ordering::SeqCst);
        if fake.comparison_missing {
            return StatusCode::NOT_FOUND.into_response();
        }
        let once_bad = fake
            .non_pdf_once
            .as_ref()
            .is_some_and(|flag| flag.swap(false, Ordering::SeqCst));
        let bytes: &[u8] = if fake.non_pdf || once_bad {
            b"not a pdf"
        } else {
            PDF_BYTES
        };
        return (
            [(axum::http::header::CONTENT_TYPE, "application/pdf")],
            bytes.to_vec(),
        )
            .into_response();
    }
    if path.ends_with("/compare") {
        if let Some(barrier) = &fake.compare_barrier {
            barrier.wait().await;
        }
        if fake.comparison_missing {
            return StatusCode::NOT_FOUND.into_response();
        }
        let baseline = uri.query().and_then(|query| {
            query
                .split('&')
                .find_map(|pair| pair.strip_prefix("baseline="))
                .map(str::to_owned)
        });
        let id = path
            .trim_start_matches("/research/runs/")
            .trim_end_matches("/compare")
            .to_owned();
        return Json(json!({
            "improvement_id": id,
            "tier": "model",
            "candidate_run_id": format!("sha256:{}", "a".repeat(64)),
            "baseline_id": baseline,
            "candidate_digest": format!("sha256:{}", "b".repeat(64)),
            "baseline_digest": baseline.as_ref().map(|_| format!("sha256:{}", "c".repeat(64))),
            "rows": [],
            "criteria_note": null,
            "criteria": [],
            "note": null,
        }))
        .into_response();
    }
    StatusCode::NOT_FOUND.into_response()
}

async fn simulation(State(fake): State<FakeUpstream>, uri: Uri) -> Response {
    fake.hits.fetch_add(1, Ordering::SeqCst);
    let path = uri.path();
    if path.ends_with("/review.pdf") {
        fake.pdf_hits.fetch_add(1, Ordering::SeqCst);
        if fake.simulation_missing {
            return StatusCode::NOT_FOUND.into_response();
        }
        let once_bad = fake
            .non_pdf_once
            .as_ref()
            .is_some_and(|flag| flag.swap(false, Ordering::SeqCst));
        let bytes: &[u8] = if fake.non_pdf || once_bad {
            b"not a pdf"
        } else {
            PDF_BYTES
        };
        return (
            [(axum::http::header::CONTENT_TYPE, "application/pdf")],
            bytes.to_vec(),
        )
            .into_response();
    }
    if path.ends_with("/review") {
        if fake.simulation_missing {
            return StatusCode::NOT_FOUND.into_response();
        }
        let id = path
            .trim_start_matches("/simulation/runs/")
            .trim_end_matches("/review")
            .to_owned();
        return Json(json!({
            "sim_id": id,
            "cells": [],
            "matched": [],
            "agreed": [],
            "disagreed": [],
            "human_only": [],
            "oracle_only": [],
            "windows": [],
        }))
        .into_response();
    }
    StatusCode::NOT_FOUND.into_response()
}

struct Fixture {
    state: Arc<AppState>,
    store: Arc<MemoryAuthStore>,
    profiles: Arc<MemoryProfiles>,
}

async fn start(fake: FakeUpstream) -> SocketAddr {
    let evidence_app = Router::new().fallback(evidence).with_state(fake.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, evidence_app).await.expect("upstream");
    });
    address
}

async fn start_simulation(fake: FakeUpstream) -> SocketAddr {
    let app = Router::new().fallback(simulation).with_state(fake);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener");
    let address = listener.local_addr().expect("address");
    tokio::spawn(async move {
        axum::serve(listener, app)
            .await
            .expect("simulation upstream");
    });
    address
}

async fn build(
    verified: bool,
    owner: &str,
    mailer: Option<Arc<MemoryMailer>>,
    fake: FakeUpstream,
) -> Fixture {
    let address = start(fake.clone()).await;
    let simulation_address = start_simulation(fake).await;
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
        mailer: mailer.map(|mailer| mailer as Arc<dyn quantrule_gateway::auth::mailer::Mailer>),
        config: AuthConfig {
            mode: AuthMode::Accounts,
            registration: Registration::Open,
            public_url: Some("http://localhost:8081".to_owned()),
            mail: MailConfig::File {
                directory: std::env::temp_dir().join("quantrule-document-email-test"),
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
    let evidence_upstream = HttpServiceClient::new(Service::Evidence, &format!("http://{address}"))
        .expect("the evidence client");
    let simulation_upstream =
        HttpServiceClient::new(Service::Simulation, &format!("http://{simulation_address}"))
            .expect("the simulation client");
    let state = Arc::new(AppState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        Services {
            profiles: Some(Arc::clone(&profiles) as Arc<dyn ProfileStore>),
            evidence_upstream: Some(Arc::new(evidence_upstream)),
            simulation_upstream: Some(Arc::new(simulation_upstream)),
            auth_mode: AuthMode::Accounts,
            auth: Some(Arc::new(auth)),
            ..Services::default()
        },
    ));
    Fixture {
        state,
        store,
        profiles,
    }
}

async fn fixture(verified: bool, owner: &str) -> (Fixture, Arc<MemoryMailer>) {
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build(
        verified,
        owner,
        Some(mailer.clone()),
        FakeUpstream::default(),
    )
    .await;
    (fixture, mailer)
}

async fn send_request(
    state: Arc<AppState>,
    token: Option<&str>,
    profile: &str,
    path: &str,
) -> (StatusCode, Value) {
    let mut builder = Request::post(path);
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

async fn get_request(
    state: Arc<AppState>,
    token: Option<&str>,
    profile: &str,
    path: &str,
) -> (StatusCode, Value) {
    let mut builder = Request::get(path);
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

#[tokio::test]
async fn research_comparison_preview_is_read_only_and_send_is_idempotent_per_baseline() {
    let (fixture, mailer) = fixture(true, "user-1").await;
    let (status, preview) = get_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email/preview?baseline=BASE-A",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["document_kind"], "research_comparison");
    assert_eq!(preview["source_id"], "MODEL-1");
    assert_eq!(preview["baseline_id"], "BASE-A");
    assert_eq!(preview["recipient"], "alice@quantrule.test");
    assert_eq!(preview["already_sent"], false);
    assert!(
        preview["subject"]
            .as_str()
            .expect("subject")
            .contains("MODEL-1")
    );
    let body_text = preview["body_text"].as_str().expect("body");
    assert!(body_text.contains("Tier: model"), "{body_text}");
    assert!(body_text.contains("Baseline: BASE-A"), "{body_text}");
    assert!(preview["message_bytes"].as_u64().expect("bytes") > 0);
    let attachments = preview["attachments"].as_array().expect("attachments");
    assert_eq!(attachments.len(), 1, "{preview}");
    assert_eq!(attachments[0]["name"], "research-comparison.pdf");
    assert_eq!(attachments[0]["kind"], "research_comparison_pdf");
    assert_eq!(attachments[0]["content_type"], "application/pdf");
    assert_eq!(attachments[0]["included"], true);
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

    let (status, sent) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email?baseline=BASE-A",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(sent["sent"], true);
    assert_eq!(sent["recipient"], "alice@quantrule.test");
    let attachments = sent["attachments"].as_array().expect("attachments");
    assert_eq!(attachments.len(), 1, "{sent}");
    assert_eq!(attachments[0]["kind"], "research_comparison_pdf");
    assert_eq!(mailer.messages().len(), 1);
    let message = &mailer.messages()[0];
    assert_eq!(message.to, "alice@quantrule.test");
    assert!(message.subject.contains("MODEL-1"));
    assert_eq!(message.attachments.len(), 1, "comparison email is PDF-only");
    assert_eq!(message.attachments[0].name, "research-comparison.pdf");
    assert_eq!(message.attachments[0].bytes, PDF_BYTES);
    assert!(message.text.contains("presentation copy"));

    let (status, repeat) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email?baseline=BASE-A",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{repeat}");
    assert_eq!(repeat["sent"], false);
    assert_eq!(repeat["reason"], "already_sent");
    assert_eq!(repeat["message_bytes"], Value::Null);
    assert_eq!(repeat["attachments"], json!([]));
    assert_eq!(mailer.messages().len(), 1, "a repeat sends once");

    let (status, preview) = get_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email/preview?baseline=BASE-A",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["already_sent"], true);
    assert_eq!(mailer.messages().len(), 1);

    let (status, preview_b) = get_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email/preview?baseline=BASE-B",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview_b}");
    assert_eq!(preview_b["baseline_id"], "BASE-B");
    assert_eq!(preview_b["already_sent"], false);
    assert_eq!(preview_b["attachments"].as_array().map(Vec::len), Some(1));

    let (status, sent_b) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email?baseline=BASE-B",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sent_b}");
    assert_eq!(sent_b["sent"], true);
    assert_eq!(
        mailer.messages().len(),
        2,
        "a new baseline is a new identity"
    );
    assert!(mailer.messages()[1].text.contains("Baseline: BASE-B"));
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", "1970-01-01T00:00:00Z", None)
            .await
            .expect("count"),
        2
    );
}

#[tokio::test]
async fn simulation_review_preview_and_send_attach_only_the_review_pdf() {
    let (fixture, mailer) = fixture(true, "user-1").await;
    let (status, preview) = get_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/simulation/runs/sim-1/email/preview",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["document_kind"], "simulation_review");
    assert_eq!(preview["source_id"], "sim-1");
    assert_eq!(preview["baseline_id"], Value::Null);
    assert_eq!(preview["recipient"], "alice@quantrule.test");
    assert_eq!(preview["already_sent"], false);
    let body_text = preview["body_text"].as_str().expect("body");
    assert!(body_text.contains("never evidence"), "{body_text}");
    assert!(body_text.contains("no canonical digest"), "{body_text}");
    let attachments = preview["attachments"].as_array().expect("attachments");
    assert_eq!(attachments.len(), 1, "{preview}");
    assert_eq!(attachments[0]["name"], "simulation-review.pdf");
    assert_eq!(attachments[0]["kind"], "simulation_review_pdf");
    assert_eq!(attachments[0]["included"], true);
    assert_eq!(mailer.messages().len(), 0);
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", "1970-01-01T00:00:00Z", None)
            .await
            .expect("count"),
        0
    );

    let (status, sent) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/simulation/runs/sim-1/email",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(sent["sent"], true);
    assert_eq!(sent["attachments"].as_array().map(Vec::len), Some(1));
    assert_eq!(sent["attachments"][0]["kind"], "simulation_review_pdf");
    assert_eq!(mailer.messages().len(), 1);
    let message = &mailer.messages()[0];
    assert_eq!(message.to, "alice@quantrule.test");
    assert!(message.subject.contains("sim-1"));
    assert_eq!(message.attachments.len(), 1);
    assert_eq!(message.attachments[0].name, "simulation-review.pdf");
    assert_eq!(message.attachments[0].bytes, PDF_BYTES);

    let (status, repeat) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/simulation/runs/sim-1/email",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{repeat}");
    assert_eq!(repeat["sent"], false);
    assert_eq!(repeat["reason"], "already_sent");
    assert_eq!(repeat["attachments"], json!([]));
    assert_eq!(mailer.messages().len(), 1);

    let (status, preview) = get_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/simulation/runs/sim-1/email/preview",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["already_sent"], true);
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", "1970-01-01T00:00:00Z", None)
            .await
            .expect("count"),
        1
    );
}

#[tokio::test]
async fn document_types_with_the_same_source_id_have_distinct_idempotency() {
    let (fixture, mailer) = fixture(true, "user-1").await;
    let (status, research) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/shared-id/email",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{research}");
    assert_eq!(research["sent"], true);
    let (status, simulation) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/simulation/runs/shared-id/email",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{simulation}");
    assert_eq!(simulation["sent"], true);
    assert_eq!(mailer.messages().len(), 2);
}

#[tokio::test]
async fn profiles_scope_research_email_idempotency_for_colliding_ids() {
    let (fixture, mailer) = fixture(true, "user-1").await;
    fixture
        .profiles
        .create(ProfileRecord {
            profile_id: ProfileId::parse("beta").expect("the profile id"),
            name: "Beta research".to_owned(),
            created_at: "2026-12-06T00:00:00Z".to_owned(),
            owner_user_id: Some("user-1".to_owned()),
        })
        .await
        .expect("the second owned profile");

    for profile in ["alice", "beta"] {
        let (status, sent) = send_request(
            fixture.state.clone(),
            Some(TOKEN),
            profile,
            "/api/v1/research/runs/MODEL-1/email",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{profile}: {sent}");
        assert_eq!(sent["sent"], true, "{profile}: {sent}");
    }
    assert_eq!(
        mailer.messages().len(),
        2,
        "the same user's two profiles each send once for a colliding id"
    );

    for profile in ["alice", "beta"] {
        let (status, repeat) = send_request(
            fixture.state.clone(),
            Some(TOKEN),
            profile,
            "/api/v1/research/runs/MODEL-1/email",
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{profile}: {repeat}");
        assert_eq!(repeat["sent"], false, "{profile}: {repeat}");
        assert_eq!(repeat["reason"], "already_sent", "{profile}: {repeat}");
    }
    assert_eq!(mailer.messages().len(), 2, "each profile stays idempotent");
}

#[tokio::test]
async fn preview_and_send_share_mail_ownership_and_planner_checks() {
    let mailer = Arc::new(MemoryMailer::default());
    let unverified = build(
        false,
        "user-1",
        Some(mailer.clone()),
        FakeUpstream::default(),
    )
    .await;
    for (method, path) in [
        ("GET", "/api/v1/research/runs/MODEL-1/email/preview"),
        ("POST", "/api/v1/research/runs/MODEL-1/email"),
        ("GET", "/api/v1/simulation/runs/sim-1/email/preview"),
        ("POST", "/api/v1/simulation/runs/sim-1/email"),
    ] {
        let (status, body) = if method == "GET" {
            get_request(unverified.state.clone(), Some(TOKEN), "alice", path).await
        } else {
            send_request(unverified.state.clone(), Some(TOKEN), "alice", path).await
        };
        assert_eq!(
            status,
            StatusCode::SERVICE_UNAVAILABLE,
            "{method} {path}: {body}"
        );
        assert_eq!(body["error"]["code"], "mail.unavailable");
    }
    assert_eq!(mailer.messages().len(), 0);

    let no_mailer = build(true, "user-1", None, FakeUpstream::default()).await;
    let (status, body) = get_request(
        no_mailer.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email/preview",
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["error"]["code"], "mail.unavailable");

    let other_owner = build(
        true,
        "user-2",
        Some(mailer.clone()),
        FakeUpstream::default(),
    )
    .await;
    let (status, body) = get_request(
        other_owner.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email/preview",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"]["code"], "profile.not_found");

    let (fixture, _) = fixture(true, "user-1").await;
    let (status, body) = send_request(
        fixture.state.clone(),
        None,
        "alice",
        "/api/v1/simulation/runs/sim-1/email",
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{body}");
    assert_eq!(body["error"]["code"], "auth.required");

    let missing = FakeUpstream {
        comparison_missing: true,
        simulation_missing: true,
        ..FakeUpstream::default()
    };
    let (fixture, mailer) = {
        let mailer = Arc::new(MemoryMailer::default());
        let fixture = build(true, "user-1", Some(mailer.clone()), missing).await;
        (fixture, mailer)
    };
    let (status, body) = get_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email/preview",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"]["code"], "research.not_found");
    let (status, body) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/simulation/runs/sim-1/email",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"]["code"], "simulation.not_found");
    assert_eq!(mailer.messages().len(), 0);

    let wrong_bytes = FakeUpstream {
        non_pdf: true,
        ..FakeUpstream::default()
    };
    let (fixture, mailer) = {
        let mailer = Arc::new(MemoryMailer::default());
        let fixture = build(true, "user-1", Some(mailer.clone()), wrong_bytes).await;
        (fixture, mailer)
    };
    let (status, body) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email",
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["error"]["code"], "service.unavailable");
    assert_eq!(mailer.messages().len(), 0);
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", "1970-01-01T00:00:00Z", None)
            .await
            .expect("count"),
        1,
        "a failed plan records a failed claim"
    );
    assert!(
        !fixture
            .store
            .email_accepted("user-1", "report", "research_comparison:alice:MODEL-1:-")
            .await
            .expect("accepted"),
        "a failed claim is not accepted"
    );
}

#[tokio::test]
async fn a_failed_document_build_records_failure_and_retries_once() {
    let fake = FakeUpstream {
        non_pdf_once: Some(Arc::new(AtomicBool::new(true))),
        ..FakeUpstream::default()
    };
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build(true, "user-1", Some(mailer.clone()), fake).await;
    let path = "/api/v1/research/runs/MODEL-1/email";
    let (status, body) = send_request(fixture.state.clone(), Some(TOKEN), "alice", path).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["error"]["code"], "service.unavailable");
    assert_eq!(mailer.messages().len(), 0);
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", "1970-01-01T00:00:00Z", None)
            .await
            .expect("count"),
        1
    );
    let (status, sent) = send_request(fixture.state.clone(), Some(TOKEN), "alice", path).await;
    assert_eq!(status, StatusCode::OK, "{sent}");
    assert_eq!(sent["sent"], true);
    assert_eq!(mailer.messages().len(), 1);
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", "1970-01-01T00:00:00Z", None)
            .await
            .expect("count"),
        1,
        "a retry reclaims the failed claim"
    );
}

#[tokio::test]
async fn concurrent_document_sends_build_the_pdf_once() {
    let barrier = Arc::new(tokio::sync::Barrier::new(2));
    let fake = FakeUpstream {
        compare_barrier: Some(Arc::clone(&barrier)),
        ..FakeUpstream::default()
    };
    let pdf_hits = Arc::clone(&fake.pdf_hits);
    let mailer = Arc::new(MemoryMailer::default());
    let fixture = build(true, "user-1", Some(mailer.clone()), fake).await;
    let path = "/api/v1/research/runs/MODEL-1/email";
    let first_state = fixture.state.clone();
    let second_state = fixture.state.clone();
    let (first, second) = tokio::join!(
        send_request(first_state, Some(TOKEN), "alice", path),
        send_request(second_state, Some(TOKEN), "alice", path)
    );
    assert_eq!(first.0, StatusCode::OK, "{}", first.1);
    assert_eq!(second.0, StatusCode::OK, "{}", second.1);
    let sent = [first.1["sent"].as_bool(), second.1["sent"].as_bool()];
    assert_eq!(
        sent.iter().filter(|value| **value == Some(true)).count(),
        1,
        "{sent:?}"
    );
    assert_eq!(
        sent.iter().filter(|value| **value == Some(false)).count(),
        1,
        "{sent:?}"
    );
    assert_eq!(mailer.messages().len(), 1);
    assert_eq!(
        pdf_hits.load(Ordering::SeqCst),
        1,
        "a concurrent duplicate must not build the PDF twice"
    );
}

#[tokio::test]
async fn the_hourly_cap_covers_all_document_emails_and_preview_never_writes() {
    let (fixture, mailer) = fixture(true, "user-1").await;
    let now = shifted(now_seconds().expect("the clock"), 0);
    for index in 0..10 {
        let claimed = fixture
            .store
            .claim_email(
                &format!("email-{index}"),
                "user-1",
                "report",
                &format!("run-{index}"),
                &now,
                &now,
            )
            .await
            .expect("the claim");
        assert!(claimed);
    }
    let (status, preview) = get_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email/preview",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{preview}");
    assert_eq!(preview["attachments"].as_array().map(Vec::len), Some(1));
    assert_eq!(
        fixture
            .store
            .count_recent_emails("user-1", "report", "1970-01-01T00:00:00Z", None)
            .await
            .expect("count"),
        10,
        "preview never adds a claim"
    );
    let (status, body) = send_request(
        fixture.state.clone(),
        Some(TOKEN),
        "alice",
        "/api/v1/research/runs/MODEL-1/email",
    )
    .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "report.rate_limited");
    assert_eq!(mailer.messages().len(), 0);
}
