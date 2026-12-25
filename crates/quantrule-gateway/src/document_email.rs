//! On-demand self-email for the research comparison and simulation review
//! documents, plus read-only previews.
//!
//! All document emails use the same recipient rule, attachment planner, final
//! encoded MIME cap, hourly document-email limit, and idempotency identity.
//! Comparison/review emails attach their own PDF only; no run configs or
//! artifacts are silently added.

use std::sync::Arc;

use axum::Extension;
use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use quantrule_api::{
    ErrorCode, ImprovementComparison, PROFILE_HEADER, ProfileId, ReportEmailAttachmentKind,
    ReportEmailPreview, ReportEmailReceipt, SimulationReview,
};
use quantrule_runtime::client::{Service, encode_path_segment};
use serde::Deserialize;

use crate::auth::mailer::{MailAttachment, MailMessage, sender_address};
use crate::auth::routes::require_user;
use crate::auth::store::EmailClaimOutcome;
use crate::auth::{AuthState, CurrentUser, now_seconds, shifted};
use crate::notify::evidence_json;
use crate::report_attachments::{AttachmentPlan, SingleDocument, plan_single_document};
use crate::server::{ApiFailure, AppState, failure, request_profile};

const REPORT_EMAILS_PER_HOUR: u64 = 10;
const REPORT_RATE_WINDOW_SECONDS: i64 = 3_600;

#[derive(Debug, Deserialize)]
pub(crate) struct BaselineQuery {
    baseline: Option<String>,
}

struct EmailActor {
    current: CurrentUser,
    profile: ProfileId,
    auth: Arc<AuthState>,
    recipient: String,
    from: String,
}

async fn email_actor(
    state: &AppState,
    headers: &HeaderMap,
    user: Option<Extension<CurrentUser>>,
) -> Result<EmailActor, ApiFailure> {
    let current = require_user(state, user)?;
    let profile = request_profile(state, headers, Some(&current)).await?;
    let auth = state.auth.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::AuthModeDisabled,
            "accounts are disabled; there is no document-email recipient",
        )
    })?;
    if current.user.email_verified_at.is_none() {
        return Err(failure(
            ErrorCode::MailUnavailable,
            "verify the account email before previewing or sending a document",
        ));
    }
    if auth.mailer.is_none() {
        return Err(failure(
            ErrorCode::MailUnavailable,
            "the mail transport is not configured",
        ));
    }
    let from = sender_address(&auth.config.mail)
        .ok_or_else(|| {
            failure(
                ErrorCode::MailUnavailable,
                "the mail transport is not configured",
            )
        })?
        .to_owned();
    Ok(EmailActor {
        recipient: current.user.email.clone(),
        current,
        profile,
        auth: Arc::clone(auth),
        from,
    })
}

/// The idempotency identity for an on-demand document email.
///
/// The tuple is `(kind, subject_id)`. Run-report identities keep their legacy
/// shape so existing email-log rows remain idempotent. Other documents include
/// the owning profile id, their type, and source id in the subject key;
/// research comparisons also include the resolved baseline id (or `-` when no
/// baseline exists). Profiles share one user and can reuse ids, so the profile
/// id is part of the identity.
pub(crate) fn document_email_key(
    profile_id: &str,
    document_kind: &str,
    source_id: &str,
    baseline_id: Option<&str>,
) -> (&'static str, String) {
    match document_kind {
        "run_report" => ("report", source_id.to_owned()),
        "research_comparison" => (
            "report",
            format!(
                "research_comparison:{profile_id}:{source_id}:{}",
                baseline_id.unwrap_or("-")
            ),
        ),
        "simulation_review" => (
            "report",
            format!("simulation_review:{profile_id}:{source_id}"),
        ),
        other => ("report", format!("{other}:{profile_id}:{source_id}")),
    }
}

fn comparison_path(id: &str, baseline: Option<&str>) -> String {
    let base = format!("/research/runs/{}/compare", encode_path_segment(id));
    match baseline {
        Some(baseline) if !baseline.is_empty() => {
            format!("{base}?baseline={}", encode_path_segment(baseline))
        }
        _ => base,
    }
}

fn comparison_pdf_path(id: &str, baseline: Option<&str>) -> String {
    let base = format!("/research/runs/{}/comparison.pdf", encode_path_segment(id));
    match baseline {
        Some(baseline) if !baseline.is_empty() => {
            format!("{base}?baseline={}", encode_path_segment(baseline))
        }
        _ => base,
    }
}

async fn fetch_comparison(
    state: &AppState,
    actor: &EmailActor,
    id: &str,
    baseline: Option<&str>,
) -> Result<ImprovementComparison, ApiFailure> {
    let path = comparison_path(id, baseline);
    evidence_json(state, &actor.profile, &path)
        .await
        .map_err(|error| {
            let code = if error.contains("404") {
                ErrorCode::ResearchNotFound
            } else {
                ErrorCode::ServiceUnavailable
            };
            failure(code, error)
        })
}

async fn fetch_simulation_review(
    state: &AppState,
    actor: &EmailActor,
    id: &str,
) -> Result<SimulationReview, ApiFailure> {
    let upstream = state.simulation_upstream.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "the simulation service is not configured",
        )
    })?;
    let path = format!("/simulation/runs/{}/review", encode_path_segment(id));
    let request = axum::http::Request::builder()
        .method(axum::http::Method::GET)
        .uri(&path)
        .header(PROFILE_HEADER, actor.profile.as_str())
        .body(axum::body::Body::empty())
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let response = upstream
        .forward_with_deadline(
            Service::Simulation,
            request,
            std::time::Duration::from_secs(30),
        )
        .await
        .map_err(|error| failure(ErrorCode::ServiceUnavailable, error.public_message()))?;
    let status = response.status();
    if !status.is_success() {
        let code = if status.as_u16() == 404 {
            ErrorCode::SimulationNotFound
        } else {
            ErrorCode::ServiceUnavailable
        };
        return Err(failure(
            code,
            format!("the simulation service answered {status}"),
        ));
    }
    let bytes = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    serde_json::from_slice(&bytes).map_err(|error| failure(ErrorCode::Internal, error.to_string()))
}

fn comparison_message(
    actor: &EmailActor,
    state: &AppState,
    id: &str,
    comparison: &ImprovementComparison,
    attachments: &[MailAttachment],
) -> MailMessage {
    let public_url = state
        .auth
        .as_ref()
        .and_then(|auth| auth.config.public_url.as_deref())
        .unwrap_or_default();
    let baseline = comparison.baseline_id.as_deref().unwrap_or("none");
    let candidate = comparison
        .candidate_digest
        .as_ref()
        .map_or_else(|| "not linked".to_owned(), ToString::to_string);
    let baseline_digest = comparison
        .baseline_digest
        .as_ref()
        .map_or_else(|| "not available".to_owned(), ToString::to_string);
    MailMessage {
        to: actor.recipient.clone(),
        subject: format!("QuantRule research comparison {id}"),
        text: format!(
            "QuantRule research comparison for {id}.\n\nTier: {}\nBaseline: {baseline}\nCandidate digest: {candidate}\nBaseline digest: {baseline_digest}\n\nOpen the comparison:\n{public_url}/#/research/{id}\n\nThe comparison PDF is a presentation copy; the published comparison remains the evidence.\n",
            comparison.tier.as_str()
        ),
        attachments: attachments.to_vec(),
    }
}

fn simulation_message(
    actor: &EmailActor,
    state: &AppState,
    id: &str,
    attachments: &[MailAttachment],
) -> MailMessage {
    let public_url = state
        .auth
        .as_ref()
        .and_then(|auth| auth.config.public_url.as_deref())
        .unwrap_or_default();
    MailMessage {
        to: actor.recipient.clone(),
        subject: format!("QuantRule simulation review {id}"),
        text: format!(
            "QuantRule simulation review for {id}.\n\nResearch plane — never evidence. A simulation has no run id, no canonical digest, and no queue message; it never feeds a strategy or a run artifact.\n\nOpen the review:\n{public_url}/#/simulation/{id}\n\nThe review PDF is a presentation copy of the research plane, never evidence.\n"
        ),
        attachments: attachments.to_vec(),
    }
}

async fn build_comparison_plan(
    state: &AppState,
    actor: &EmailActor,
    id: &str,
    comparison: &ImprovementComparison,
) -> Result<AttachmentPlan, ApiFailure> {
    let baseline = comparison.baseline_id.as_deref();
    let pdf_path = comparison_pdf_path(id, baseline);
    plan_single_document(
        state,
        &actor.profile,
        SingleDocument {
            service: Service::Evidence,
            pdf_path: &pdf_path,
            filename: "research-comparison.pdf",
            kind: ReportEmailAttachmentKind::ResearchComparisonPdf,
            from: &actor.from,
        },
        |attachments| comparison_message(actor, state, id, comparison, attachments),
    )
    .await
    .map_err(|error| failure(ErrorCode::ServiceUnavailable, error))
}

async fn build_simulation_plan(
    state: &AppState,
    actor: &EmailActor,
    id: &str,
) -> Result<AttachmentPlan, ApiFailure> {
    let pdf_path = format!("/simulation/runs/{}/review.pdf", encode_path_segment(id));
    plan_single_document(
        state,
        &actor.profile,
        SingleDocument {
            service: Service::Simulation,
            pdf_path: &pdf_path,
            filename: "simulation-review.pdf",
            kind: ReportEmailAttachmentKind::SimulationReviewPdf,
            from: &actor.from,
        },
        |attachments| simulation_message(actor, state, id, attachments),
    )
    .await
    .map_err(|error| failure(ErrorCode::ServiceUnavailable, error))
}

fn preview_from_plan(
    document_kind: &str,
    source_id: &str,
    baseline_id: Option<&str>,
    recipient: &str,
    plan: &AttachmentPlan,
    already_sent: bool,
) -> ReportEmailPreview {
    ReportEmailPreview {
        document_kind: document_kind.to_owned(),
        source_id: source_id.to_owned(),
        baseline_id: baseline_id.map(str::to_owned),
        recipient: recipient.to_owned(),
        subject: plan.message.subject.clone(),
        body_text: plan.message.text.clone(),
        message_bytes: plan.message_bytes,
        attachments: plan.audit.clone(),
        already_sent,
    }
}

async fn already_sent(
    actor: &EmailActor,
    document_kind: &str,
    source_id: &str,
    baseline_id: Option<&str>,
) -> Result<bool, ApiFailure> {
    let (kind, subject) = document_email_key(
        actor.profile.as_str(),
        document_kind,
        source_id,
        baseline_id,
    );
    actor
        .auth
        .store
        .email_accepted(&actor.current.user.user_id, kind, &subject)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))
}

/// Preview a research comparison email without side effects.
pub(crate) async fn preview_research_comparison_email(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    query: Result<Query<BaselineQuery>, axum::extract::rejection::QueryRejection>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<ReportEmailPreview>, ApiFailure> {
    let actor = email_actor(&state, &headers, user).await?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::ResearchInvalid,
            "the query is not a baseline filter",
        )
    })?;
    let comparison = fetch_comparison(&state, &actor, &id, query.baseline.as_deref()).await?;
    let plan = build_comparison_plan(&state, &actor, &id, &comparison).await?;
    let baseline = comparison.baseline_id.as_deref();
    let sent = already_sent(&actor, "research_comparison", &id, baseline).await?;
    Ok(Json(preview_from_plan(
        "research_comparison",
        &id,
        baseline,
        &actor.recipient,
        &plan,
        sent,
    )))
}

/// Send the research comparison PDF to the signed-in account.
pub(crate) async fn send_research_comparison_email(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    query: Result<Query<BaselineQuery>, axum::extract::rejection::QueryRejection>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<ReportEmailReceipt>, ApiFailure> {
    let actor = email_actor(&state, &headers, user).await?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::ResearchInvalid,
            "the query is not a baseline filter",
        )
    })?;
    let comparison = fetch_comparison(&state, &actor, &id, query.baseline.as_deref()).await?;
    let baseline = comparison.baseline_id.clone();
    let claim =
        match claim_document(&actor, "research_comparison", &id, baseline.as_deref()).await? {
            ClaimOutcome::Claimed(claim) => claim,
            ClaimOutcome::AlreadySent(receipt) => return Ok(Json(receipt)),
        };
    let plan = match build_comparison_plan(&state, &actor, &id, &comparison).await {
        Ok(plan) => plan,
        Err(error) => {
            mark_failed(
                &actor,
                &claim,
                &format!("attachment build failed with status {}", error.0),
            )
            .await?;
            return Err(error);
        }
    };
    send_with_plan(&actor, claim, plan).await
}

/// Preview a simulation review email without side effects.
pub(crate) async fn preview_simulation_review_email(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<ReportEmailPreview>, ApiFailure> {
    let actor = email_actor(&state, &headers, user).await?;
    let _review = fetch_simulation_review(&state, &actor, &id).await?;
    let plan = build_simulation_plan(&state, &actor, &id).await?;
    let sent = already_sent(&actor, "simulation_review", &id, None).await?;
    Ok(Json(preview_from_plan(
        "simulation_review",
        &id,
        None,
        &actor.recipient,
        &plan,
        sent,
    )))
}

/// Send the simulation review PDF to the signed-in account.
pub(crate) async fn send_simulation_review_email(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<ReportEmailReceipt>, ApiFailure> {
    let actor = email_actor(&state, &headers, user).await?;
    let _review = fetch_simulation_review(&state, &actor, &id).await?;
    let claim = match claim_document(&actor, "simulation_review", &id, None).await? {
        ClaimOutcome::Claimed(claim) => claim,
        ClaimOutcome::AlreadySent(receipt) => return Ok(Json(receipt)),
    };
    let plan = match build_simulation_plan(&state, &actor, &id).await {
        Ok(plan) => plan,
        Err(error) => {
            mark_failed(
                &actor,
                &claim,
                &format!("attachment build failed with status {}", error.0),
            )
            .await?;
            return Err(error);
        }
    };
    send_with_plan(&actor, claim, plan).await
}

struct EmailClaim {
    email_id: String,
    now_text: String,
}

enum ClaimOutcome {
    Claimed(EmailClaim),
    AlreadySent(ReportEmailReceipt),
}

async fn claim_document(
    actor: &EmailActor,
    document_kind: &str,
    source_id: &str,
    baseline_id: Option<&str>,
) -> Result<ClaimOutcome, ApiFailure> {
    actor.auth.mailer.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::MailUnavailable,
            "the mail transport is not configured",
        )
    })?;
    let (kind, subject) = document_email_key(
        actor.profile.as_str(),
        document_kind,
        source_id,
        baseline_id,
    );
    let now = now_seconds().map_err(|error| failure(ErrorCode::Internal, error))?;
    let since = shifted(now, -REPORT_RATE_WINDOW_SECONDS);
    let email_id = actor.auth.tokens.id();
    let now_text = shifted(now, 0);
    let stale_before = shifted(now, -600);
    match actor
        .auth
        .store
        .claim_email_limited(
            &email_id,
            &actor.current.user.user_id,
            kind,
            &subject,
            &now_text,
            &stale_before,
            &since,
            REPORT_EMAILS_PER_HOUR,
        )
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    {
        EmailClaimOutcome::Claimed => Ok(ClaimOutcome::Claimed(EmailClaim { email_id, now_text })),
        EmailClaimOutcome::AlreadyClaimed => Ok(ClaimOutcome::AlreadySent(ReportEmailReceipt {
            sent: false,
            recipient: actor.recipient.clone(),
            email_id: None,
            sent_at: None,
            reason: Some("already_sent".to_owned()),
            message_bytes: None,
            attachments: Vec::new(),
        })),
        EmailClaimOutcome::RateLimited => Err(failure(
            ErrorCode::ReportRateLimited,
            format!("at most {REPORT_EMAILS_PER_HOUR} report emails per hour"),
        )),
    }
}

async fn mark_failed(
    actor: &EmailActor,
    claim: &EmailClaim,
    detail: &str,
) -> Result<(), ApiFailure> {
    actor
        .auth
        .store
        .finish_email(&claim.email_id, "failed", Some(detail), &claim.now_text)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))
}

async fn send_with_plan(
    actor: &EmailActor,
    claim: EmailClaim,
    plan: AttachmentPlan,
) -> Result<Json<ReportEmailReceipt>, ApiFailure> {
    let mailer = actor.auth.mailer.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::MailUnavailable,
            "the mail transport is not configured",
        )
    })?;
    match mailer.send(plan.message).await {
        Ok(()) => {
            actor
                .auth
                .store
                .finish_email(&claim.email_id, "sent", None, &claim.now_text)
                .await
                .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
            Ok(Json(ReportEmailReceipt {
                sent: true,
                recipient: actor.recipient.clone(),
                email_id: Some(claim.email_id),
                sent_at: Some(claim.now_text),
                reason: None,
                message_bytes: Some(plan.message_bytes),
                attachments: plan.audit,
            }))
        }
        Err(error) => {
            actor
                .auth
                .store
                .finish_email(
                    &claim.email_id,
                    "failed",
                    Some(error.0.as_str()),
                    &claim.now_text,
                )
                .await
                .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
            Err(failure(
                ErrorCode::MailUnavailable,
                "the mail transport did not accept the message",
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_idempotency_keys_separate_profile_type_source_and_baseline() {
        let (kind, run) = document_email_key("alice", "run_report", "run-a", None);
        let (_, comparison_a) =
            document_email_key("alice", "research_comparison", "MODEL-1", Some("BASE-A"));
        let (_, comparison_b) =
            document_email_key("alice", "research_comparison", "MODEL-1", Some("BASE-B"));
        let (_, comparison_none) =
            document_email_key("alice", "research_comparison", "MODEL-1", None);
        let (_, comparison_other_profile) =
            document_email_key("beta", "research_comparison", "MODEL-1", Some("BASE-A"));
        let (_, simulation) = document_email_key("alice", "simulation_review", "sim-a", None);
        let (_, simulation_other_profile) =
            document_email_key("beta", "simulation_review", "sim-a", None);
        assert_eq!(kind, "report");
        assert_eq!(run, "run-a");
        assert_ne!(comparison_a, comparison_b);
        assert_ne!(comparison_a, comparison_none);
        assert_ne!(comparison_a, comparison_other_profile);
        assert_ne!(comparison_a, run);
        assert_ne!(simulation, run);
        assert_ne!(simulation, simulation_other_profile);
        assert!(comparison_a.contains("research_comparison:alice:MODEL-1:BASE-A"));
        assert!(comparison_other_profile.contains("research_comparison:beta:MODEL-1:BASE-A"));
        assert_eq!(simulation, "simulation_review:alice:sim-a");
    }
}
