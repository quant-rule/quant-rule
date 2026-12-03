//! Read the manifest of a succeeded upstream stage.
//!
//! A stage worker writes its manifest under its lease term. A stage computed
//! before the key was term-scoped still has the legacy shared key, so a reader
//! falls back to it only when the term key is missing. A transient store error
//! is never treated as a missing manifest.

use std::sync::Arc;

use quantrule_runtime::adapters::ObjectStore;
use quantrule_service_api::{StageManifest, StageRecord};

/// Why an upstream stage manifest could not be read.
pub(crate) enum ManifestRead {
    /// The term key and the legacy shared key are both absent.
    Missing,
    /// The manifest bytes are present but malformed.
    Invalid(String),
    /// The object store failed; the read is retryable.
    Store(String),
}

/// Read and decode the manifest of a succeeded stage.
pub(crate) async fn read_stage_manifest(
    objects: &Arc<dyn ObjectStore>,
    record: &StageRecord,
) -> Result<StageManifest, ManifestRead> {
    let term_key = StageManifest::term_key(&record.stage_run_id, record.lease_term);
    let bytes = match objects.get(&term_key).await {
        Ok(bytes) => bytes,
        Err(error) if error.is_missing() => {
            // A stage computed before the key was term-scoped still has the
            // legacy shared key. Only a missing term key falls back; a
            // transient failure must retry, not read another attempt's key.
            match objects.get(&StageManifest::key(&record.stage_run_id)).await {
                Ok(bytes) => bytes,
                Err(fallback) if fallback.is_missing() => return Err(ManifestRead::Missing),
                Err(fallback) => return Err(ManifestRead::Store(fallback.to_string())),
            }
        }
        Err(error) => return Err(ManifestRead::Store(error.to_string())),
    };
    StageManifest::from_bytes(&bytes).map_err(|error| ManifestRead::Invalid(error.to_string()))
}
