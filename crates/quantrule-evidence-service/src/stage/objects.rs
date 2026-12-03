//! Object keys owned by one stage run.
//!
//! The erase tombstone records every key so a retry can remove every attempt
//! manifest and every blob without re-reading the artifact table.

use quantrule_api::StageRunId;
use quantrule_service_api::StageManifest;

/// Every attempt manifest key and every blob key for one stage run.
#[must_use]
pub(crate) fn stage_object_keys(
    stage_run_id: &StageRunId,
    lease_term: u64,
    hashes: &[String],
) -> Vec<String> {
    let mut keys = StageManifest::keys(stage_run_id, lease_term);
    keys.extend(hashes.iter().map(|hash| format!("stages/blobs/{hash}")));
    keys
}
