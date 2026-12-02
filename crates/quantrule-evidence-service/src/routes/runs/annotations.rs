//! Run notes and tags.
//!
//! The route checks that the profile can see the run, normalizes the request,
//! and appends one version. The store owns the version sequence; the shared run
//! row and canonical digest are untouched.

use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, Path, State};
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{AnnotateRunRequest, ErrorCode, ProfileId, RunAnnotation, RunAnnotations};
use quantrule_runtime::clock;

use crate::annotations::AnnotationStore;
use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;
use quantrule_api::{Digest, RunId};

/// Read one run's annotation history.
pub(crate) async fn list(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<RunAnnotations>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let run_id = parse_annotation_run_id(&id)?;
    visible(&state, &profile, &run_id).await?;
    let store = store(&state)?;
    let versions = store
        .list(profile, run_id.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(Json(RunAnnotations { run_id, versions }))
}

/// Append one annotation version.
pub(crate) async fn append(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    payload: Result<Json<AnnotateRunRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<RunAnnotation>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let run_id = parse_annotation_run_id(&id)?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::RunInvalid,
            "the body is not an annotation request",
        )
    })?;
    visible(&state, &profile, &run_id).await?;
    let request = request
        .normalize()
        .map_err(|message| failure(ErrorCode::RunInvalid, message))?;
    let store = store(&state)?;
    let created_at =
        clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let owner = profile.as_str().to_owned();
    let annotation = store
        .append(
            profile,
            run_id,
            owner,
            request.note,
            request.tags,
            created_at,
        )
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok((StatusCode::CREATED, Json(annotation)))
}

fn parse_annotation_run_id(id: &str) -> Result<RunId, ApiFailure> {
    Digest::parse(id)
        .map(RunId)
        .map_err(|error| failure(ErrorCode::RunInvalid, error.to_string()))
}

fn store(state: &EvidenceState) -> Result<&Arc<dyn AnnotationStore>, ApiFailure> {
    state
        .annotations
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no annotation store is configured"))
}

async fn visible(
    state: &EvidenceState,
    profile: &ProfileId,
    run_id: &quantrule_api::RunId,
) -> Result<(), ApiFailure> {
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let found = runs
        .get(profile.clone(), run_id.to_string())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if found.is_none() {
        return Err(failure(
            ErrorCode::RunNotFound,
            format!("run {run_id} is unknown"),
        ));
    }
    Ok(())
}
