//! The `quantrule.internal/v1` stage contract.
//!
//! A stage run is a diagnostic unit: one engine, one input reference, one
//! content-addressed artifact bundle. The manifest is the atomic publish point
//! for that bundle and carries `evidence: false`; the record is the durable
//! lifecycle row. Neither type is a run: a stage has no canonical digest and no
//! `run_id`, and the evidence service keeps its rows in a separate schema.
//!
//! Defining the record and the manifest once keeps the worker that writes them
//! and the evidence service that stores them from drifting.

use quantrule_api::{
    ArtifactRef, Digest, StageArtifact, StageInput, StageKind, StageProvenance, StageRunDetail,
    StageRunId, StageRunSummary, StageState,
};
use serde::{Deserialize, Serialize};

/// How long a claimed stage's lease stays valid without a heartbeat.
pub const STAGE_LEASE_TTL_SECONDS: u64 = 60;

/// How often a stage worker renews its lease while it executes.
pub const STAGE_LEASE_RENEW_SECONDS: u64 = 20;

/// The stage manifest schema version.
pub const STAGE_MANIFEST_SCHEMA: &str = "quantrule.stage-manifest/v1";

/// Derive a stage run id from the stage identity inputs.
///
/// The fields are newline-delimited and tagged with the identity version, so a
/// field boundary cannot be forged by concatenation. The id lives in the stage
/// namespace and is never a canonical run digest. Evidence derives the same
/// value; a worker and a test derive it from this one contract.
#[must_use]
pub fn derive_stage_run_id(
    kind: StageKind,
    input: &StageInput,
    config_hash: &Digest,
    model_version: &str,
    image_digest: &Digest,
) -> StageRunId {
    let mut bytes = b"quantrule.stage-run/v1\n".to_vec();
    for part in [
        kind.as_str().to_owned(),
        input.label().to_owned(),
        input.digest().to_string(),
        config_hash.to_string(),
        model_version.to_owned(),
        image_digest.to_string(),
    ] {
        bytes.extend_from_slice(part.as_bytes());
        bytes.push(b'\n');
    }
    StageRunId(Digest::sha256(&bytes))
}

/// A new stage submission.
///
/// [`NewStageRun::new`] derives the id from the same identity the store and the
/// manifest verify. A hand-built value can be checked with
/// [`NewStageRun::has_derived_id`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewStageRun {
    /// The content-derived stage id.
    pub stage_run_id: StageRunId,
    /// Which engine executes.
    pub kind: StageKind,
    /// The configuration to apply.
    pub config_id: String,
    /// The single input the stage consumes.
    pub input: StageInput,
    /// What produced the stage run.
    pub provenance: StageProvenance,
    /// The first submitter.
    pub owner: String,
    /// The submission time, RFC 3339 UTC.
    pub submitted_at: String,
}

impl NewStageRun {
    /// Build a submission and derive its content-addressed id.
    #[must_use]
    pub fn new(
        kind: StageKind,
        config_id: String,
        input: StageInput,
        provenance: StageProvenance,
        owner: String,
        submitted_at: String,
    ) -> Self {
        let stage_run_id = derive_stage_run_id(
            kind,
            &input,
            &provenance.config_hash,
            &provenance.model_version,
            &provenance.image_digest,
        );
        Self {
            stage_run_id,
            kind,
            config_id,
            input,
            provenance,
            owner,
            submitted_at,
        }
    }

    /// Whether the stored id equals the id its identity inputs derive.
    #[must_use]
    pub fn has_derived_id(&self) -> bool {
        self.stage_run_id
            == derive_stage_run_id(
                self.kind,
                &self.input,
                &self.provenance.config_hash,
                &self.provenance.model_version,
                &self.provenance.image_digest,
            )
    }
}

/// One stored stage run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageRecord {
    /// The stage run id.
    pub stage_run_id: StageRunId,
    /// Which engine executed.
    pub kind: StageKind,
    /// Its state.
    pub state: StageState,
    /// The first submitter.
    pub owner: String,
    /// The configuration applied.
    pub config_id: String,
    /// The single input the stage consumed.
    pub input: StageInput,
    /// What produced the stage run.
    pub provenance: StageProvenance,
    /// The artifact bundle, once the stage succeeded.
    pub artifact: Option<StageArtifact>,
    /// The submission time.
    pub submitted_at: String,
    /// The failure, when the stage failed.
    pub error: Option<String>,
    /// The number of deliveries claimed.
    pub attempts: u32,
    /// The monotonic lease term of the current attempt.
    ///
    /// A completion or failure must carry this term; a stale worker whose lease
    /// expired and was reclaimed cannot write the new attempt's artifact.
    pub lease_term: u64,
}

impl StageRecord {
    /// A queued record with no artifact.
    #[must_use]
    pub fn queued(run: &NewStageRun) -> Self {
        Self {
            stage_run_id: run.stage_run_id.clone(),
            kind: run.kind,
            state: StageState::Queued,
            owner: run.owner.clone(),
            config_id: run.config_id.clone(),
            input: run.input.clone(),
            provenance: run.provenance.clone(),
            artifact: None,
            submitted_at: run.submitted_at.clone(),
            error: None,
            attempts: 0,
            lease_term: 0,
        }
    }

    /// The list projection.
    #[must_use]
    pub fn summary(&self) -> StageRunSummary {
        StageRunSummary {
            stage_run_id: self.stage_run_id.clone(),
            kind: self.kind,
            state: self.state,
            config_id: self.config_id.clone(),
            submitted_at: self.submitted_at.clone(),
            artifact_id: self
                .artifact
                .as_ref()
                .map(|artifact| artifact.artifact_id.clone()),
            cited: false,
            evidence: false,
        }
    }

    /// The detail projection.
    #[must_use]
    pub fn detail(&self) -> StageRunDetail {
        StageRunDetail {
            stage_run_id: self.stage_run_id.clone(),
            kind: self.kind,
            state: self.state,
            owner: self.owner.clone(),
            config_id: self.config_id.clone(),
            input: self.input.clone(),
            provenance: self.provenance.clone(),
            artifact: self.artifact.clone(),
            submitted_at: self.submitted_at.clone(),
            error: self.error.clone(),
            attempts: self.attempts,
            cited: false,
            evidence: false,
        }
    }

    /// Whether the stored id equals the id its identity inputs derive.
    #[must_use]
    pub fn has_derived_id(&self) -> bool {
        self.stage_run_id
            == derive_stage_run_id(
                self.kind,
                &self.input,
                &self.provenance.config_hash,
                &self.provenance.model_version,
                &self.provenance.image_digest,
            )
    }
}

/// A worker's request to take one delivery.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageClaim {
    /// The stage run the message names.
    pub stage_run_id: StageRunId,
    /// Whether the broker says this delivery was redelivered.
    ///
    /// The lease is the claim right; this flag is recorded for the worker log
    /// and compatibility, and it can never steal a live lease.
    pub redelivered: bool,
    /// The worker identity recorded in the stage lease.
    pub holder: String,
    /// The worker's own previous term when it retries the same delivery.
    #[serde(default)]
    pub continuation: Option<u64>,
}

/// A worker's lease renewal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageHeartbeat {
    /// The stage run the lease belongs to.
    pub stage_run_id: StageRunId,
    /// The worker identity that holds the lease.
    pub holder: String,
    /// The lease term being renewed.
    pub term: u64,
}

/// What a stage heartbeat did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageHeartbeatOutcome {
    /// The lease is renewed and the stage is still running.
    Renewed(Box<StageRecord>),
    /// The term or holder no longer owns the lease.
    Stale,
    /// The stage does not exist.
    Missing,
}

/// What a stage claim did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageClaimOutcome {
    /// The worker may execute the stage.
    Claimed(StageRecord),
    /// Another worker still holds the delivery.
    Running(StageRecord),
    /// The stage already reached a terminal state.
    Terminal(StageRecord),
    /// The retry budget is spent.
    Exhausted(StageRecord),
    /// The stage does not exist.
    Missing,
}

/// A worker's completion payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageComputed {
    /// The stage that produced the artifact.
    pub stage_run_id: StageRunId,
    /// The lease term the worker was granted.
    pub lease_term: u64,
    /// The content-addressed artifact bundle.
    pub artifact: StageArtifact,
}

/// A worker's failure payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageFailed {
    /// The stage that failed.
    pub stage_run_id: StageRunId,
    /// The lease term the worker was granted.
    pub lease_term: u64,
    /// The failure, as recorded on the stage row.
    pub error: String,
}

/// What a stage cancellation did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageCancelOutcome {
    /// The stage moved to `cancelled`.
    Cancelled(StageRecord),
    /// The stage was already terminal.
    Conflict(StageRecord),
    /// This profile does not see the stage.
    Missing,
}

/// Why a stage manifest could not be built or decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageManifestError(pub String);

impl std::fmt::Display for StageManifestError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for StageManifestError {}

/// The complete artifact set of one stage run.
///
/// The manifest is immutable and always diagnostic. Its digest is computed
/// over every file it names; it is never compared with, or promoted to, the
/// canonical digest of a coupled run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageManifest {
    /// The schema token.
    pub schema: String,
    /// The stage run it belongs to.
    pub stage_run_id: StageRunId,
    /// Which engine produced it.
    pub kind: StageKind,
    /// The dataset the stage ultimately reads.
    pub data_version: Digest,
    /// The configuration applied.
    pub config_id: String,
    /// The canonical configuration hash.
    pub config_hash: Digest,
    /// The model identity, such as `model:price-core@2026-12-12`. The registry
    /// version is a separate manifest field, not an identity.
    pub model_version: String,
    /// The image digest that executed the stage.
    pub image_digest: Digest,
    /// The single input the stage consumed.
    pub input: StageInput,
    /// The artifact entries, sorted by name.
    pub artifacts: Vec<ArtifactRef>,
    /// Always `false`; a stage artifact is diagnostic and never evidence.
    pub evidence: bool,
}

impl StageManifest {
    /// Build a manifest for one stage run.
    ///
    /// # Errors
    ///
    /// Returns [`StageManifestError`] when the input does not belong to the
    /// kind, the id is not the one the identity derives, or the artifact set is
    /// empty, duplicated, or has a blank name.
    pub fn new(
        stage_run_id: StageRunId,
        kind: StageKind,
        config_id: String,
        provenance: &StageProvenance,
        input: StageInput,
        artifacts: Vec<ArtifactRef>,
    ) -> Result<Self, StageManifestError> {
        if !input.is_consistent() {
            return Err(StageManifestError(
                "the stage input is not canonical".to_owned(),
            ));
        }
        if !input.matches(kind) {
            return Err(StageManifestError(format!(
                "a {} stage cannot consume a {} input",
                kind.as_str(),
                input.label()
            )));
        }
        if kind == StageKind::Model && provenance.data_version != *input.digest() {
            return Err(StageManifestError(
                "a model manifest must record the dataset it consumes".to_owned(),
            ));
        }
        let derived = derive_stage_run_id(
            kind,
            &input,
            &provenance.config_hash,
            &provenance.model_version,
            &provenance.image_digest,
        );
        if stage_run_id != derived {
            return Err(StageManifestError(
                "the stage run id is not the one its identity derives".to_owned(),
            ));
        }
        let artifact = StageArtifact::from_files(artifacts)
            .map_err(|error| StageManifestError(error.to_string()))?;
        Ok(Self {
            schema: STAGE_MANIFEST_SCHEMA.to_owned(),
            stage_run_id,
            kind,
            data_version: provenance.data_version.clone(),
            config_id,
            config_hash: provenance.config_hash.clone(),
            model_version: provenance.model_version.clone(),
            image_digest: provenance.image_digest.clone(),
            input,
            artifacts: artifact.files,
            evidence: false,
        })
    }

    /// Build the manifest for a succeeded stage record.
    ///
    /// # Errors
    ///
    /// Returns [`StageManifestError`] when the record is not succeeded, carries
    /// no artifact, or its bundle is inconsistent.
    pub fn from_record(record: &StageRecord) -> Result<Self, StageManifestError> {
        if record.state != StageState::Succeeded {
            return Err(StageManifestError(format!(
                "stage {} is {}, not succeeded",
                record.stage_run_id,
                record.state.as_str()
            )));
        }
        let artifact = record
            .artifact
            .as_ref()
            .ok_or_else(|| StageManifestError("a succeeded stage has no artifact".to_owned()))?;
        if !artifact.is_consistent() {
            return Err(StageManifestError(
                "the stage artifact id does not match its files".to_owned(),
            ));
        }
        Self::new(
            record.stage_run_id.clone(),
            record.kind,
            record.config_id.clone(),
            &record.provenance,
            record.input.clone(),
            artifact.files.clone(),
        )
    }

    /// Decode and validate a manifest.
    ///
    /// # Errors
    ///
    /// Returns [`StageManifestError`] when the bytes are not JSON, the schema is
    /// not the current one, `evidence` is not `false`, the input and kind
    /// disagree, the run id is not the derived one, or the entries are empty,
    /// duplicated, or not sorted by name.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, StageManifestError> {
        let manifest: Self = serde_json::from_slice(bytes)
            .map_err(|error| StageManifestError(format!("the manifest is not JSON: {error}")))?;
        if manifest.schema != STAGE_MANIFEST_SCHEMA {
            return Err(StageManifestError(format!(
                "the manifest schema is {}, not {STAGE_MANIFEST_SCHEMA}",
                manifest.schema
            )));
        }
        if manifest.evidence {
            return Err(StageManifestError(
                "a stage manifest is never evidence".to_owned(),
            ));
        }
        if !manifest.input.is_consistent() {
            return Err(StageManifestError(
                "the stage input is not canonical".to_owned(),
            ));
        }
        if !manifest.input.matches(manifest.kind) {
            return Err(StageManifestError(format!(
                "a {} stage cannot consume a {} input",
                manifest.kind.as_str(),
                manifest.input.label()
            )));
        }
        if manifest.kind == StageKind::Model && manifest.data_version != *manifest.input.digest() {
            return Err(StageManifestError(
                "a model manifest must record the dataset it consumes".to_owned(),
            ));
        }
        let derived = derive_stage_run_id(
            manifest.kind,
            &manifest.input,
            &manifest.config_hash,
            &manifest.model_version,
            &manifest.image_digest,
        );
        if manifest.stage_run_id != derived {
            return Err(StageManifestError(
                "the stage run id is not the one its identity derives".to_owned(),
            ));
        }
        let artifact = StageArtifact::from_files(manifest.artifacts.clone())
            .map_err(|error| StageManifestError(error.to_string()))?;
        if artifact.files != manifest.artifacts {
            return Err(StageManifestError(
                "the manifest entries are not sorted by name".to_owned(),
            ));
        }
        Ok(manifest)
    }

    /// Encode the manifest deterministically.
    ///
    /// # Errors
    ///
    /// Returns [`StageManifestError`] when serialization fails.
    pub fn to_bytes(&self) -> Result<Vec<u8>, StageManifestError> {
        serde_json::to_vec(self).map_err(|error| StageManifestError(error.to_string()))
    }

    /// The legacy object key of the manifest for a stage run.
    ///
    /// A stage computed before the key was term-scoped still has this key, so
    /// readers use it as the compatibility fallback. New attempts write only
    /// [`StageManifest::term_key`].
    #[must_use]
    pub fn key(stage_run_id: &StageRunId) -> String {
        format!("stages/{stage_run_id}/manifest.json")
    }

    /// The object key of one attempt's manifest.
    ///
    /// A worker writes only its own lease term's key. The verifier reads the
    /// term recorded on the stage row, so a stale attempt cannot replace or
    /// remove the live attempt's manifest.
    #[must_use]
    pub fn term_key(stage_run_id: &StageRunId, term: u64) -> String {
        format!("stages/{stage_run_id}/manifest-{term}.json")
    }

    /// Every manifest key one stage run may have written.
    ///
    /// The legacy shared key is included for a stage computed before term
    /// scoping. Terms count from one, so term zero names nothing.
    #[must_use]
    pub fn keys(stage_run_id: &StageRunId, lease_term: u64) -> Vec<String> {
        let mut keys = vec![Self::key(stage_run_id)];
        keys.extend((1..=lease_term).map(|term| Self::term_key(stage_run_id, term)));
        keys
    }

    /// The object key of one content-addressed stage blob.
    ///
    /// The blob namespace is disjoint from a run's `evidence/artifacts/{sha256}`
    /// key, so stage retention can delete a stage blob without ever reaching a
    /// run artifact. Identical stage bytes share one blob.
    #[must_use]
    pub fn blob_key(sha256: &Digest) -> String {
        format!("stages/blobs/{}", sha256.as_hex())
    }

    /// The bundle digest recomputed from the entries.
    ///
    /// This is the `model_artifact_id`, `decisions_artifact_id`, or
    /// `portfolio_artifact_id` the Engine Execution workflow names for the
    /// stage's output.
    #[must_use]
    pub fn computed_digest(&self) -> Digest {
        StageArtifact::digest(&self.artifacts)
    }
}

#[cfg(test)]
mod tests;
