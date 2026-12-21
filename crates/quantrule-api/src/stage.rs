//! The diagnostic stage execution contract.
//!
//! A stage run executes one engine — model, strategy, or portfolio — outside the
//! coupled run. It is content-addressed, profile-scoped, and diagnostic: it has
//! no canonical run digest, it is never a baseline, and it never enters the
//! evidence path. [`StageRunDetail::evidence`] and [`StageRunSummary::evidence`]
//! are always `false`, so a client cannot mistake a stage projection for a run.
//!
//! The contract carries references only. A stage input is one dataset digest or
//! one frozen artifact digest; a stage artifact is a bundle identity and its
//! file references. No reading series, candle, or decision row crosses here.

use serde::{Deserialize, Serialize};

use crate::action::ActionId;
use crate::digest::Digest;
use crate::run::ArtifactRef;

/// Which engine a stage run executes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageKind {
    /// The model engine over one dataset and configuration.
    Model,
    /// The strategy engine over one frozen model artifact and configuration.
    Strategy,
    /// The execution and portfolio engines over one frozen decisions artifact
    /// and configuration.
    Portfolio,
}

impl StageKind {
    /// The wire and storage token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Strategy => "strategy",
            Self::Portfolio => "portfolio",
        }
    }

    /// Parse a stored token.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "model" => Some(Self::Model),
            "strategy" => Some(Self::Strategy),
            "portfolio" => Some(Self::Portfolio),
            _ => None,
        }
    }
}

/// The lifecycle state of a stage run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StageState {
    /// Accepted and durable, not started.
    Queued,
    /// A worker holds the message.
    Running,
    /// The artifact set is complete and its identity is recorded.
    Succeeded,
    /// The stage failed, or the retry budget was exhausted.
    Failed,
    /// The operator cancelled before completion.
    Cancelled,
}

impl StageState {
    /// The wire and storage token.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }

    /// Parse a stored token.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "queued" => Some(Self::Queued),
            "running" => Some(Self::Running),
            "succeeded" => Some(Self::Succeeded),
            "failed" => Some(Self::Failed),
            "cancelled" => Some(Self::Cancelled),
            _ => None,
        }
    }

    /// Whether the state is terminal.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Succeeded | Self::Failed | Self::Cancelled)
    }

    /// Whether a cancel request is meaningful.
    #[must_use]
    pub fn is_cancellable(self) -> bool {
        matches!(self, Self::Queued | Self::Running)
    }
}

/// The content-derived identity of one stage run.
///
/// The digest is computed from the stage kind, its input, the configuration
/// hash, the model version, and the image digest. It lives in the `stage`
/// identity namespace and is never a canonical run digest.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct StageRunId(pub Digest);

impl StageRunId {
    /// The digest behind the id.
    #[must_use]
    pub fn digest(&self) -> &Digest {
        &self.0
    }
}

impl std::fmt::Display for StageRunId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

/// The one input a stage consumes.
///
/// The kind and its input are three disjoint cases: a model stage reads a
/// dataset, a strategy stage reads a frozen model artifact, and a portfolio
/// stage reads a frozen decisions artifact. No stage reads two inputs, so the
/// variant is the whole input contract.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StageInput {
    /// The dataset the model stage consumes.
    DataVersion {
        /// The content-addressed dataset identity.
        data_version: Digest,
    },
    /// The frozen model artifact the strategy stage consumes.
    ModelArtifact {
        /// The model bundle manifest digest.
        model_artifact_id: Digest,
    },
    /// Two or more frozen model artifacts a strategy stage consumes together.
    ModelArtifacts {
        /// Canonical digest over the ordered model artifact identities.
        selection_digest: Digest,
        /// The required model artifact identities, sorted and unique.
        model_artifact_ids: Vec<Digest>,
    },
    /// The frozen decisions artifact the portfolio stage consumes.
    DecisionsArtifact {
        /// The decisions bundle digest.
        decisions_artifact_id: Digest,
    },
}

/// The schema token of a model-selection manifest.
pub const MODEL_SELECTION_MANIFEST_SCHEMA: &str = "quantrule.model-selection/v1";

/// One selected model in a model-selection manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelSelectionEntry {
    /// Exact selected model identity, such as `model:trend@2026-12-17`.
    pub model_id: String,
    /// Model identity recorded by the upstream model stage.
    pub model_version: String,
    /// Content-addressed upstream model artifact.
    pub model_artifact_id: Digest,
    /// Exact model baseline reference declared for the selection, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline_ref: Option<String>,
}

/// A reference-only manifest of the models a strategy stage consumed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelSelectionManifest {
    /// Schema token.
    pub schema: String,
    /// Dataset the selected artifacts consumed.
    pub data_version: Digest,
    /// Configuration that declared the selection.
    pub config_id: String,
    /// Canonical configuration hash.
    pub config_hash: Digest,
    /// Canonical digest over the selected model artifact identities.
    pub selection_digest: Digest,
    /// Selected models in deterministic order.
    pub models: Vec<ModelSelectionEntry>,
    /// Always false; a stage selection is diagnostic.
    pub evidence: bool,
}

impl ModelSelectionManifest {
    /// Build a manifest after validating the selected order and digest.
    ///
    /// # Errors
    ///
    /// Returns a message when the selection is empty, unsorted, duplicated, or
    /// disagrees with its selection digest.
    pub fn new(
        data_version: Digest,
        config_id: String,
        config_hash: Digest,
        selection_digest: Digest,
        mut models: Vec<ModelSelectionEntry>,
    ) -> Result<Self, String> {
        if models.len() < 2 {
            return Err("a model-selection manifest names at least two models".to_owned());
        }
        models.sort_by(|left, right| left.model_id.cmp(&right.model_id));
        if models
            .windows(2)
            .any(|pair| pair[0].model_id == pair[1].model_id)
        {
            return Err("a model-selection manifest repeats a model identity".to_owned());
        }
        let ids: Vec<Digest> = models
            .iter()
            .map(|entry| entry.model_artifact_id.clone())
            .collect();
        let expected = StageInput::model_artifacts(ids).map_err(|error| error.to_string())?;
        if expected.digest() != &selection_digest {
            return Err("the selection digest does not match the model artifacts".to_owned());
        }
        Ok(Self {
            schema: MODEL_SELECTION_MANIFEST_SCHEMA.to_owned(),
            data_version,
            config_id,
            config_hash,
            selection_digest,
            models,
            evidence: false,
        })
    }

    /// Whether the manifest is internally consistent.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        if self.schema != MODEL_SELECTION_MANIFEST_SCHEMA
            || self.evidence
            || self.models.len() < 2
            || self
                .models
                .windows(2)
                .any(|pair| pair[0].model_id >= pair[1].model_id)
        {
            return false;
        }
        let ids: Vec<Digest> = self
            .models
            .iter()
            .map(|entry| entry.model_artifact_id.clone())
            .collect();
        StageInput::model_artifacts(ids).is_ok_and(|input| input.digest() == &self.selection_digest)
    }
}

impl StageInput {
    /// Build a canonical multi-model input, sorting and deduplicating artifacts.
    ///
    /// # Errors
    ///
    /// Returns a message when no model artifact is named.
    pub fn model_artifacts(mut model_artifact_ids: Vec<Digest>) -> Result<Self, String> {
        if model_artifact_ids.is_empty() {
            return Err("a model selection needs at least one model artifact".to_owned());
        }
        model_artifact_ids.sort();
        model_artifact_ids.dedup();
        let mut bytes = b"quantrule.stage-model-selection/v1\n".to_vec();
        for digest in &model_artifact_ids {
            bytes.extend_from_slice(digest.as_hex().as_bytes());
            bytes.push(b'\n');
        }
        Ok(Self::ModelArtifacts {
            selection_digest: Digest::sha256(&bytes),
            model_artifact_ids,
        })
    }

    /// Whether a multi-model input carries a canonical sorted unique list and
    /// the digest derived from it.
    #[must_use]
    pub fn is_consistent(&self) -> bool {
        match self {
            Self::ModelArtifacts {
                selection_digest,
                model_artifact_ids,
            } => {
                !model_artifact_ids.is_empty()
                    && model_artifact_ids.windows(2).all(|pair| pair[0] < pair[1])
                    && Self::model_artifacts(model_artifact_ids.clone())
                        .is_ok_and(|input| input.digest() == selection_digest)
            }
            Self::DataVersion { .. }
            | Self::ModelArtifact { .. }
            | Self::DecisionsArtifact { .. } => true,
        }
    }

    /// The wire and storage token of the input kind.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Self::DataVersion { .. } => "data_version",
            Self::ModelArtifact { .. } => "model_artifact",
            Self::ModelArtifacts { .. } => "model_artifacts",
            Self::DecisionsArtifact { .. } => "decisions_artifact",
        }
    }

    /// The digest the input names.
    #[must_use]
    pub fn digest(&self) -> &Digest {
        match self {
            Self::DataVersion { data_version } => data_version,
            Self::ModelArtifact { model_artifact_id } => model_artifact_id,
            Self::ModelArtifacts {
                selection_digest, ..
            } => selection_digest,
            Self::DecisionsArtifact {
                decisions_artifact_id,
            } => decisions_artifact_id,
        }
    }

    /// The dataset identity, when this is a model-stage input.
    #[must_use]
    pub fn data_version(&self) -> Option<&Digest> {
        match self {
            Self::DataVersion { data_version } => Some(data_version),
            Self::ModelArtifact { .. }
            | Self::ModelArtifacts { .. }
            | Self::DecisionsArtifact { .. } => None,
        }
    }

    /// The single model artifact identity, when this is a one-model strategy
    /// stage input.
    #[must_use]
    pub fn model_artifact_id(&self) -> Option<&Digest> {
        match self {
            Self::ModelArtifact { model_artifact_id } => Some(model_artifact_id),
            Self::DataVersion { .. }
            | Self::ModelArtifacts { .. }
            | Self::DecisionsArtifact { .. } => None,
        }
    }

    /// The ordered model artifact identities a strategy stage consumes.
    #[must_use]
    pub fn model_artifact_ids(&self) -> Option<Vec<Digest>> {
        match self {
            Self::ModelArtifact { model_artifact_id } => Some(vec![model_artifact_id.clone()]),
            Self::ModelArtifacts {
                model_artifact_ids, ..
            } => Some(model_artifact_ids.clone()),
            Self::DataVersion { .. } | Self::DecisionsArtifact { .. } => None,
        }
    }

    /// The decisions artifact identity, when this is a portfolio-stage input.
    #[must_use]
    pub fn decisions_artifact_id(&self) -> Option<&Digest> {
        match self {
            Self::DecisionsArtifact {
                decisions_artifact_id,
            } => Some(decisions_artifact_id),
            Self::DataVersion { .. } | Self::ModelArtifact { .. } | Self::ModelArtifacts { .. } => {
                None
            }
        }
    }

    /// Whether this input belongs to a stage of `kind`.
    #[must_use]
    pub fn matches(&self, kind: StageKind) -> bool {
        matches!(
            (kind, self),
            (StageKind::Model, Self::DataVersion { .. })
                | (StageKind::Strategy, Self::ModelArtifact { .. })
                | (StageKind::Strategy, Self::ModelArtifacts { .. })
                | (StageKind::Portfolio, Self::DecisionsArtifact { .. })
        )
    }
}

/// A request to run one stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageRunRequest {
    /// Which engine executes.
    pub kind: StageKind,
    /// The configuration to apply.
    pub config_id: String,
    /// The single input the stage consumes.
    pub input: StageInput,
}

impl StageRunRequest {
    /// Whether the input belongs to the requested stage kind.
    #[must_use]
    pub fn is_consistent(&self) -> bool {
        self.input.matches(self.kind) && self.input.is_consistent()
    }
}

/// What produced a stage run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageProvenance {
    /// The dataset the stage ultimately reads.
    ///
    /// A model stage names its own input. A strategy or portfolio stage names
    /// the dataset the frozen upstream artifact records.
    pub data_version: Digest,
    /// The canonical configuration hash.
    pub config_hash: Digest,
    /// The model identity from the run configuration, such as `model:price-core@2026-12-12`.
    pub model_version: String,
    /// The image digest that executed the stage.
    pub image_digest: Digest,
}

/// Why an artifact set is not a valid stage bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageArtifactError {
    /// The bundle carries no files.
    Empty,
    /// A file has an empty name.
    EmptyName,
    /// Two files share a name.
    DuplicateName(String),
}

impl std::fmt::Display for StageArtifactError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => formatter.write_str("a stage artifact has no files"),
            Self::EmptyName => formatter.write_str("a stage artifact file name is empty"),
            Self::DuplicateName(name) => {
                write!(formatter, "the stage artifact names {name:?} twice")
            }
        }
    }
}

impl std::error::Error for StageArtifactError {}

/// A content-addressed stage artifact bundle.
///
/// The identity is computed over the sorted `(name, sha256)` entries, so the
/// same files always name one bundle. It is a stage bundle digest, not the
/// canonical digest of a run; a stage artifact is never evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageArtifact {
    /// The digest of the complete file set.
    pub artifact_id: Digest,
    /// The files, sorted by name.
    pub files: Vec<ArtifactRef>,
}

impl StageArtifact {
    /// Build an artifact bundle, sorting its files and computing the id.
    ///
    /// # Errors
    ///
    /// Returns [`StageArtifactError`] when the bundle is empty, a name is
    /// empty, or two files share a name.
    pub fn from_files(mut files: Vec<ArtifactRef>) -> Result<Self, StageArtifactError> {
        if files.is_empty() {
            return Err(StageArtifactError::Empty);
        }
        if files.iter().any(|file| file.name.is_empty()) {
            return Err(StageArtifactError::EmptyName);
        }
        files.sort_by(|left, right| left.name.cmp(&right.name));
        if let Some(pair) = files.windows(2).find(|pair| pair[0].name == pair[1].name) {
            return Err(StageArtifactError::DuplicateName(pair[0].name.clone()));
        }
        let artifact_id = Self::digest(&files);
        Ok(Self { artifact_id, files })
    }

    /// The bundle digest over a file set.
    ///
    /// Every file is included; a stage bundle has no excluded provenance file,
    /// because it never claims to be the canonical digest of a run. The order
    /// of `files` cannot change the result.
    #[must_use]
    pub fn digest(files: &[ArtifactRef]) -> Digest {
        let entries: Vec<(String, Digest)> = files
            .iter()
            .map(|file| (file.name.clone(), file.sha256.clone()))
            .collect();
        Digest::canonical(&entries)
    }

    /// Whether the files are sorted, unique, non-empty, and match the id.
    #[must_use]
    pub fn is_consistent(&self) -> bool {
        !self.files.is_empty()
            && self.files.iter().all(|file| !file.name.is_empty())
            && self
                .files
                .windows(2)
                .all(|pair| pair[0].name < pair[1].name)
            && self.artifact_id == Self::digest(&self.files)
    }
}

/// The response to a stage submission.
///
/// A first submission returns `created: true`; an identical resubmission returns
/// the existing stage with `created: false`. The response is never a run: it
/// carries no canonical digest and no `run_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageSubmitResponse {
    /// The content-derived stage run id.
    pub stage_run_id: StageRunId,
    /// Its state at submission time.
    pub state: StageState,
    /// Whether this request created the stage.
    pub created: bool,
}

/// A stage run in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageRunSummary {
    /// The stage run id.
    pub stage_run_id: StageRunId,
    /// Which engine executed.
    pub kind: StageKind,
    /// Its state.
    pub state: StageState,
    /// The configuration applied.
    pub config_id: String,
    /// Server-assigned submission time, RFC 3339 UTC.
    pub submitted_at: String,
    /// The artifact identity once the stage succeeded.
    pub artifact_id: Option<Digest>,
    /// Whether a run or signal cites the stage artifact.
    pub cited: bool,
    /// Always `false`; a stage run is diagnostic and never evidence.
    pub evidence: bool,
}

/// A stage run in detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageRunDetail {
    /// The stage run id.
    pub stage_run_id: StageRunId,
    /// Which engine executed.
    pub kind: StageKind,
    /// Its state.
    pub state: StageState,
    /// The single principal that submitted it.
    pub owner: String,
    /// The configuration applied.
    pub config_id: String,
    /// The single input the stage consumed.
    pub input: StageInput,
    /// What produced the stage run.
    pub provenance: StageProvenance,
    /// The artifact bundle, once the stage succeeded.
    pub artifact: Option<StageArtifact>,
    /// Server-assigned submission time, RFC 3339 UTC.
    pub submitted_at: String,
    /// The failure, when the state is `failed`.
    pub error: Option<String>,
    /// The number of deliveries claimed.
    pub attempts: u32,
    /// Whether a run or signal cites the stage artifact.
    pub cited: bool,
    /// Always `false`; a stage run is diagnostic and never evidence.
    pub evidence: bool,
}

/// A stage summary with the actions its state allows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageRunSummaryView {
    /// The summary fields at the top level.
    #[serde(flatten)]
    pub stage: StageRunSummary,
    /// Actions this record currently allows.
    #[serde(default)]
    pub allowed_actions: Vec<ActionId>,
}

/// A stage detail with the actions its state allows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageRunDetailView {
    /// The detail fields at the top level.
    #[serde(flatten)]
    pub stage: StageRunDetail,
    /// Actions this record currently allows.
    #[serde(default)]
    pub allowed_actions: Vec<ActionId>,
}

#[cfg(test)]
#[path = "stage_tests.rs"]
mod tests;
