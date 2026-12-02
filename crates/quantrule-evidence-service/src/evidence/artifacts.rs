//! Artifact verification and the canonical digest.

use std::sync::Arc;

use quantrule_api::{ArtifactRef, Digest};

use crate::evidence::EvidenceError;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_service_api::RunManifest;

/// Verify the run manifest and every artifact blob, and return the canonical
/// digest.
///
/// The manifest is the only publish point: a run with no manifest has no
/// artifact set, whatever blobs exist.
///
/// # Errors
///
/// Returns [`EvidenceError::MissingManifest`] or [`EvidenceError::Manifest`]
/// when the manifest is absent, malformed, or disagrees with the run record.
/// Returns [`EvidenceError::Missing`] or [`EvidenceError::Changed`] when a blob
/// cannot be trusted.
pub async fn verify(
    objects: &Arc<dyn ObjectStore>,
    run_id: &str,
    term: u64,
    artifacts: &[ArtifactRef],
) -> Result<Digest, EvidenceError> {
    let term_key = RunManifest::term_key(run_id, term);
    let bytes = match objects.get(&term_key).await {
        Ok(bytes) => bytes,
        Err(error) if error.is_missing() => {
            // A run computed before the term-scoped key still has the shared
            // key. The finalizer reads it as the documented compatibility
            // fallback.
            match objects.get(&RunManifest::key(run_id)).await {
                Ok(bytes) => bytes,
                Err(fallback) if fallback.is_missing() => {
                    return Err(EvidenceError::MissingManifest);
                }
                // A transient object-store failure is not a missing manifest.
                // Propagate it as a store error so the delivery retries and
                // the run stays Running.
                Err(fallback) => return Err(EvidenceError::Store(fallback.to_string())),
            }
        }
        Err(error) => return Err(EvidenceError::Store(error.to_string())),
    };
    let manifest =
        RunManifest::from_bytes(&bytes).map_err(|error| EvidenceError::Manifest(error.0))?;
    if manifest.run_id != run_id {
        return Err(EvidenceError::Manifest(format!(
            "the manifest belongs to run {}, not {run_id}",
            manifest.run_id
        )));
    }
    if !manifest.matches(artifacts) {
        return Err(EvidenceError::Manifest(
            "the manifest does not match the run record".to_owned(),
        ));
    }
    let digest = manifest.computed_digest();
    if digest != manifest.digest {
        return Err(EvidenceError::Manifest(
            "the manifest digest does not match its entries".to_owned(),
        ));
    }
    for artifact in &manifest.artifacts {
        let blob = match objects.get(&RunManifest::blob_key(&artifact.sha256)).await {
            Ok(blob) => blob,
            Err(error) if error.is_missing() => {
                return Err(EvidenceError::Missing(artifact.name.clone()));
            }
            Err(error) => return Err(EvidenceError::Store(error.to_string())),
        };
        if blob.len() as u64 != artifact.bytes || Digest::sha256(&blob) != artifact.sha256 {
            return Err(EvidenceError::Changed(artifact.name.clone()));
        }
    }
    Ok(digest)
}

/// The canonical digest over `results.json`, `*.csv`, and `*.ndjson`.
#[must_use]
pub fn digest(artifacts: &[ArtifactRef]) -> Digest {
    quantrule_service_api::canonical_digest(artifacts)
}
