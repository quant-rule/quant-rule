//! Run listing, detail, archive, erase, and cancellation.
//!
//! The run row is authoritative. Archive and erase release the dataset
//! references and record the retention event; cancellation writes the terminal
//! state and the cancel intent.

use std::sync::Arc;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Json, Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use quantrule_api::{
    ArtifactKind, Digest, EraseReceipt, ErrorCode, ReferenceKind, RunDetail, RunDetailView,
    RunState, RunSummaryView,
};
use quantrule_runtime::clock;
use quantrule_runtime::queue::ROUTING_CANCELLED;
use quantrule_service_api::RunManifest;
use serde::Deserialize;

use crate::actions::{run_detail_actions, run_summary_actions};
use crate::releases::{CitationKind, CitationRelease};
use crate::routes::{ApiFailure, failure, request_profile};
use crate::runs::{CancelOutcome, RunArchiveOutcome, RunEraseOutcome};
use crate::state::EvidenceState;

/// The optional filters on a run list.
#[derive(Debug, Deserialize)]
pub(crate) struct RunListQuery {
    status: Option<String>,
    limit: Option<usize>,
    include_archived: Option<bool>,
}

pub(crate) async fn list_runs(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    query: Result<Query<RunListQuery>, QueryRejection>,
) -> Result<Json<Vec<RunSummaryView>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) =
        query.map_err(|_| failure(ErrorCode::RunInvalid, "the query is not a run filter"))?;
    let status = match query.status.as_deref() {
        None => None,
        Some(value) => Some(RunState::parse(value).ok_or_else(|| {
            failure(ErrorCode::RunInvalid, format!("unknown run status {value}"))
        })?),
    };
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let summaries = if query.include_archived.unwrap_or(false) {
        runs.list_including_archived(profile, status, limit).await
    } else {
        runs.list(profile, status, limit).await
    }
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(Json(
        summaries
            .into_iter()
            .map(|summary| {
                let allowed_actions =
                    run_summary_actions(summary.status, summary.archived_at.is_some());
                RunSummaryView {
                    run: summary,
                    allowed_actions,
                }
            })
            .collect(),
    ))
}

/// The typed confirmation required by a run erase.
#[derive(Debug, Deserialize)]
pub(crate) struct EraseRunQuery {
    confirm: Option<String>,
}

pub(crate) async fn archive_run(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<RunSummaryView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let _gate = state.history_gate.lock().await.map_err(|error| {
        failure(
            ErrorCode::Internal,
            format!("the history gate failed: {error}"),
        )
    })?;
    let archived_at =
        clock::now_utc().map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    match runs
        .archive(profile, id, archived_at)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    {
        RunArchiveOutcome::Archived(summary) => {
            let allowed_actions =
                run_summary_actions(summary.status, summary.archived_at.is_some());
            Ok(Json(RunSummaryView {
                run: summary,
                allowed_actions,
            }))
        }
        RunArchiveOutcome::Missing => Err(failure(
            ErrorCode::RunNotFound,
            "the run is unknown in this profile",
        )),
        RunArchiveOutcome::AlreadyArchived => Err(failure(
            ErrorCode::HistoryState,
            "the run is already archived",
        )),
    }
}

pub(crate) async fn erase_run(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    query: Result<Query<EraseRunQuery>, QueryRejection>,
) -> Result<Json<EraseReceipt>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::RunInvalid,
            "the query is not an erase confirmation",
        )
    })?;
    if query.confirm.as_deref() != Some(id.as_str()) {
        return Err(failure(
            ErrorCode::HistoryState,
            "erase requires --confirm with the exact run id",
        ));
    }
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let releases = state.releases.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::Internal,
            "no reference release log is configured",
        )
    })?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    let record = runs
        .get(profile.clone(), id.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
        .ok_or_else(|| failure(ErrorCode::RunNotFound, format!("run {id} is unknown")))?;
    let lineage = match state.lineage.as_ref() {
        Some(store) => store
            .get(
                profile.clone(),
                quantrule_api::RunId(
                    Digest::parse(&id)
                        .map_err(|error| failure(ErrorCode::RunInvalid, error.to_string()))?,
                ),
            )
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
        None => None,
    };
    let reference_id = format!("run:{id}");
    let mut stage_artifacts: Vec<Digest> = record.model_artifact_id.iter().cloned().collect();
    let mut signal_artifacts = Vec::new();
    if let Some(lineage) = &lineage {
        for reference in &lineage.references {
            match reference.kind {
                ReferenceKind::ModelArtifact => stage_artifacts.push(reference.id.clone()),
                ReferenceKind::SignalArtifact => signal_artifacts.push(reference.id.clone()),
                _ => {}
            }
        }
    }
    let mut citations = Vec::with_capacity(stage_artifacts.len() + signal_artifacts.len());
    for artifact_id in &stage_artifacts {
        citations.push(CitationRelease {
            profile: profile.clone(),
            kind: CitationKind::Stage,
            artifact_id: artifact_id.clone(),
            reference_id: reference_id.clone(),
        });
    }
    for artifact_id in &signal_artifacts {
        citations.push(CitationRelease {
            profile: profile.clone(),
            kind: CitationKind::Signal,
            artifact_id: artifact_id.clone(),
            reference_id: reference_id.clone(),
        });
    }
    let _gate = state.history_gate.lock().await.map_err(|error| {
        failure(
            ErrorCode::Internal,
            format!("the history gate failed: {error}"),
        )
    })?;
    let outcome = runs
        .erase_with_citations(profile.clone(), id.clone(), citations)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let receipt = match outcome {
        RunEraseOutcome::Erased(receipt) => receipt,
        RunEraseOutcome::Missing => {
            return Err(failure(
                ErrorCode::RunNotFound,
                "the run is unknown in this profile",
            ));
        }
        RunEraseOutcome::NotArchived => {
            return Err(failure(
                ErrorCode::HistoryState,
                "archive the run before erasing it",
            ));
        }
        RunEraseOutcome::Protected(status) => {
            return Err(failure(
                ErrorCode::HistoryProtected,
                format!("a {} run is evidence and cannot be erased", status.as_str()),
            ));
        }
    };
    // A database erase wrote a durable event. Leave every content-addressed
    // object to the grace-period sweep so a different run cannot lose a blob
    // between its upload and its artifact-row commit. The memory store has no
    // sweep, so it keeps the immediate best-effort path.
    if receipt.removed_run && !receipt.deferred_objects {
        for key in RunManifest::keys(&id, record.lease_term) {
            if let Err(error) = objects.delete(&key).await {
                tracing::warn!(run_id = %id, key = %key, %error, "erased run left a manifest behind");
            }
        }
        for blob in &receipt.blobs {
            if let Err(error) = objects.delete(&RunManifest::blob_key(blob)).await {
                tracing::warn!(run_id = %id, %error, "erased run left a blob behind");
            }
        }
    }
    // A shared run can outlive the erasing profile's submission. Release that
    // profile's citations even when the run row itself remains; the remaining
    // profile's citations still protect the stage/signal. The same citations
    // were written as durable tombstones in the erase transaction.
    if let Some(stages) = state.stages.as_ref() {
        for artifact_id in stage_artifacts {
            if let Err(error) = stages
                .release_artifact_reference(profile.clone(), artifact_id, reference_id.clone())
                .await
            {
                tracing::warn!(%error, "erased run did not release its stage reference");
            }
        }
    }
    for artifact_id in signal_artifacts {
        if let Err(error) = data
            .release_artifact_reference(
                profile.clone(),
                ArtifactKind::Signal,
                artifact_id,
                reference_id.clone(),
            )
            .await
        {
            tracing::warn!(%error, "erased run did not release its signal reference");
        }
    }
    // The store wrote the release tombstone in the erase transaction. Retrying
    // here is best effort: if the data service is unavailable, the tombstone
    // stays pending for the reconciler and the erase stands.
    if let Err(error) = crate::reconcile::release_all(releases.as_ref(), data.as_ref()).await {
        tracing::warn!(run_id = %id, %error, "the erased run's dataset reference will be retried");
    }
    if let Err(error) = crate::reconcile::release_citations_all(
        releases.as_ref(),
        state.stages.as_deref(),
        Some(data.as_ref()),
    )
    .await
    {
        tracing::warn!(run_id = %id, %error, "the erased run's citation releases will be retried");
    }
    Ok(Json(EraseReceipt {
        record_id: id,
        bytes: receipt.bytes,
    }))
}

/// Build the detail view with the actions its state and owner allow.
fn run_detail_view(detail: RunDetail, is_owner: bool) -> RunDetailView {
    let allowed_actions = run_detail_actions(detail.status, !detail.artifacts.is_empty(), is_owner);
    RunDetailView {
        run: detail,
        allowed_actions,
    }
}

pub(crate) fn parse_run_id(id: &str) -> Result<String, ApiFailure> {
    Digest::parse(id)
        .map(|digest| digest.to_string())
        .map_err(|error| failure(ErrorCode::RunInvalid, error.to_string()))
}

pub(crate) async fn get_run(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<RunDetailView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    match runs.get(profile.clone(), id.clone()).await {
        Ok(Some(record)) => {
            let mut detail = record.detail();
            let is_owner = detail.owner == profile.as_str();
            if !is_owner {
                // A shared run is visible to every submitter, but the first
                // submitter's profile id is not theirs to learn.
                detail.owner = profile.as_str().to_owned();
            }
            Ok(Json(run_detail_view(detail, is_owner)))
        }
        Ok(None) => Err(failure(
            ErrorCode::RunNotFound,
            format!("run {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

pub(crate) async fn cancel_run(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<RunDetailView>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    match runs.cancel(profile, id.clone()).await {
        Ok(CancelOutcome::Cancelled(record)) => {
            // The run row is authoritative; the message is an observation for
            // the worker's queue. A publish failure must not undo the cancel.
            if let Some(queue) = state.queue.as_ref() {
                let payload = serde_json::to_vec(&serde_json::json!({
                    "run_id": record.run_id.to_string(),
                }))
                .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
                if let Err(error) = queue.publish(ROUTING_CANCELLED, payload).await {
                    tracing::warn!(run_id = %record.run_id, %error, "cancel message was not published");
                }
            }
            Ok((
                StatusCode::ACCEPTED,
                Json(run_detail_view(record.detail(), true)),
            ))
        }
        Ok(CancelOutcome::Conflict(record)) => Err(failure(
            ErrorCode::RunConflict,
            format!(
                "run {} is already {}",
                record.run_id,
                record.status.as_str()
            ),
        )),
        Ok(CancelOutcome::Missing) => Err(failure(
            ErrorCode::RunNotFound,
            format!("run {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}
