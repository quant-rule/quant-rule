//! Object keys owned by one stage run.
//!
//! The erase tombstone records every key so a retry can remove the manifest and
//! every blob without re-reading the artifact table.

/// The manifest key and every blob key for one stage run.
#[must_use]
pub(crate) fn stage_object_keys(stage_run_id: &str, hashes: &[String]) -> Vec<String> {
    let mut keys = Vec::with_capacity(hashes.len() + 1);
    keys.push(format!("stages/{stage_run_id}/manifest.json"));
    keys.extend(hashes.iter().map(|hash| format!("stages/blobs/{hash}")));
    keys
}
