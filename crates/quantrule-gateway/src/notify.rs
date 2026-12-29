//! Result-email delivery.
//!
//! The evidence service publishes terminal events that carry only ids. This
//! module resolves the profile owner, checks the user's opt-in, fetches the
//! published run content through the existing evidence client, and sends one
//! email. The event never carries a reading, a candle, a digest, or an artifact.

use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request};
use quantrule_api::{PROFILE_HEADER, ProfileId, RunDetailView, RunReport};
use quantrule_runtime::Shutdown;
use quantrule_runtime::adapters::{Message, MessageHandler, QueueConsumer, QueueError};
use quantrule_runtime::client::{Service, encode_path_segment};
use quantrule_runtime::metrics::Metrics;
use quantrule_runtime::queue::{self, ROUTING_FINALIZED, ROUTING_RESEARCH_DECIDED};
use serde::Deserialize;

use crate::auth::mailer::{RunEmail, research_message, run_result_message, sender_address};
use crate::auth::{now_seconds, shifted};
use crate::report_attachments::{AttachmentPlan, plan_run_attachments};
use crate::server::AppState;

/// How long a claimed result-email row owns the send before another consumer
/// may treat it as a crashed claim.
const CLAIM_LEASE_SECONDS: i64 = 10 * 60;

/// One terminal event.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NotifyEvent {
    #[serde(default)]
    run_id: Option<String>,
    #[serde(default)]
    improvement_id: Option<String>,
    /// Absent on a `run.finalized` outbox row; the run record resolves it.
    #[serde(default)]
    profile_id: Option<String>,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    decision: Option<String>,
}

#[derive(Debug, Deserialize)]
struct InternalRunView {
    owner: String,
    status: String,
}

#[derive(Debug, Deserialize)]
struct InternalSubmitters {
    profiles: Vec<String>,
}

/// Spawn the notification consumer for one gateway replica.
pub fn spawn(
    state: Arc<AppState>,
    consumer: Arc<dyn QueueConsumer>,
    queue: String,
    shutdown: Shutdown,
    metrics: Option<Metrics>,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let handler: MessageHandler = Arc::new(move |message: Message| {
            let state = Arc::clone(&state);
            Box::pin(async move { handle(&state, &message.payload).await.map_err(QueueError) })
        });
        let shutdown = shutdown;
        loop {
            let mut drain = shutdown.clone();
            let consuming = consumer.consume_until(&queue, handler.clone(), shutdown.clone());
            tokio::select! {
                biased;
                () = drain.wait() => break,
                result = consuming => match result {
                    Ok(()) => break,
                    Err(error) => {
                        tracing::warn!(queue = %queue, error = %error, "the result-email consumer stopped");
                        if consumer.reconnect().await.is_err() {
                            tokio::time::sleep(Duration::from_secs(5)).await;
                        }
                        if let Some(metrics) = metrics.as_ref() {
                            metrics.set_outbox_pending(0);
                        }
                    }
                }
            }
        }
    })
}

async fn handle(state: &AppState, payload: &[u8]) -> Result<(), String> {
    let envelope = match queue::decode(payload) {
        Ok(envelope) => envelope,
        Err(error) => {
            // A malformed event can never become a valid one. Acknowledge it so
            // the notification queue does not spin on a poison message; the
            // warning names the reason and the payload is not echoed.
            tracing::warn!(error = %error, "dropping a malformed notification event");
            return Ok(());
        }
    };
    if !matches!(
        envelope.message_type.as_str(),
        ROUTING_FINALIZED | ROUTING_RESEARCH_DECIDED
    ) {
        tracing::warn!(
            message_type = %envelope.message_type,
            "dropping an unexpected notification message type"
        );
        return Ok(());
    }
    let event: NotifyEvent =
        match serde_json::from_value(serde_json::Value::Object(envelope.fields)) {
            Ok(event) => event,
            Err(error) => {
                tracing::warn!(error = %error, "dropping a malformed notification event");
                return Ok(());
            }
        };
    dispatch(state, event).await
}

async fn dispatch(state: &AppState, event: NotifyEvent) -> Result<(), String> {
    // A terminal outbox row carries only the run id. A shared run may have
    // several submitting profiles, so fan out to each profile's owner; the
    // email log then dedupes a user who submitted through two profiles.
    if let Some(run_id) = event.run_id.as_deref()
        && event.profile_id.is_none()
    {
        let run: InternalRunView = internal_json(
            state,
            &format!("/internal/v1/runs/{}", encode_path_segment(run_id)),
        )
        .await?;
        let submitters: InternalSubmitters = internal_json(
            state,
            &format!(
                "/internal/v1/runs/{}/submitters",
                encode_path_segment(run_id)
            ),
        )
        .await?;
        let profiles = if submitters.profiles.is_empty() {
            vec![run.owner]
        } else {
            submitters.profiles
        };
        for profile in profiles {
            let event = NotifyEvent {
                run_id: Some(run_id.to_owned()),
                improvement_id: None,
                profile_id: Some(profile),
                status: Some(run.status.clone()),
                decision: None,
            };
            Box::pin(dispatch(state, event)).await?;
        }
        return Ok(());
    }
    // A terminal outbox row carries only the run id. The evidence record is
    // authoritative for the owning profile and the terminal state; the gateway
    // resolves them before it touches the user's mailbox.
    let (profile_id, resolved_status) = match (&event.profile_id, &event.run_id) {
        (Some(profile), _) => (
            ProfileId::parse(profile).map_err(|error| format!("bad profile id: {error}"))?,
            event.status.clone(),
        ),
        (None, Some(run_id)) => {
            let record: InternalRunView = internal_json(
                state,
                &format!("/internal/v1/runs/{}", encode_path_segment(run_id)),
            )
            .await?;
            (
                ProfileId::parse(&record.owner)
                    .map_err(|error| format!("bad profile id: {error}"))?,
                Some(record.status),
            )
        }
        (None, None) => return Ok(()),
    };
    let Some(auth) = state.auth.as_ref() else {
        return Ok(());
    };
    let Some(mailer) = auth.mailer.as_ref() else {
        return Ok(());
    };
    let Some(profiles) = state.profiles.as_ref() else {
        return Ok(());
    };
    let profile = profiles
        .get(profile_id.clone())
        .await
        .map_err(|error| error.to_string())?;
    let Some(profile) = profile else {
        return Ok(());
    };
    let Some(owner) = profile.owner_user_id else {
        return Ok(());
    };
    let user = auth
        .store
        .find_user_by_id(&owner)
        .await
        .map_err(|error| error.to_string())?;
    let Some(user) = user.filter(|user| user.is_active()) else {
        return Ok(());
    };
    let preferences = auth
        .store
        .preferences(&user.user_id)
        .await
        .map_err(|error| error.to_string())?;
    let now = now_seconds()?;
    let now_text = shifted(now, 0);
    let stale_before = shifted(now, -CLAIM_LEASE_SECONDS);
    let (kind, subject_id, message) = if let Some(run_id) = event.run_id.as_deref() {
        let status = resolved_status.as_deref().unwrap_or("unknown");
        let enabled = match status {
            "succeeded" => preferences.run_succeeded,
            "failed" => preferences.run_failed,
            _ => false,
        };
        if !enabled {
            return Ok(());
        }
        let detail: RunDetailView = evidence_json(
            state,
            &profile_id,
            &format!("/runs/{}", encode_path_segment(run_id)),
        )
        .await?;
        let plan =
            build_run_message(state, &profile_id, &user.email, run_id, status, &detail).await?;
        (
            if status == "failed" {
                "run_failed"
            } else {
                "run_succeeded"
            },
            run_id.to_owned(),
            plan.message,
        )
    } else if let Some(improvement_id) = event.improvement_id.as_deref() {
        if !preferences.research_decided {
            return Ok(());
        }
        let decision = event.decision.as_deref().unwrap_or("decided");
        let public_url = auth.config.public_url.as_deref().unwrap_or_default();
        (
            "research_decided",
            improvement_id.to_owned(),
            research_message(
                public_url,
                &user.email,
                improvement_id,
                profile_id.as_str(),
                decision,
            ),
        )
    } else {
        return Ok(());
    };
    let email_id = auth.tokens.id();
    let claimed = auth
        .store
        .claim_email(
            &email_id,
            &user.user_id,
            kind,
            &subject_id,
            &now_text,
            &stale_before,
        )
        .await
        .map_err(|error| error.to_string())?;
    if !claimed {
        return Ok(());
    }
    match mailer.send(message).await {
        Ok(()) => {
            auth.store
                .finish_email(&email_id, "sent", None, &now_text)
                .await
                .map_err(|error| error.to_string())?;
            Ok(())
        }
        Err(error) => {
            auth.store
                .finish_email(&email_id, "failed", Some(error.0.as_str()), &now_text)
                .await
                .map_err(|error| error.to_string())?;
            tracing::warn!(error = %error, "the result email will be retried");
            // The queue nacks and redelivers. The email log allows at most five
            // attempts and the notification queue has no dead-letter target;
            // after the fifth failure the next delivery is acknowledged without
            // a sixth send, so a permanent failure cannot spin forever.
            Err(error.0)
        }
    }
}

/// Read one run's detail, distinguishing a missing run from a transport error.
pub(crate) async fn run_detail(
    state: &AppState,
    profile: &ProfileId,
    run_id: &str,
) -> Result<Option<RunDetailView>, String> {
    if quantrule_api::Digest::parse(run_id).is_err() {
        return Ok(None);
    }
    let upstream = state
        .evidence_upstream
        .as_ref()
        .ok_or_else(|| "the evidence service is not configured".to_owned())?;
    let request = Request::builder()
        .method(Method::GET)
        .uri(format!("/runs/{}", encode_path_segment(run_id)))
        .header(PROFILE_HEADER, profile.as_str())
        .body(Body::empty())
        .map_err(|error| error.to_string())?;
    let response = upstream
        .forward_with_deadline(Service::Evidence, request, Duration::from_secs(30))
        .await
        .map_err(|error| error.public_message())?;
    if response.status() == axum::http::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !response.status().is_success() {
        return Err(format!(
            "the evidence service answered {}",
            response.status()
        ));
    }
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .map_err(|error| error.to_string())?;
    let detail = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    Ok(Some(detail))
}

/// Build the mailbox copy for one run.
///
/// The automatic notification path and the on-demand report route share this
/// builder so the message shape, the attachment plan, the MIME cap, and the
/// published values cannot drift. The caller resolves the run and the
/// recipient; this function reads only the recorded run detail, report, config,
/// PDF, and artifacts.
pub(crate) async fn build_run_message(
    state: &AppState,
    profile: &ProfileId,
    to: &str,
    run_id: &str,
    status: &str,
    detail: &RunDetailView,
) -> Result<AttachmentPlan, String> {
    let (report, metrics_note): (Option<RunReport>, Option<&str>) = match evidence_json_optional(
        state,
        profile,
        &format!("/runs/{}/report", encode_path_segment(run_id)),
    )
    .await
    {
        Ok(Some(report)) => (Some(report), None),
        Ok(None) => (None, Some("the report record was not found")),
        Err(error) => return Err(format!("the run report is unavailable: {error}")),
    };
    let public_url = state
        .auth
        .as_ref()
        .and_then(|auth| auth.config.public_url.as_deref())
        .unwrap_or_default();
    let from = state
        .auth
        .as_ref()
        .and_then(|auth| sender_address(&auth.config.mail))
        .ok_or_else(|| "the mail transport is not configured".to_owned())?;
    let config_hash = detail
        .run
        .provenance
        .config_hash
        .as_ref()
        .map(ToString::to_string)
        .unwrap_or_else(|| "unavailable".to_owned());
    let data_version = detail.run.provenance.data_version.to_string();
    let digest = detail.run.digest.as_ref().map(ToString::to_string);
    plan_run_attachments(
        state,
        profile,
        run_id,
        status,
        detail,
        from,
        |attachments, attachment_note| {
            run_result_message(&RunEmail {
                public_url,
                to,
                run_id,
                status,
                profile: profile.as_str(),
                config_hash: &config_hash,
                data_version: &data_version,
                digest: digest.as_deref(),
                report: report.as_ref(),
                metrics_note,
                attachments,
                attachment_note,
            })
        },
    )
    .await
}

/// Read an internal evidence record that is not scoped by a profile. The
/// trusted queue supplies the run id; the record supplies its owner.
async fn internal_json<T: serde::de::DeserializeOwned>(
    state: &AppState,
    path: &str,
) -> Result<T, String> {
    let upstream = state
        .evidence_upstream
        .as_ref()
        .ok_or_else(|| "the evidence service is not configured".to_owned())?;
    let request = Request::builder()
        .method(Method::GET)
        .uri(path)
        .body(Body::empty())
        .map_err(|error| error.to_string())?;
    let response = upstream
        .forward_with_deadline(Service::Evidence, request, Duration::from_secs(30))
        .await
        .map_err(|error| error.public_message())?;
    if !response.status().is_success() {
        return Err(format!(
            "the evidence service answered {}",
            response.status()
        ));
    }
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

pub(crate) async fn evidence_json<T: serde::de::DeserializeOwned>(
    state: &AppState,
    profile: &ProfileId,
    path: &str,
) -> Result<T, String> {
    let upstream = state
        .evidence_upstream
        .as_ref()
        .ok_or_else(|| "the evidence service is not configured".to_owned())?;
    let request = Request::builder()
        .method(Method::GET)
        .uri(path)
        .header(PROFILE_HEADER, profile.as_str())
        .body(Body::empty())
        .map_err(|error| error.to_string())?;
    let response = upstream
        .forward_with_deadline(Service::Evidence, request, Duration::from_secs(30))
        .await
        .map_err(|error| error.public_message())?;
    if !response.status().is_success() {
        return Err(format!(
            "the evidence service answered {}",
            response.status()
        ));
    }
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

pub(crate) async fn evidence_json_optional<T: serde::de::DeserializeOwned>(
    state: &AppState,
    profile: &ProfileId,
    path: &str,
) -> Result<Option<T>, String> {
    let upstream = state
        .evidence_upstream
        .as_ref()
        .ok_or_else(|| "the evidence service is not configured".to_owned())?;
    let request = Request::builder()
        .method(Method::GET)
        .uri(path)
        .header(PROFILE_HEADER, profile.as_str())
        .body(Body::empty())
        .map_err(|error| error.to_string())?;
    let response = upstream
        .forward_with_deadline(Service::Evidence, request, Duration::from_secs(30))
        .await
        .map_err(|error| error.public_message())?;
    if response.status() == axum::http::StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !response.status().is_success() {
        return Err(format!(
            "the evidence service answered {}",
            response.status()
        ));
    }
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes)
        .map(Some)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    use quantrule_api::{AuthMode, NotificationPreferences, ProfileId, Registration};

    use super::*;
    use crate::auth::AuthState;
    use crate::auth::mailer::{MailError, MailMessage, Mailer};
    use crate::auth::model::UserRecord;
    use crate::auth::store::{AuthStore, MemoryAuthStore};
    use crate::auth::token::TokenFactory;
    use crate::config::{AuthConfig, MailConfig};
    use crate::profile::{MemoryProfiles, ProfileRecord, ProfileStore};
    use crate::server::{AppState, Services};
    use quantrule_runtime::Config;
    use quantrule_runtime::adapters::BoxFuture;

    const EVENT: &[u8] = br#"{"v":1,"type":"research.decided","improvement_id":"MODEL-2026-12-05-01","profile_id":"alice","decision":"accepted","payload":{}}"#;

    #[derive(Default)]
    struct FixedIds {
        counter: AtomicU64,
    }

    impl FixedIds {
        fn next(&self) -> u64 {
            self.counter.fetch_add(1, Ordering::SeqCst)
        }
    }

    impl TokenFactory for FixedIds {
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

    struct ScriptedMailer {
        remaining_failures: std::sync::Mutex<usize>,
        sent: std::sync::Mutex<Vec<MailMessage>>,
    }

    impl ScriptedMailer {
        fn new(failures: usize) -> Self {
            Self {
                remaining_failures: std::sync::Mutex::new(failures),
                sent: std::sync::Mutex::new(Vec::new()),
            }
        }

        fn sent(&self) -> usize {
            self.sent.lock().expect("the sent lock").len()
        }

        fn last(&self) -> Option<MailMessage> {
            self.sent.lock().expect("the sent lock").last().cloned()
        }
    }

    impl Mailer for ScriptedMailer {
        fn send(&self, message: MailMessage) -> BoxFuture<Result<(), MailError>> {
            let mut failures = self.remaining_failures.lock().expect("the failure lock");
            if *failures > 0 {
                *failures -= 1;
                return Box::pin(async { Err(MailError("relay down".to_owned())) });
            }
            drop(failures);
            self.sent.lock().expect("the sent lock").push(message);
            Box::pin(async { Ok(()) })
        }
    }

    async fn fixture(failures: usize) -> (Arc<AppState>, Arc<ScriptedMailer>) {
        fixture_with(
            failures,
            NotificationPreferences {
                run_succeeded: true,
                run_failed: true,
                research_decided: true,
            },
            None,
        )
        .await
    }

    async fn fixture_with(
        failures: usize,
        preferences: NotificationPreferences,
        evidence_upstream: Option<Arc<quantrule_runtime::client::HttpServiceClient>>,
    ) -> (Arc<AppState>, Arc<ScriptedMailer>) {
        let store = Arc::new(MemoryAuthStore::default());
        store
            .create_user(UserRecord {
                user_id: "user-1".to_owned(),
                email: "alice@quantrule.test".to_owned(),
                status: "active".to_owned(),
                created_at: "2026-12-05T00:00:00Z".to_owned(),
                email_verified_at: Some("2026-12-05T00:00:00Z".to_owned()),
            })
            .await
            .expect("the user");
        store
            .set_preferences("user-1", preferences, "2026-12-05T00:00:00Z")
            .await
            .expect("the preferences");
        let profiles = Arc::new(MemoryProfiles::default());
        profiles
            .create(ProfileRecord {
                profile_id: ProfileId::parse("alice").expect("the profile id"),
                name: "Alice research".to_owned(),
                created_at: "2026-12-05T00:00:00Z".to_owned(),
                owner_user_id: Some("user-1".to_owned()),
            })
            .await
            .expect("the profile");
        let mailer = Arc::new(ScriptedMailer::new(failures));
        let auth = AuthState {
            store: store.clone(),
            mailer: Some(mailer.clone()),
            config: AuthConfig {
                mode: AuthMode::Accounts,
                registration: Registration::Open,
                public_url: Some("http://localhost:8081".to_owned()),
                mail: MailConfig::File {
                    directory: std::env::temp_dir().join("quantrule-notify-test-mail"),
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
            tokens: Arc::new(FixedIds::default()),
            verify_limiter: Arc::new(crate::auth::limiter::AttemptLimiter::default()),
        };
        let state = Arc::new(AppState::with_services(
            &Config::default(),
            quantrule_runtime::HealthRegistry::new(),
            Services {
                profiles: Some(profiles),
                evidence_upstream,
                auth_mode: AuthMode::Accounts,
                auth: Some(Arc::new(auth)),
                ..Services::default()
            },
        ));
        (state, mailer)
    }

    #[tokio::test]
    async fn a_transient_relay_failure_delivers_on_the_fourth_attempt() {
        let (state, mailer) = fixture(3).await;
        for _ in 0..3 {
            let error = handle(&state, EVENT).await.expect_err("the relay is down");
            assert!(error.contains("relay down"), "{error}");
        }
        handle(&state, EVENT).await.expect("the fourth attempt");
        assert_eq!(mailer.sent(), 1);
        assert!(
            mailer
                .last()
                .expect("the research message")
                .attachments
                .is_empty(),
            "research decision emails remain text-only"
        );
        handle(&state, EVENT).await.expect("a duplicate is a no-op");
        assert_eq!(mailer.sent(), 1);
    }

    #[tokio::test]
    async fn a_permanent_relay_failure_stops_at_five_attempts() {
        let (state, mailer) = fixture(usize::MAX).await;
        for _ in 0..5 {
            handle(&state, EVENT).await.expect_err("the relay is down");
        }
        handle(&state, EVENT)
            .await
            .expect("the exhausted claim is acknowledged");
        assert_eq!(mailer.sent(), 0);
    }

    #[tokio::test]
    async fn a_malformed_event_is_acknowledged_and_not_retried() {
        let (state, mailer) = fixture(0).await;
        handle(&state, b"{")
            .await
            .expect("a malformed event is dropped");
        handle(&state, br#"{"run_id":"run-1"}"#)
            .await
            .expect("a flat event is not the documented envelope");
        assert_eq!(mailer.sent(), 0);
    }
    async fn start_auto_evidence(status: &'static str, pdf: Vec<u8>, allow_pdf: bool) -> String {
        use axum::extract::State;
        use axum::response::{IntoResponse, Response};
        use axum::routing::get;
        use axum::{Json, Router};
        let app = Router::new()
            .route(
                "/runs/run-1",
                get(move |State(_pdf): State<Vec<u8>>| async move {
                    Json(serde_json::json!({
                        "run_id": format!("sha256:{}", "b".repeat(64)),
                        "status": status,
                        "owner": "alice",
                        "config_id": "",
                        "stages": [],
                        "provenance": {
                            "data_version": format!("sha256:{}", "c".repeat(64)),
                            "config_hash": format!("sha256:{}", "d".repeat(64)),
                            "model_version": "model:price-core@2026-12-12",
                            "image_digest": format!("sha256:{}", "e".repeat(64))
                        },
                        "artifacts": [],
                        "digest": format!("sha256:{}", "a".repeat(64)),
                        "error": null,
                        "allowed_actions": []
                    }))
                }),
            )
            .route(
                "/runs/run-1/report",
                get(|| async { axum::http::StatusCode::NOT_FOUND.into_response() }),
            )
            .route(
                "/runs/run-1/report.pdf",
                get(move |State(pdf): State<Vec<u8>>| async move {
                    if allow_pdf {
                        Response::builder()
                            .header("content-type", "application/pdf")
                            .body(axum::body::Body::from(pdf))
                            .expect("response")
                    } else {
                        axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
                    }
                }),
            )
            .with_state(pdf);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        tokio::spawn(async move {
            axum::serve(listener, app).await.expect("upstream");
        });
        format!("http://{address}")
    }

    #[tokio::test]
    async fn a_succeeded_auto_notification_attaches_the_shared_pdf_bytes() {
        let pdf = b"%PDF-1.7\nautomatic report\n".to_vec();
        let base = start_auto_evidence("succeeded", pdf.clone(), true).await;
        let upstream = Arc::new(
            quantrule_runtime::client::HttpServiceClient::new(
                quantrule_runtime::client::Service::Evidence,
                &base,
            )
            .expect("evidence client"),
        );
        let (state, mailer) = fixture_with(
            0,
            NotificationPreferences {
                run_succeeded: true,
                run_failed: false,
                research_decided: false,
            },
            Some(upstream),
        )
        .await;
        let event = br#"{"v":1,"type":"run.finalized","run_id":"run-1","profile_id":"alice","status":"succeeded","payload":{}}"#;
        handle(&state, event).await.expect("the notification");
        assert_eq!(mailer.sent(), 1);
        let message = mailer.last().expect("the sent message");
        assert_eq!(message.attachments.len(), 1);
        assert_eq!(message.attachments[0].name, "run-report.pdf");
        assert_eq!(message.attachments[0].content_type, "application/pdf");
        assert_eq!(message.attachments[0].bytes, pdf);
    }

    #[tokio::test]
    async fn a_failed_auto_notification_omits_the_pdf_and_says_why() {
        let base = start_auto_evidence("failed", Vec::new(), false).await;
        let upstream = Arc::new(
            quantrule_runtime::client::HttpServiceClient::new(
                quantrule_runtime::client::Service::Evidence,
                &base,
            )
            .expect("evidence client"),
        );
        let (state, mailer) = fixture_with(
            0,
            NotificationPreferences {
                run_succeeded: false,
                run_failed: true,
                research_decided: false,
            },
            Some(upstream),
        )
        .await;
        let event = br#"{"v":1,"type":"run.finalized","run_id":"run-1","profile_id":"alice","status":"failed","payload":{}}"#;
        handle(&state, event).await.expect("the notification");
        assert_eq!(mailer.sent(), 1);
        let message = mailer.last().expect("the sent message");
        assert!(message.attachments.is_empty());
        assert!(
            message
                .text
                .contains("report PDF is attached only when the run succeeds"),
            "{}",
            message.text
        );
    }
}
