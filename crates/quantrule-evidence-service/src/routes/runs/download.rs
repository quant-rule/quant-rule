//! Run artifact download and canonical digest serving.
//!
//! Artifact bytes are read by the content key the run recorded; a name never
//! selects a file. The digest is the canonical digest recorded by evidence.

use std::sync::Arc;

use axum::extract::{Json, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use quantrule_api::{Digest, ErrorCode, RunDigest, RunState};

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

use super::parse_run_id;

/// Refuse an artifact name that is not a safe relative path.
///
/// The name is a lookup key, not a filesystem path, but a nested artifact name
/// such as `execution/fills.csv` is a valid key. Empty segments, `.`, `..`, a
/// leading slash, a backslash, and NUL are refused so a name can never escape
/// the artifact set or select a file outside it.
pub(crate) fn check_artifact_name(name: &str) -> Result<(), &'static str> {
    let refused = name.is_empty()
        || name.starts_with('/')
        || name.contains('\\')
        || name.contains('\0')
        || name
            .split('/')
            .any(|segment| segment.is_empty() || segment == "." || segment == "..");
    if refused {
        return Err(
            "an artifact name is a relative path without empty, parent, or absolute segments",
        );
    }
    Ok(())
}

pub(crate) fn artifact_content_type(name: &str) -> &'static str {
    match name.rsplit('.').next() {
        Some("json") => "application/json",
        Some("csv") => "text/csv",
        Some("ndjson") => "application/x-ndjson",
        Some("txt" | "log") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// Serve one artifact by the hash the run recorded.
pub(crate) async fn get_run_artifact(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path((id, name)): Path<(String, String)>,
) -> Result<impl IntoResponse, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    check_artifact_name(&name).map_err(|message| failure(ErrorCode::RunInvalid, message))?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let record = match runs.get(profile, id.clone()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::RunNotFound,
                format!("run {id} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    if record.status != RunState::Succeeded {
        return Err(failure(
            ErrorCode::RunNotFound,
            format!("run {id} has no published artifact set"),
        ));
    }
    let artifact = record
        .artifacts
        .iter()
        .find(|artifact| artifact.name == name)
        .ok_or_else(|| {
            failure(
                ErrorCode::RunNotFound,
                format!("run {id} has no artifact {name}"),
            )
        })?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let bytes = crate::evidence::artifacts::read_blob(objects, &artifact.sha256, &artifact.name)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if bytes.len() as u64 != artifact.bytes || Digest::sha256(&bytes) != artifact.sha256 {
        return Err(failure(
            ErrorCode::Internal,
            "the stored artifact does not match the run record",
        ));
    }
    let etag = format!("\"{}\"", artifact.sha256);
    Ok((
        StatusCode::OK,
        [
            (
                header::CONTENT_TYPE,
                artifact_content_type(&name).to_owned(),
            ),
            (header::ETAG, etag),
        ],
        bytes,
    ))
}

/// The canonical digest of one run within the profile.
pub(crate) async fn get_run_digest(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<RunDigest>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    match runs.get(profile, id.clone()).await {
        Ok(Some(record)) => {
            let digest = if record.status == RunState::Succeeded {
                record.digest
            } else {
                None
            };
            Ok(Json(RunDigest {
                run_id: record.run_id,
                digest,
            }))
        }
        Ok(None) => Err(failure(
            ErrorCode::RunNotFound,
            format!("run {id} is unknown"),
        )),
        Err(error) => Err(failure(ErrorCode::Internal, error.to_string())),
    }
}
