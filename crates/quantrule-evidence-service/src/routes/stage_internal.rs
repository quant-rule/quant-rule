//! The worker's internal stage lifecycle.
//!
//! Claim, read, computed, and failed are the four hops the backtest stage
//! worker calls. They carry the shared `quantrule.internal/v1` records and no
//! profile: a stage row is shared, and the worker's authorization is the stage
//! run id. The public surface remains behind the gateway's profile validation.
//!
//! The computed hop verifies the stage manifest and every blob before it records
//! success. A missing or changed artifact leaves the row running, so a killed
//! worker exposes no visible artifact.

use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, Path, State};
use axum::http::HeaderMap;
use quantrule_api::{Digest, ErrorCode, StageKind};
use quantrule_service_api::{
    StageArtifactReferenceCount, StageArtifactReferenceRequest, StageClaim, StageClaimOutcome,
    StageComputed, StageFailed, StageHeartbeat, StageHeartbeatOutcome, StageManifest, StageRecord,
};

use crate::routes::{ApiFailure, failure, request_profile};
use crate::stage::{StageVerifyError, record_computed};
use crate::state::EvidenceState;

pub(crate) async fn get_stage(
    State(state): State<Arc<EvidenceState>>,
    Path(id): Path<String>,
) -> Result<Json<StageRecord>, ApiFailure> {
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    match stages.get_any(id.clone()).await {
        Ok(Some(record)) => Ok(Json(record)),
        Ok(None) => Err(failure(
            ErrorCode::StageNotFound,
            format!("stage {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

pub(crate) async fn find_stage_by_artifact(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path((kind, artifact_id)): Path<(String, String)>,
) -> Result<Json<StageRecord>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let kind = StageKind::parse(&kind).ok_or_else(|| {
        failure(
            ErrorCode::StageInvalid,
            format!("unknown stage kind {kind}"),
        )
    })?;
    let artifact_id = Digest::parse(&artifact_id)
        .map_err(|error| failure(ErrorCode::StageInvalid, error.to_string()))?;
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    match stages
        .find_by_artifact(profile, kind, artifact_id.clone())
        .await
    {
        Ok(Some(record)) => Ok(Json(record)),
        Ok(None) => Err(failure(
            ErrorCode::StageNotFound,
            format!(
                "no succeeded {} stage publishes artifact {artifact_id} in this profile",
                kind.as_str()
            ),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}

pub(crate) async fn claim_stage(
    State(state): State<Arc<EvidenceState>>,
    Path(id): Path<String>,
    payload: Result<Json<StageClaim>, JsonRejection>,
) -> Result<Json<StageClaimOutcome>, ApiFailure> {
    let Json(request) =
        payload.map_err(|_| failure(ErrorCode::StageInvalid, "the body is not a stage claim"))?;
    if request.stage_run_id.to_string() != id {
        return Err(failure(
            ErrorCode::StageInvalid,
            "the claim names a different stage than the path",
        ));
    }
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    if request.redelivered {
        tracing::debug!(stage_run_id = %id, "a redelivered stage claim is decided by the lease");
    }
    stages
        .claim(id, request.holder, request.continuation)
        .await
        .map(Json)
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))
}

pub(crate) async fn heartbeat_stage(
    State(state): State<Arc<EvidenceState>>,
    Path(id): Path<String>,
    payload: Result<Json<StageHeartbeat>, JsonRejection>,
) -> Result<Json<StageHeartbeatOutcome>, ApiFailure> {
    let Json(heartbeat) = payload
        .map_err(|_| failure(ErrorCode::StageInvalid, "the body is not a stage heartbeat"))?;
    if heartbeat.stage_run_id.to_string() != id {
        return Err(failure(
            ErrorCode::StageInvalid,
            "the heartbeat names a different stage than the path",
        ));
    }
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    stages
        .renew(id, heartbeat.holder, heartbeat.term)
        .await
        .map(Json)
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))
}

pub(crate) async fn computed_stage(
    State(state): State<Arc<EvidenceState>>,
    Path(id): Path<String>,
    payload: Result<Json<StageComputed>, JsonRejection>,
) -> Result<Json<StageRecord>, ApiFailure> {
    let Json(computed) = payload
        .map_err(|_| failure(ErrorCode::StageInvalid, "the body is not a computed stage"))?;
    if computed.stage_run_id.to_string() != id {
        return Err(failure(
            ErrorCode::StageInvalid,
            "the computed stage names a different stage than the path",
        ));
    }
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let _guard = state
        .stage_gate
        .lock()
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let keys: Vec<String> = computed
        .artifact
        .files
        .iter()
        .map(|file| StageManifest::blob_key(&file.sha256))
        .collect();
    let _locks = state
        .object_locks
        .lock_keys(&keys)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    record_computed(
        stages.as_ref(),
        objects.as_ref(),
        &id,
        computed.lease_term,
        computed.artifact,
    )
    .await
    .map(Json)
    .map_err(stage_verify_failure)
}

fn stage_verify_failure(error: StageVerifyError) -> ApiFailure {
    match error {
        StageVerifyError::Missing(message) => failure(ErrorCode::StageNotFound, message),
        StageVerifyError::Manifest(message)
        | StageVerifyError::Mismatch(message)
        | StageVerifyError::Artifact(message) => failure(ErrorCode::StageInvalid, message),
        StageVerifyError::Store(message) => failure(ErrorCode::Internal, message),
        StageVerifyError::ObjectStore(message) => failure(ErrorCode::ServiceUnavailable, message),
    }
}

pub(crate) async fn add_stage_artifact_reference(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    payload: Result<Json<StageArtifactReferenceRequest>, JsonRejection>,
) -> Result<Json<StageArtifactReferenceCount>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let artifact_id =
        Digest::parse(&id).map_err(|error| failure(ErrorCode::StageInvalid, error.to_string()))?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::StageInvalid,
            "the body is not a stage artifact reference",
        )
    })?;
    let reference_id = request.reference_id.trim().to_owned();
    if reference_id.is_empty() || reference_id.len() > 256 {
        return Err(failure(
            ErrorCode::StageInvalid,
            "a reference id must be between 1 and 256 characters",
        ));
    }
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    // The citation insert is part of the same critical section as stage
    // delete/TTL. Without this gate, retention can see no citation, delete the
    // stage, and then accept this citation for a stage that no longer exists.
    let _gate = state
        .stage_gate
        .lock()
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let references = stages
        .add_artifact_reference(profile, artifact_id.clone(), reference_id, request.kind)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if references == 0 {
        return Err(failure(
            ErrorCode::StageNotFound,
            format!("stage artifact {artifact_id} is unknown"),
        ));
    }
    Ok(Json(StageArtifactReferenceCount { references }))
}

pub(crate) async fn release_stage_artifact_reference(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    payload: Result<Json<StageArtifactReferenceRequest>, JsonRejection>,
) -> Result<Json<StageArtifactReferenceCount>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let artifact_id =
        Digest::parse(&id).map_err(|error| failure(ErrorCode::StageInvalid, error.to_string()))?;
    let Json(request) = payload.map_err(|_| {
        failure(
            ErrorCode::StageInvalid,
            "the body is not a stage artifact reference",
        )
    })?;
    let reference_id = request.reference_id.trim().to_owned();
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    // The release joins the same critical section as add, delete, and TTL.
    let _gate = state
        .stage_gate
        .lock()
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let references = stages
        .release_artifact_reference(profile, artifact_id, reference_id)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(Json(StageArtifactReferenceCount { references }))
}

pub(crate) async fn failed_stage(
    State(state): State<Arc<EvidenceState>>,
    Path(id): Path<String>,
    payload: Result<Json<StageFailed>, JsonRejection>,
) -> Result<Json<StageRecord>, ApiFailure> {
    let Json(failed) =
        payload.map_err(|_| failure(ErrorCode::StageInvalid, "the body is not a failed stage"))?;
    if failed.stage_run_id.to_string() != id {
        return Err(failure(
            ErrorCode::StageInvalid,
            "the failed stage names a different stage than the path",
        ));
    }
    let stages = state
        .stages
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no stage store is configured"))?;
    stages
        .fail(id, failed.lease_term, failed.error)
        .await
        .map(Json)
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::StageVerifyError;

    #[test]
    fn stage_verify_errors_map_to_definitive_and_retryable_envelopes() {
        let cases = [
            (
                StageVerifyError::Missing("stage is unknown".to_owned()),
                ErrorCode::StageNotFound,
                404,
            ),
            (
                StageVerifyError::Manifest("the manifest is missing".to_owned()),
                ErrorCode::StageInvalid,
                400,
            ),
            (
                StageVerifyError::Mismatch("the manifest disagrees".to_owned()),
                ErrorCode::StageInvalid,
                400,
            ),
            (
                StageVerifyError::Artifact("the blob changed".to_owned()),
                ErrorCode::StageInvalid,
                400,
            ),
            (
                StageVerifyError::Store("the database is unavailable".to_owned()),
                ErrorCode::Internal,
                500,
            ),
            (
                StageVerifyError::ObjectStore("the object store is unavailable".to_owned()),
                ErrorCode::ServiceUnavailable,
                503,
            ),
        ];
        for (error, expected_code, expected_status) in cases {
            let (status, Json(envelope)) = stage_verify_failure(error);
            assert_eq!(status.as_u16(), expected_status);
            assert_eq!(envelope.error.code, expected_code);
        }
    }
}
