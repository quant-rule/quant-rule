//! One-shot backfill of signal-to-model-stage citations.
//!
//! Signals created before the citation was registered expose their model
//! artifact id in their canonical bytes. This operator path reads each signal
//! artifact, verifies its stored hash, and registers the citation idempotently.

use quantrule_api::{ArtifactKind, Digest, ProfileId};
use quantrule_app::signal::SignalArtifact;
use quantrule_service_api::StageArtifactReferenceKind;

use crate::error::{SignalServiceError, client_failure};
use crate::state::StrategyState;

/// Register the model-stage citation for every signal artifact of a profile.
///
/// # Errors
///
/// Returns [`SignalServiceError`] when the catalog or object store is missing,
/// a signal object does not match its recorded hash, the signal bytes cannot be
/// parsed, or the evidence service refuses the citation.
pub async fn backfill_signal_references(
    state: &StrategyState,
    profile: ProfileId,
) -> Result<usize, SignalServiceError> {
    let artifacts = state.artifacts.as_ref().ok_or_else(|| {
        SignalServiceError::Internal("no artifact registry is configured".to_owned())
    })?;
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| SignalServiceError::Internal("no object store is configured".to_owned()))?;
    let evidence = state.evidence.as_ref().ok_or_else(|| {
        SignalServiceError::Internal("no evidence reference registry is configured".to_owned())
    })?;
    let rows = artifacts
        .list(profile.clone(), ArtifactKind::Signal)
        .await
        .map_err(client_failure)?;
    let mut registered = 0;
    for row in rows {
        let bytes = objects
            .get(&row.object_key)
            .await
            .map_err(|error| SignalServiceError::Internal(error.to_string()))?;
        if Digest::sha256(&bytes) != row.sha256 {
            return Err(SignalServiceError::Internal(format!(
                "signal {} does not match its recorded hash",
                row.summary.artifact_id
            )));
        }
        let text = std::str::from_utf8(&bytes)
            .map_err(|_| SignalServiceError::Internal("a signal is not UTF-8".to_owned()))?;
        let signal = SignalArtifact::parse_json(text, "signal.json")?;
        evidence
            .add_stage_artifact_reference(
                profile.clone(),
                signal.model_artifact_id().clone(),
                format!("signal:{}", signal.id()),
                StageArtifactReferenceKind::Signal,
            )
            .await
            .map_err(client_failure)?;
        registered += 1;
    }
    Ok(registered)
}
