//! Result-email delivery.
//!
//! The evidence service publishes terminal events that carry only ids. This
//! module resolves the profile owner, checks the user's opt-in, fetches the
//! published run content through the existing evidence client, and sends one
//! email. The event never carries a reading, a candle, a digest, or an artifact.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Method, Request};
use quantrule_api::{ArtifactRef, PROFILE_HEADER, ProfileId, RunDetailView, RunReport};
use quantrule_runtime::Shutdown;
use quantrule_runtime::adapters::{Message, MessageHandler, QueueConsumer, QueueError};
use quantrule_runtime::client::Service;
use quantrule_runtime::metrics::Metrics;
use serde::Deserialize;

use crate::auth::mailer::{MailAttachment, research_message, run_result_message};
use crate::auth::{now_seconds, shifted};
use crate::server::AppState;

/// The mailbox copy never exceeds this many attachment bytes.
const ATTACHMENT_CAP: usize = 10 * 1024 * 1024;

#[derive(Debug, Deserialize)]
struct ConfigView {
    #[serde(default)]
    files: BTreeMap<String, String>,
}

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
    let event: NotifyEvent =
        serde_json::from_slice(payload).map_err(|error| format!("bad notify event: {error}"))?;
    // A terminal outbox row carries only the run id. A shared run may have
    // several submitting profiles, so fan out to each profile's owner; the
    // email log then dedupes a user who submitted through two profiles.
    if let Some(run_id) = event.run_id.as_deref()
        && event.profile_id.is_none()
    {
        let run: InternalRunView =
            internal_json(state, &format!("/internal/v1/runs/{run_id}")).await?;
        let submitters: InternalSubmitters =
            internal_json(state, &format!("/internal/v1/runs/{run_id}/submitters")).await?;
        let profiles = if submitters.profiles.is_empty() {
            vec![run.owner]
        } else {
            submitters.profiles
        };
        for profile in profiles {
            let payload = serde_json::json!({
                "run_id": run_id,
                "profile_id": profile,
                "status": run.status,
            })
            .to_string();
            Box::pin(handle(state, payload.as_bytes())).await?;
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
            let record: InternalRunView =
                internal_json(state, &format!("/internal/v1/runs/{run_id}")).await?;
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
        let detail: RunDetailView =
            evidence_json(state, &profile_id, &format!("/runs/{run_id}")).await?;
        let report: Option<RunReport> =
            evidence_json(state, &profile_id, &format!("/runs/{run_id}/report"))
                .await
                .ok();
        let public_url = auth.config.public_url.as_deref().unwrap_or_default();
        let config_hash = detail
            .run
            .provenance
            .config_hash
            .as_ref()
            .map(ToString::to_string)
            .unwrap_or_else(|| "unavailable".to_owned());
        let data_version = detail.run.provenance.data_version.to_string();
        let digest = detail.run.digest.as_ref().map(ToString::to_string);
        let config: Option<ConfigView> = if detail.run.config_id.is_empty() {
            None
        } else {
            data_json(
                state,
                &profile_id,
                &format!("/internal/v1/configs/{}", detail.run.config_id),
            )
            .await
            .ok()
        };
        let (attachments, attachment_note) = collect_attachments(
            state,
            &profile_id,
            run_id,
            config.as_ref(),
            &detail.run.artifacts,
        )
        .await;
        let message = run_result_message(&crate::auth::mailer::RunEmail {
            public_url,
            to: &user.email,
            run_id,
            status,
            profile: profile_id.as_str(),
            config_hash: &config_hash,
            data_version: &data_version,
            digest: digest.as_deref(),
            report: report.as_ref(),
            attachments: &attachments,
            attachment_note: attachment_note.as_deref(),
        });
        (
            if status == "failed" {
                "run_failed"
            } else {
                "run_succeeded"
            },
            run_id.to_owned(),
            message,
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
    let Some(mailer) = auth.mailer.as_ref() else {
        return Ok(());
    };
    let email_id = auth.tokens.id();
    let claimed = auth
        .store
        .claim_email(&email_id, &user.user_id, kind, &subject_id, &now_text)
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
            // attempts, so a permanent failure cannot spin forever.
            Err(error.0)
        }
    }
}

/// Build the mailbox copy: the configuration files first, then run artifacts
/// until the cap. When an artifact does not fit, a manifest lists the whole set
/// and the body tells the reader where the canonical copy lives.
async fn collect_attachments(
    state: &AppState,
    profile: &ProfileId,
    run_id: &str,
    config: Option<&ConfigView>,
    artifacts: &[ArtifactRef],
) -> (Vec<MailAttachment>, Option<String>) {
    let mut attachments = Vec::new();
    let mut total = 0usize;
    if let Some(config) = config {
        for (name, body) in &config.files {
            let bytes = body.as_bytes().to_vec();
            if total.saturating_add(bytes.len()) > ATTACHMENT_CAP {
                break;
            }
            total = total.saturating_add(bytes.len());
            attachments.push(MailAttachment {
                name: format!("config/{name}"),
                content_type: content_type(name).to_owned(),
                bytes,
            });
        }
    }
    let mut omitted = 0usize;
    for artifact in artifacts {
        let size = usize::try_from(artifact.bytes).unwrap_or(usize::MAX);
        if total.saturating_add(size) > ATTACHMENT_CAP {
            omitted = omitted.saturating_add(1);
            continue;
        }
        match evidence_bytes(
            state,
            profile,
            &format!("/runs/{run_id}/artifacts/{}", artifact.name),
        )
        .await
        {
            Ok(bytes)
                if bytes.len() == size && total.saturating_add(bytes.len()) <= ATTACHMENT_CAP =>
            {
                total = total.saturating_add(bytes.len());
                attachments.push(MailAttachment {
                    name: artifact.name.clone(),
                    content_type: content_type(&artifact.name).to_owned(),
                    bytes,
                });
            }
            _ => omitted = omitted.saturating_add(1),
        }
    }
    if omitted == 0 {
        return (attachments, None);
    }
    let manifest = manifest_json(artifacts, omitted);
    if total.saturating_add(manifest.len()) <= ATTACHMENT_CAP {
        attachments.push(MailAttachment {
            name: "manifest.json".to_owned(),
            content_type: "application/json".to_owned(),
            bytes: manifest,
        });
    }
    (
        attachments,
        Some(format!(
            "{omitted} artifact(s) did not fit the 10 MiB mailbox cap; manifest.json names every artifact and the run record holds the canonical bytes."
        )),
    )
}

fn manifest_json(artifacts: &[ArtifactRef], omitted: usize) -> Vec<u8> {
    let files: Vec<serde_json::Value> = artifacts
        .iter()
        .map(|artifact| {
            serde_json::json!({
                "name": artifact.name,
                "bytes": artifact.bytes,
                "sha256": artifact.sha256.to_string(),
            })
        })
        .collect();
    serde_json::to_vec_pretty(&serde_json::json!({
        "attachments_omitted": omitted,
        "artifacts": files,
    }))
    .unwrap_or_default()
}

fn content_type(name: &str) -> &'static str {
    match name.rsplit('.').next() {
        Some("json") => "application/json",
        Some("csv") => "text/csv",
        Some("ndjson") => "application/x-ndjson",
        Some("txt" | "log") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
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
        .map_err(|error| error.to_string())?;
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

async fn data_json<T: serde::de::DeserializeOwned>(
    state: &AppState,
    profile: &ProfileId,
    path: &str,
) -> Result<T, String> {
    let upstream = state
        .upstream
        .as_ref()
        .ok_or_else(|| "the data service is not configured".to_owned())?;
    service_json(upstream, Service::Data, profile, path).await
}

async fn evidence_bytes(
    state: &AppState,
    profile: &ProfileId,
    path: &str,
) -> Result<Vec<u8>, String> {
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
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!(
            "the evidence service answered {}",
            response.status()
        ));
    }
    axum::body::to_bytes(response.into_body(), ATTACHMENT_CAP)
        .await
        .map(|bytes| bytes.to_vec())
        .map_err(|error| error.to_string())
}

async fn service_json<T: serde::de::DeserializeOwned>(
    client: &quantrule_runtime::client::HttpServiceClient,
    service: Service,
    profile: &ProfileId,
    path: &str,
) -> Result<T, String> {
    let request = Request::builder()
        .method(Method::GET)
        .uri(path)
        .header(PROFILE_HEADER, profile.as_str())
        .body(Body::empty())
        .map_err(|error| error.to_string())?;
    let response = client
        .forward_with_deadline(service, request, Duration::from_secs(30))
        .await
        .map_err(|error| error.to_string())?;
    if !response.status().is_success() {
        return Err(format!("the service answered {}", response.status()));
    }
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

async fn evidence_json<T: serde::de::DeserializeOwned>(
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
        .map_err(|error| error.to_string())?;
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
