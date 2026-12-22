//! The human decision and its atomic registry row.

use std::sync::Arc;

use crate::research::DecisionWrite;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, Path, State};
use axum::http::HeaderMap;
use quantrule_api::{
    BaselineRecord, DecideImprovementRequest, ErrorCode, Identity, IdentityKind,
    ImprovementDecision, ImprovementRunDetailView, ImprovementRunState, ImprovementTier,
    InvalidationRecord, RunState,
};

use super::{date_of, decision_failure, detail_view, linked_run, load, now, refresh_digest, store};
use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

/// Record exactly one human decision, atomically with its registry row.
pub(crate) async fn decide(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    payload: Result<Json<DecideImprovementRequest>, JsonRejection>,
) -> Result<Json<ImprovementRunDetailView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::ResearchInvalid,
            "the body is not a decision request",
        )
    })?;
    if request.note.trim().is_empty() {
        return Err(failure(
            ErrorCode::ResearchInvalid,
            "a decision needs a non-empty note",
        ));
    }
    let store = store(&state)?;
    let detail = load(store.as_ref(), &profile, &id).await?;
    let detail = refresh_digest(&state, store.as_ref(), &profile, detail).await?;
    if detail.state == ImprovementRunState::Decided {
        return Err(failure(
            ErrorCode::ResearchConflict,
            "the decision is already recorded",
        ));
    }
    if detail.state == ImprovementRunState::Created {
        return Err(failure(
            ErrorCode::ResearchConflict,
            "a decision needs a submitted pipeline run",
        ));
    }
    let decided_at = now()?;
    let mut baseline = None;
    let mut invalidation = None;
    match request.decision {
        ImprovementDecision::Accepted => {
            let run = linked_run(&state, &profile, &detail).await?;
            if run.status != RunState::Succeeded {
                return Err(failure(
                    ErrorCode::ResearchConflict,
                    format!(
                        "an accepted decision needs a succeeded pipeline run; this run is {}",
                        run.status.as_str()
                    ),
                ));
            }
            if detail.canonical_digest.is_none() {
                return Err(failure(
                    ErrorCode::ResearchConflict,
                    "an accepted decision needs the canonical digest",
                ));
            }
            let Some(run_id) = detail.pipeline_run_id.clone() else {
                return Err(failure(
                    ErrorCode::ResearchConflict,
                    "an accepted decision needs a linked pipeline run",
                ));
            };
            let model_version = if detail.manifest.tier == ImprovementTier::Model {
                let raw = run.model_version.trim();
                if raw.is_empty() || raw == "none" {
                    return Err(failure(
                        ErrorCode::ResearchConflict,
                        "an accepted model baseline needs a linked run with a model identity",
                    ));
                }
                if raw.contains(',') {
                    return Err(failure(
                        ErrorCode::ResearchConflict,
                        "an accepted model baseline needs exactly one model identity; the linked run selects multiple models",
                    ));
                }
                let identity = Identity::parse(raw).map_err(|error| {
                    failure(
                        ErrorCode::ResearchConflict,
                        format!(
                            "the linked run model identity {raw} is invalid: {}",
                            error.reason()
                        ),
                    )
                })?;
                if identity.kind() != IdentityKind::Model {
                    return Err(failure(
                        ErrorCode::ResearchConflict,
                        "the linked run model identity is not a model identity",
                    ));
                }
                Some(identity.to_string())
            } else {
                None
            };
            baseline = Some(BaselineRecord {
                model_version,
                baseline_id: detail.improvement_id.clone(),
                tier: detail.manifest.tier,
                run_id: Some(run_id.to_string()),
                improvement_id: Some(detail.improvement_id.clone()),
                accepted_by: "Human".to_owned(),
                accepted_on: date_of(&decided_at),
                scope: format!(
                    "{}; partition {}; commit {}",
                    detail.manifest.hypothesis,
                    detail.manifest.partition.as_str(),
                    detail.manifest.code_commit
                ),
                supersedes: None,
                created_at: decided_at.clone(),
            });
        }
        ImprovementDecision::Invalidated => {
            let Some(run_id) = detail.pipeline_run_id.clone() else {
                return Err(failure(
                    ErrorCode::ResearchConflict,
                    "an invalidated decision needs a linked pipeline run",
                ));
            };
            invalidation = Some(InvalidationRecord {
                invalidation_id: detail.improvement_id.clone(),
                date: date_of(&decided_at),
                commit: detail.manifest.code_commit.clone(),
                removed: run_id.to_string(),
                reason: request.note.clone(),
                superseded_by: None,
                created_at: decided_at.clone(),
            });
        }
        ImprovementDecision::Rejected
        | ImprovementDecision::NoEdge
        | ImprovementDecision::NewHypothesis => {}
    }
    let updated = store
        .decide_with_registry(
            profile.clone(),
            detail.improvement_id,
            DecisionWrite {
                decision: request.decision,
                note: request.note,
                decided_at,
                baseline,
                invalidation,
            },
        )
        .await
        .map_err(decision_failure)?;
    // The outbox row was written in the decision transaction; the research
    // publisher delivers it. A direct publish here would be a second,
    // non-durable path.
    Ok(Json(detail_view(updated)))
}
