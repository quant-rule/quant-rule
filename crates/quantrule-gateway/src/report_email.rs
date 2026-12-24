//! The on-demand report-email route.
//!
//! The recipient is the signed-in account's verified email; the request has no
//! recipient field. The send is idempotent per `(user, run)` through
//! `gateway.email_log` and capped per user per hour. The gateway resolves the run
//! and its attachments through the evidence client; it never accepts a client
//! path or a client-set address.

use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use quantrule_api::{ErrorCode, ReportEmailPreview, ReportEmailReceipt, RunState};

use crate::auth::CurrentUser;
use crate::auth::routes::require_user;
use crate::auth::store::EmailClaimOutcome;
use crate::auth::{now_seconds, shifted};
use crate::notify::{build_run_message, run_detail};
use crate::server::{ApiFailure, AppState, failure, request_profile};

/// The per-user cap on on-demand report emails in one hour.
const REPORT_EMAILS_PER_HOUR: u64 = 10;
/// The rate-limit window, in seconds.
const REPORT_RATE_WINDOW_SECONDS: i64 = 3_600;
/// How long a pending report-email claim owns the send before another request
/// may treat it as a crashed claim.
const REPORT_CLAIM_LEASE_SECONDS: i64 = 10 * 60;

/// Preview the published report email without claiming, logging, or sending.
pub(crate) async fn preview_report_email(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(run_id): Path<String>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<ReportEmailPreview>, ApiFailure> {
    let current = require_user(&state, user)?;
    let profile = request_profile(&state, &headers, Some(&current)).await?;
    let auth = state.auth.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::AuthModeDisabled,
            "accounts are disabled; there is no report-email recipient",
        )
    })?;
    if current.user.email_verified_at.is_none() {
        return Err(failure(
            ErrorCode::MailUnavailable,
            "verify the account email before previewing a report email",
        ));
    }
    if auth.mailer.is_none() {
        return Err(failure(
            ErrorCode::MailUnavailable,
            "the mail transport is not configured",
        ));
    }
    let detail = run_detail(&state, &profile, &run_id)
        .await
        .map_err(|error| failure(ErrorCode::ServiceUnavailable, error))?
        .ok_or_else(|| failure(ErrorCode::RunNotFound, format!("run {run_id} is unknown")))?;
    if detail.run.status != RunState::Succeeded {
        return Err(failure(
            ErrorCode::RunInvalid,
            "the run has no published report to preview",
        ));
    }
    let plan = build_run_message(
        &state,
        &profile,
        &current.user.email,
        &run_id,
        detail.run.status.as_str(),
        &detail,
    )
    .await
    .map_err(|error| failure(ErrorCode::ServiceUnavailable, error))?;
    let already_sent = auth
        .store
        .email_accepted(&current.user.user_id, "report", &run_id)
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?;
    Ok(Json(ReportEmailPreview {
        document_kind: "run_report".to_owned(),
        source_id: run_id,
        baseline_id: None,
        recipient: current.user.email.clone(),
        subject: plan.message.subject.clone(),
        body_text: plan.message.text.clone(),
        message_bytes: plan.message_bytes,
        attachments: plan.audit,
        already_sent,
    }))
}

/// Send the published report and its attachments to the signed-in account.
pub(crate) async fn send_report_email(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(run_id): Path<String>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<ReportEmailReceipt>, ApiFailure> {
    let current = require_user(&state, user)?;
    let profile = request_profile(&state, &headers, Some(&current)).await?;
    let auth = state.auth.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::AuthModeDisabled,
            "accounts are disabled; there is no report-email recipient",
        )
    })?;
    if current.user.email_verified_at.is_none() {
        return Err(failure(
            ErrorCode::MailUnavailable,
            "verify the account email before sending a report",
        ));
    }
    let mailer = auth.mailer.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::MailUnavailable,
            "the mail transport is not configured",
        )
    })?;
    let detail = run_detail(&state, &profile, &run_id)
        .await
        .map_err(|error| failure(ErrorCode::ServiceUnavailable, error))?
        .ok_or_else(|| failure(ErrorCode::RunNotFound, format!("run {run_id} is unknown")))?;
    if detail.run.status != RunState::Succeeded {
        return Err(failure(
            ErrorCode::RunInvalid,
            "the run has no published report to email",
        ));
    }
    let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
    let since = shifted(now, -REPORT_RATE_WINDOW_SECONDS);
    // Claim the send before building the report message. The atomic capped
    // claim checks the hourly limit and claims the slot under one lock or
    // transaction, so a duplicate or racing request cannot exceed the cap or
    // start attachment work it does not own.
    let email_id = auth.tokens.id();
    let now_text = shifted(now, 0);
    let stale_before = shifted(now, -REPORT_CLAIM_LEASE_SECONDS);
    match auth
        .store
        .claim_email_limited(
            &email_id,
            &current.user.user_id,
            "report",
            &run_id,
            &now_text,
            &stale_before,
            &since,
            REPORT_EMAILS_PER_HOUR,
        )
        .await
        .map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })? {
        EmailClaimOutcome::Claimed => {}
        EmailClaimOutcome::AlreadyClaimed => {
            return Ok(Json(ReportEmailReceipt {
                sent: false,
                recipient: current.user.email.clone(),
                email_id: None,
                sent_at: None,
                reason: Some("already_sent".to_owned()),
                message_bytes: None,
                attachments: Vec::new(),
            }));
        }
        EmailClaimOutcome::RateLimited => {
            return Err(failure(
                ErrorCode::ReportRateLimited,
                format!("at most {REPORT_EMAILS_PER_HOUR} report emails per hour"),
            ));
        }
    }
    let plan = match build_run_message(
        &state,
        &profile,
        &current.user.email,
        &run_id,
        detail.run.status.as_str(),
        &detail,
    )
    .await
    {
        Ok(plan) => plan,
        Err(error) => {
            auth.store
                .finish_email(&email_id, "failed", Some(error.as_str()), &now_text)
                .await
                .map_err(|_error| {
                    failure(
                        ErrorCode::Internal,
                        "the gateway could not complete the request",
                    )
                })?;
            return Err(failure(ErrorCode::ServiceUnavailable, error));
        }
    };
    match mailer.send(plan.message).await {
        Ok(()) => {
            auth.store
                .finish_email(&email_id, "sent", None, &now_text)
                .await
                .map_err(|_error| {
                    failure(
                        ErrorCode::Internal,
                        "the gateway could not complete the request",
                    )
                })?;
            Ok(Json(ReportEmailReceipt {
                sent: true,
                recipient: current.user.email.clone(),
                email_id: Some(email_id),
                sent_at: Some(now_text),
                reason: None,
                message_bytes: Some(plan.message_bytes),
                attachments: plan.audit,
            }))
        }
        Err(error) => {
            auth.store
                .finish_email(&email_id, "failed", Some(error.0.as_str()), &now_text)
                .await
                .map_err(|_error| {
                    failure(
                        ErrorCode::Internal,
                        "the gateway could not complete the request",
                    )
                })?;
            tracing::warn!(error = %error, "the report email was not accepted");
            Err(failure(
                ErrorCode::MailUnavailable,
                "the mail transport did not accept the message",
            ))
        }
    }
}
