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
use quantrule_runtime::client::Service;
use quantrule_runtime::metrics::Metrics;
use serde::Deserialize;

use crate::auth::mailer::{research_message, run_result_message};
use crate::auth::{now_seconds, shifted};
use crate::server::AppState;

/// One terminal event.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NotifyEvent {
    #[serde(default)]
    run_id: Option<String>,
    #[serde(default)]
    improvement_id: Option<String>,
    profile_id: String,
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    decision: Option<String>,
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
    let profile_id =
        ProfileId::parse(&event.profile_id).map_err(|error| format!("bad profile id: {error}"))?;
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
        let status = event.status.as_deref().unwrap_or("unknown");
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
    let email_id = auth.tokens.id();
    let claimed = auth
        .store
        .claim_email(&email_id, &user.user_id, kind, &subject_id, &now_text)
        .await
        .map_err(|error| error.to_string())?;
    if !claimed {
        return Ok(());
    }
    let Some(mailer) = auth.mailer.as_ref() else {
        return Ok(());
    };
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
            tracing::warn!(error = %error, "the result email was not sent");
            Ok(())
        }
    }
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
