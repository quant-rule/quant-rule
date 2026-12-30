//! Artifact-reference and artifact-hash helpers for the in-memory stage store.
//!
//! The helpers read and mutate the shared state behind the same lock held by
//! the `StageStore` caller; they own no lock and perform no I/O.

use quantrule_api::{Digest, ProfileId};

use crate::stage::store::{StageArtifactReferenceKind, StageRecord};

use super::MemoryState;

pub(super) fn artifact_hash_referenced(state: &MemoryState, sha256: &Digest) -> bool {
    state.runs.values().any(|record| {
        record
            .artifact
            .as_ref()
            .is_some_and(|artifact| artifact.files.iter().any(|file| file.sha256 == *sha256))
    })
}

pub(super) fn artifact_cited(state: &MemoryState, record: &StageRecord) -> bool {
    record.artifact.as_ref().is_some_and(|artifact| {
        state
            .artifact_references
            .keys()
            .any(|(_, artifact_id, _)| artifact_id == &artifact.artifact_id.to_string())
    })
}

pub(super) fn artifact_id_cited(state: &MemoryState, artifact_id: &Digest) -> bool {
    state
        .artifact_references
        .keys()
        .any(|(_, stored, _)| stored == &artifact_id.to_string())
}

pub(super) fn artifact_reference_count(
    state: &MemoryState,
    profile: &str,
    artifact_id: &Digest,
) -> u64 {
    let artifact_id = artifact_id.to_string();
    state
        .artifact_references
        .keys()
        .filter(|(owner, id, _)| owner == profile && id == &artifact_id)
        .count() as u64
}

pub(super) fn add_artifact_reference(
    state: &mut MemoryState,
    profile: &ProfileId,
    artifact_id: &Digest,
    reference_id: String,
    kind: StageArtifactReferenceKind,
) -> u64 {
    let owns_artifact = state.submissions.keys().any(|(owner, stage_run_id)| {
        owner == profile.as_str()
            && state
                .runs
                .get(stage_run_id)
                .and_then(|record| record.artifact.as_ref())
                .is_some_and(|artifact| &artifact.artifact_id == artifact_id)
    });
    if !owns_artifact {
        return 0;
    }
    let key = (
        profile.as_str().to_owned(),
        artifact_id.to_string(),
        reference_id,
    );
    state.artifact_references.entry(key).or_insert(kind);
    artifact_reference_count(state, profile.as_str(), artifact_id)
}

pub(super) fn release_artifact_reference(
    state: &mut MemoryState,
    profile: &ProfileId,
    artifact_id: &Digest,
    reference_id: String,
) -> u64 {
    state.artifact_references.remove(&(
        profile.as_str().to_owned(),
        artifact_id.to_string(),
        reference_id,
    ));
    artifact_reference_count(state, profile.as_str(), artifact_id)
}

pub(super) fn artifact_hashes(record: &StageRecord) -> Vec<Digest> {
    let mut hashes = artifact_hashes_of(record);
    hashes.sort();
    hashes.dedup();
    hashes
}

pub(super) fn artifact_hashes_of(record: &StageRecord) -> Vec<Digest> {
    record
        .artifact
        .as_ref()
        .map(|artifact| {
            artifact
                .files
                .iter()
                .map(|file| file.sha256.clone())
                .collect()
        })
        .unwrap_or_default()
}
