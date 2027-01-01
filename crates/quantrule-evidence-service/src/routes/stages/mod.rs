//! Stage submission, listing, detail, artifacts, cancellation, and cleanup.
//!
//! A stage run executes one engine outside the coupled run. The public surface
//! is profile-scoped and diagnostic: the record always projects `evidence:
//! false`, it has no canonical digest, and a stage id is never readable through
//! a run route. The route validates the referenced config and input through the
//! data service, derives the stage id from the stage contract, writes the row,
//! and publishes `stage.requested`.
//!
//! The submission carries only references. It never carries a candle, a
//! reading, a decision row, or a client path.

mod submit;

pub(crate) use submit::submit_stage;

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use quantrule_api::{
    DatasetReferenceKind, Digest, ErrorCode, ProfileId, StageArtifact, StageKind, StageRunDetail,
    StageRunDetailView, StageRunSummaryView, StageState,
};
use quantrule_runtime::client::DataClient;
use quantrule_runtime::queue::ROUTING_STAGE_CANCELLED;
use serde::Deserialize;

use crate::actions::stage_actions;
use crate::releases::ReferenceReleaseLog;
use crate::routes::runs::{artifact_body, artifact_content_type, check_artifact_name};
use crate::routes::{ApiFailure, data_failure, failure, request_profile};
use crate::runs::DatasetReferenceRelease;
use crate::stage::{StageCancelOutcome, StageDeleteOutcome, StageStore, retention};
use crate::state::EvidenceState;

/// The optional filters on a stage list.
#[derive(Debug, Deserialize)]
pub(crate) struct StageListQuery {
    kind: Option<String>,
    status: Option<String>,
    limit: Option<usize>,
}

fn parse_stage_id(id: &str) -> Result<String, ApiFailure> {
    Digest::parse(id)
        .map(|digest| digest.to_string())
        .map_err(|error| failure(ErrorCode::StageInvalid, error.to_string()))
}

fn parse_kind(value: &str) -> Result<StageKind, ApiFailure> {
    StageKind::parse(value).ok_or_else(|| {
        failure(
            ErrorCode::StageInvalid,
            format!("unknown stage kind {value}"),
        )
    })
}

async fn validate_dataset(
    state: &EvidenceState,
    profile: ProfileId,
    data_version: &Digest,
) -> Result<(), ApiFailure> {
    let data = state.data.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::ServiceUnavailable,
            "no data service is configured",
        )
    })?;
    match data
        .dataset_object(profile, data_version.to_string())
        .await
        .map_err(data_failure)?
    {
        Some(_) => Ok(()),
        None => Err(failure(
            ErrorCode::DatasetNotFound,
            format!("dataset {data_version} is unknown"),
        )),
    }
}

/// Release a failed stage submission's dataset reference only when no stage
/// row owns it.
///
/// The stage store can commit the row and then fail its post-commit read. A
/// pre-row failure has no row and must release the reference; a committed row
/// must keep it. An unreadable store keeps the reference: a leak blocks an
/// erase, while deleting a live stage's reference loses its dataset input.
async fn release_unowned_stage(
    stages: &dyn StageStore,
    data: &dyn DataClient,
    releases: Option<&dyn ReferenceReleaseLog>,
    profile: &ProfileId,
    stage_run_id: &str,
    data_version: &Digest,
) {
    match stages.get(profile.clone(), stage_run_id.to_owned()).await {
        Ok(None) => {}
        Ok(Some(_)) => {
            tracing::warn!(
                stage_run_id,
                "the failed submission already owns a stage; keeping its dataset reference"
            );
            return;
        }
        Err(error) => {
            tracing::warn!(
                stage_run_id,
                %error,
                "the failed submission's stage could not be read; keeping its dataset reference"
            );
            return;
        }
    }
    let reference_id = format!("stage:{stage_run_id}");
    if let Some(releases) = releases {
        let release = DatasetReferenceRelease {
            profile: profile.clone(),
            data_version: data_version.clone(),
            reference_id: reference_id.clone(),
            kind: DatasetReferenceKind::Stage,
        };
        if let Err(error) = releases.record(release).await {
            tracing::warn!(
                stage_run_id,
                %error,
                "the failed stage submission's release was not recorded"
            );
        }
    }
    if let Err(error) = data
        .release_dataset_reference(profile.clone(), data_version.clone(), reference_id)
        .await
    {
        tracing::warn!(
            stage_run_id,
            %error,
            "the failed stage submission's dataset reference was not released"
        );
    }
}

pub(crate) async fn list_stages(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    query: Result<Query<StageListQuery>, QueryRejection>,
) -> Result<Json<Vec<StageRunSummaryView>>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) =
        query.map_err(|_| failure(ErrorCode::StageInvalid, "the query is not a stage filter"))?;
    let kind = query.kind.as_deref().map(parse_kind).transpose()?;
    let status = query
        .status
        .as_deref()
        .map(|value| {
            StageState::parse(value).ok_or_else(|| {
                failure(
                    ErrorCode::StageInvalid,
                    format!("unknown stage status {value}"),
                )
            })
        })
        .transpose()?;
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    let summaries = stages
        .list(profile.clone(), kind, status, limit)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let mut views = Vec::with_capacity(summaries.len());
    for summary in summaries {
        let is_owner = stages
            .get(profile.clone(), summary.stage_run_id.to_string())
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
            .is_some_and(|record| record.owner == profile.as_str());
        let allowed_actions = stage_actions(
            summary.state,
            summary.artifact_id.is_some(),
            summary.cited,
            is_owner,
        );
        views.push(StageRunSummaryView {
            allowed_actions,
            stage: summary,
        });
    }
    Ok(Json(views))
}

pub(crate) async fn get_stage(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<StageRunDetailView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    match stages.get(profile.clone(), id.clone()).await {
        Ok(Some(record)) => {
            let detail =
                stage_detail_view(stages.as_ref(), record.detail(), profile.as_str()).await?;
            Ok(Json(detail))
        }
        Ok(None) => Err(failure(
            ErrorCode::StageNotFound,
            format!("stage {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

/// Build the detail view with its citation state and allowed actions.
async fn stage_detail_view(
    stages: &dyn StageStore,
    mut detail: StageRunDetail,
    profile: &str,
) -> Result<StageRunDetailView, ApiFailure> {
    let is_owner = detail.owner == profile;
    if !is_owner {
        // A shared stage is visible to every submitter, but the first
        // submitter's profile id is not theirs to learn.
        detail.owner = profile.to_owned();
    }
    if let Some(artifact) = detail.artifact.as_ref() {
        detail.cited = stages
            .artifact_cited(artifact.artifact_id.clone())
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    }
    let allowed_actions = stage_actions(
        detail.state,
        detail.artifact.is_some(),
        detail.cited,
        is_owner,
    );
    Ok(StageRunDetailView {
        stage: detail,
        allowed_actions,
    })
}

pub(crate) async fn get_stage_artifacts(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<StageArtifact>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    match stages.get(profile, id.clone()).await {
        Ok(Some(record)) => record.artifact.map(Json).ok_or_else(|| {
            failure(
                ErrorCode::StageConflict,
                format!("stage {id} has not produced an artifact"),
            )
        }),
        Ok(None) => Err(failure(
            ErrorCode::StageNotFound,
            format!("stage {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

pub(crate) async fn get_stage_artifact(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path((id, name)): Path<(String, String)>,
) -> Result<impl IntoResponse, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    check_artifact_name(&name).map_err(|message| failure(ErrorCode::StageInvalid, message))?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    let record = match stages.get(profile, id.clone()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::StageNotFound,
                format!("stage {id} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    let artifact = record.artifact.as_ref().ok_or_else(|| {
        failure(
            ErrorCode::StageConflict,
            format!("stage {id} has not produced an artifact"),
        )
    })?;
    let file = artifact
        .files
        .iter()
        .find(|file| file.name == name)
        .ok_or_else(|| {
            failure(
                ErrorCode::StageNotFound,
                format!("stage {id} has no artifact {name}"),
            )
        })?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let staged =
        crate::evidence::staged::stage_stage_blob(objects, &file.sha256, &file.name, file.bytes)
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let etag = format!("\"{}\"", file.sha256);
    Ok((
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                artifact_content_type(&name).to_owned(),
            ),
            (header::ETAG, etag),
        ],
        artifact_body(staged),
    ))
}

pub(crate) async fn cancel_stage(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<(StatusCode, Json<StageRunDetailView>), ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    let profile_text = profile.as_str().to_owned();
    match stages.cancel(profile, id.clone()).await {
        Ok(StageCancelOutcome::Cancelled(record)) => {
            // The stage row is authoritative; the message is an observation for
            // the worker's queue. A publish failure must not undo the cancel.
            if let Some(queue) = state.queue.as_ref() {
                let payload = quantrule_runtime::queue::encode(
                    ROUTING_STAGE_CANCELLED,
                    serde_json::json!({ "stage_run_id": record.stage_run_id.to_string() }),
                );
                if let Err(error) = queue.publish(ROUTING_STAGE_CANCELLED, payload).await {
                    tracing::warn!(stage_run_id = %record.stage_run_id, %error, "stage cancel message was not published");
                }
            }
            Ok((
                StatusCode::ACCEPTED,
                Json(stage_detail_view(stages.as_ref(), record.detail(), &profile_text).await?),
            ))
        }
        Ok(StageCancelOutcome::Conflict(record)) => Err(failure(
            ErrorCode::StageConflict,
            format!(
                "stage {} is already {}",
                record.stage_run_id,
                record.state.as_str()
            ),
        )),
        Ok(StageCancelOutcome::Missing) => Err(failure(
            ErrorCode::StageNotFound,
            format!("stage {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

pub(crate) async fn delete_stage(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_stage_id(&id)?;
    let stages: &Arc<dyn StageStore> = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    // The record path holds the same gate while it verifies blobs and marks the
    // row succeeded; the delete waits, then sees whether the row still exists.
    let _guard = state
        .stage_gate
        .lock()
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let deletion = match stages
        .delete(profile, id.clone())
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
    {
        StageDeleteOutcome::Deleted(deletion) => deletion,
        StageDeleteOutcome::Missing => {
            return Err(failure(
                ErrorCode::StageNotFound,
                format!("stage {id} is unknown"),
            ));
        }
        StageDeleteOutcome::Protected => {
            return Err(failure(
                ErrorCode::HistoryProtected,
                format!("stage {id} is cited by a run or signal"),
            ));
        }
    };
    if let Some(objects) = state.objects.as_ref()
        && let Err(error) = retention::remove_deleted(
            stages.as_ref(),
            objects.as_ref(),
            state.releases.as_deref(),
            state.data.as_deref(),
            &deletion,
        )
        .await
    {
        tracing::warn!(stage_run_id = %deletion.stage_run_id, %error, "stage objects were not fully deleted");
    }
    // A cancelled publish is best effort: the row is gone, so a pending worker
    // delivery finds nothing and stops.
    if let Some(queue) = state.queue.as_ref() {
        let payload = quantrule_runtime::queue::encode(
            ROUTING_STAGE_CANCELLED,
            serde_json::json!({ "stage_run_id": deletion.stage_run_id.to_string() }),
        );
        if let Err(error) = queue.publish(ROUTING_STAGE_CANCELLED, payload).await {
            tracing::warn!(stage_run_id = %deletion.stage_run_id, %error, "stage cleanup message was not published");
        }
    }
    Ok(StatusCode::NO_CONTENT)
}
