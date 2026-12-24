//! Shared fixtures for the stage-store conformance suite.
//!
//! The helpers build a unique profile, stage submission, and artifact per test
//! invocation. The `SWEEP` gate serializes the Postgres sweep tests, which share
//! the process-global object-deletion table.

use std::sync::atomic::{AtomicU64, Ordering};

use quantrule_api::{
    ArtifactRef, Digest, ProfileId, StageArtifact, StageInput, StageKind, StageProvenance,
};
use quantrule_evidence_service::stage::NewStageRun;

/// The sweep tests share the global object-deletion table; serialize them so
/// one test cannot sweep the other's pending event.
pub(crate) static SWEEP: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// A value unique to one invocation within this process.
pub(crate) fn token() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!(
        "{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

pub(crate) fn profile(name: &str, token: &str) -> ProfileId {
    ProfileId::parse(&format!("stage-{name}-{token}")).expect("a conformance profile id")
}

pub(crate) fn digest(seed: String) -> Digest {
    Digest::sha256(seed.as_bytes())
}

pub(crate) fn new_run(token: &str, name: &str, kind: StageKind, submitted_at: &str) -> NewStageRun {
    let data_version = digest(format!("data-{token}-{name}"));
    let provenance = StageProvenance {
        data_version: data_version.clone(),
        config_hash: digest(format!("config-{token}-{name}")),
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: digest(format!("image-{token}-{name}")),
    };
    let input = match kind {
        StageKind::Model => StageInput::DataVersion { data_version },
        StageKind::Strategy => StageInput::ModelArtifact {
            model_artifact_id: digest(format!("model-{token}-{name}")),
        },
        StageKind::Portfolio => StageInput::DecisionsArtifact {
            decisions_artifact_id: digest(format!("decisions-{token}-{name}")),
        },
    };
    NewStageRun::new(
        kind,
        "cfg_conformance".to_owned(),
        input,
        provenance,
        "conformance".to_owned(),
        submitted_at.to_owned(),
    )
}

/// Set the stage owner to the profile that submits it first.
pub(crate) fn owned(mut run: NewStageRun, owner: &ProfileId) -> NewStageRun {
    run.owner = owner.as_str().to_owned();
    run
}

pub(crate) fn artifacts() -> StageArtifact {
    StageArtifact::from_files(vec![
        ArtifactRef {
            name: "summary.txt".to_owned(),
            bytes: 12,
            sha256: Digest::sha256(b"conformance-summary"),
        },
        ArtifactRef {
            name: "decisions.ndjson".to_owned(),
            bytes: 32,
            sha256: Digest::sha256(b"conformance-decisions"),
        },
    ])
    .expect("the conformance artifact")
}
