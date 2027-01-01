//! Read one recorded run artifact by the hash the run row carries.

use quantrule_api::{Digest, ErrorCode};

use crate::evidence::staged::StagedFile;
use crate::routes::{ApiFailure, failure};
use crate::runs::RunRecord;
use crate::state::EvidenceState;

/// The largest artifact the inline chart/analysis readers buffer in memory.
const MAX_INLINE_ARTIFACT_BYTES: u64 = 128 * 1024 * 1024;

/// Read one artifact from the run's recorded set.
///
/// Returns `Ok(None)` when the run does not record the name. A recorded blob is
/// read by its content key and verified against the recorded size and SHA-256.
pub(crate) async fn read(
    state: &EvidenceState,
    record: &RunRecord,
    name: &str,
) -> Result<Option<Vec<u8>>, ApiFailure> {
    let Some(artifact) = record
        .artifacts
        .iter()
        .find(|artifact| artifact.name == name)
    else {
        return Ok(None);
    };
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    if artifact.bytes > MAX_INLINE_ARTIFACT_BYTES {
        return Err(failure(
            ErrorCode::RunInvalid,
            format!(
                "the stored artifact {name} exceeds the inline analysis limit of {MAX_INLINE_ARTIFACT_BYTES} bytes"
            ),
        ));
    }
    let bytes = crate::evidence::artifacts::read_blob(objects, &artifact.sha256, &artifact.name)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    if bytes.len() as u64 != artifact.bytes || Digest::sha256(&bytes) != artifact.sha256 {
        return Err(failure(
            ErrorCode::Internal,
            format!("the stored artifact {name} does not match the run record"),
        ));
    }
    Ok(Some(bytes))
}

/// Stream one artifact to a private temporary file and verify its size/hash.
///
/// The streaming path is for the exhaustive `model/readings.csv`, which can
/// exceed the inline buffering limit on supported full-year runs. The returned
/// guard removes the temporary file when dropped.
pub(crate) async fn stage(
    state: &EvidenceState,
    record: &RunRecord,
    name: &str,
) -> Result<Option<StagedFile>, ApiFailure> {
    let Some(artifact) = record
        .artifacts
        .iter()
        .find(|artifact| artifact.name == name)
    else {
        return Ok(None);
    };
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
    Ok(Some(staged))
}
