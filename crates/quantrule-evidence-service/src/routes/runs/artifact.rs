//! Read one recorded run artifact by the hash the run row carries.

use quantrule_api::{Digest, ErrorCode};
use quantrule_service_api::RunManifest;

use crate::routes::{ApiFailure, failure};
use crate::runs::RunRecord;
use crate::state::EvidenceState;

/// Read one artifact from the run's recorded set.
///
/// Returns `Ok(None)` when the run does not record the name. A recorded blob is
/// read by its content key and verified against the recorded size and SHA-256.
pub(super) async fn read(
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
    let bytes = objects
        .get(&RunManifest::blob_key(&artifact.sha256))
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
