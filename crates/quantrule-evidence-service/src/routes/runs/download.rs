//! Run artifact download and canonical digest serving.
//!
//! Artifact bytes are read by the content key the run recorded; a name never
//! selects a file. The digest is the canonical digest recorded by evidence.

use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::{Json, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::IntoResponse;
use futures_util::stream;
use quantrule_api::{ErrorCode, RunDigest, RunState};
use tokio::io::AsyncReadExt;

use crate::evidence::staged::StagedFile;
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

/// Stream a verified temporary file as a response body.
///
/// The body owns the staging guard, so the directory is removed when the client
/// finishes or disconnects. The file is never read into one `Vec<u8>`.
pub(crate) fn artifact_body(staged: StagedFile) -> Body {
    type Chunk = (Bytes, (Option<tokio::fs::File>, StagedFile));
    let stream = stream::try_unfold(
        (None::<tokio::fs::File>, staged),
        |(file, staged)| async move {
            let mut file = match file {
                Some(file) => file,
                None => staged.open().await?,
            };
            let mut buffer = vec![0_u8; 64 * 1024];
            let read = file.read(&mut buffer).await?;
            if read == 0 {
                return Ok::<Option<Chunk>, std::io::Error>(None);
            }
            buffer.truncate(read);
            Ok(Some((Bytes::from(buffer), (Some(file), staged))))
        },
    );
    Body::from_stream(stream)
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
    let staged = crate::evidence::staged::stage_blob(
        objects,
        &artifact.sha256,
        &artifact.name,
        artifact.bytes,
    )
    .await
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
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
        artifact_body(staged),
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
