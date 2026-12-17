//! The strategy stage executor.
//!
//! A strategy stage reads one succeeded model stage's content-addressed bundle
//! and one strategy configuration. It materializes both into a private
//! directory, runs the existing application use case, and returns only the
//! decisions bundle (`decisions.ndjson`, `summary.txt`, `provenance.json`).
//!
//! The executor does not run execution, portfolio, or a backtest. It reads no
//! fill, cash, equity, or P&L, and it cannot consult execution feedback: the
//! standalone strategy simulates its own position in the application use case.
//! That is why a strategy stage is diagnostic and never evidence.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use quantrule_api::{
    Digest, ModelSelectionEntry, ModelSelectionManifest, ProfileId, StageInput, StageKind,
    StageState,
};
use quantrule_app::stages::strategy::{
    StrategyModelsRequest, StrategyRunError, StrategyRunRequest, run, run_models,
};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::client::{ClientError, DataClient, StageClient};
use quantrule_runtime::temp::{private_directory, private_file};
use quantrule_service_api::{StageManifest, StageRecord};

use crate::stage::executor::{StageExecutor, StageExecutorError, StageFile, StageOutput};
use crate::stage::manifest::{ManifestRead, read_stage_manifest};

/// The strategy stage executor.
pub struct StrategyStageExecutor {
    evidence: Arc<dyn StageClient>,
    data: Arc<dyn DataClient>,
    objects: Arc<dyn ObjectStore>,
}

impl StrategyStageExecutor {
    /// Build the executor over the evidence, data, and object-store seams.
    #[must_use]
    pub fn new(
        evidence: Arc<dyn StageClient>,
        data: Arc<dyn DataClient>,
        objects: Arc<dyn ObjectStore>,
    ) -> Self {
        Self {
            evidence,
            data,
            objects,
        }
    }
}

impl std::fmt::Debug for StrategyStageExecutor {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StrategyStageExecutor")
            .finish_non_exhaustive()
    }
}

impl StageExecutor for StrategyStageExecutor {
    fn execute(&self, record: &StageRecord) -> BoxFuture<Result<StageOutput, StageExecutorError>> {
        let evidence = Arc::clone(&self.evidence);
        let data = Arc::clone(&self.data);
        let objects = Arc::clone(&self.objects);
        let record = record.clone();
        Box::pin(async move { execute(&evidence, &data, &objects, &record).await })
    }
}

async fn execute(
    evidence: &Arc<dyn StageClient>,
    data: &Arc<dyn DataClient>,
    objects: &Arc<dyn ObjectStore>,
    record: &StageRecord,
) -> Result<StageOutput, StageExecutorError> {
    if record.kind != StageKind::Strategy {
        return Err(StageExecutorError(format!(
            "the strategy executor cannot run a {} stage",
            record.kind.as_str()
        )));
    }
    let artifact_ids = record.input.model_artifact_ids().ok_or_else(|| {
        StageExecutorError("a strategy stage needs a model artifact input".to_owned())
    })?;
    let multi = matches!(record.input, StageInput::ModelArtifacts { .. });
    let profile = ProfileId::parse(&record.owner).map_err(|error| {
        StageExecutorError(format!("the stage owner is not a profile: {error}"))
    })?;
    let mut upstreams = Vec::with_capacity(artifact_ids.len());
    for artifact_id in &artifact_ids {
        let upstream = evidence
            .get_stage_by_artifact(profile.clone(), StageKind::Model, artifact_id.clone())
            .await
            .map_err(client_error)?
            .ok_or_else(|| {
                StageExecutorError(format!(
                    "no succeeded model stage publishes artifact {artifact_id} in this profile"
                ))
            })?;
        verify_upstream(record, &upstream, artifact_id, multi)?;
        upstreams.push(upstream);
    }
    if multi {
        let selected: BTreeSet<&str> = record
            .provenance
            .model_version
            .split(',')
            .filter(|version| !version.is_empty())
            .collect();
        let found: BTreeSet<&str> = upstreams
            .iter()
            .map(|upstream| upstream.provenance.model_version.as_str())
            .collect();
        if selected != found || upstreams.len() != found.len() {
            return Err(StageExecutorError(
                "the upstream model stages do not match the strategy selection".to_owned(),
            ));
        }
    }

    let config = data
        .config_bundle(profile, record.config_id.clone())
        .await
        .map_err(client_error)?
        .ok_or_else(|| StageExecutorError(format!("config {} is unknown", record.config_id)))?;
    if !config.valid {
        return Err(StageExecutorError(
            config
                .message
                .unwrap_or_else(|| "the strategy config is invalid".to_owned()),
        ));
    }
    if config.config_hash.as_ref() != Some(&record.provenance.config_hash) {
        return Err(StageExecutorError(
            "the strategy config hash changed after submission".to_owned(),
        ));
    }
    let selection_manifest = if multi {
        Some(build_selection_manifest(
            record,
            &config.files,
            &upstreams,
            &artifact_ids,
        )?)
    } else {
        None
    };
    let config_files: Vec<(String, Vec<u8>)> = config
        .files
        .iter()
        .map(|(name, text)| (name.clone(), text.as_bytes().to_vec()))
        .collect();
    let strategy_relative = strategy_path(&config_files)?;

    let staging = Staging::new()?;
    let model_dirs = if multi {
        let root = staging.path().join("models");
        let mut dirs = Vec::with_capacity(upstreams.len());
        for (index, upstream) in upstreams.iter().enumerate() {
            let target = root.join(format!("{index:02}"));
            stage_upstream_artifacts(objects, upstream, &target).await?;
            dirs.push(target);
        }
        dirs
    } else {
        let target = staging.path().join("model");
        stage_upstream_artifacts(
            objects,
            upstreams
                .first()
                .ok_or_else(|| StageExecutorError("no model artifact was supplied".to_owned()))?,
            &target,
        )
        .await?;
        vec![target]
    };
    let out = staging.path().join("out");
    let data_version = record.provenance.data_version.to_string();
    let result = tokio::task::spawn_blocking(move || {
        write_files(&staging.path().join("config"), &config_files)?;
        let strategy = staging.path().join("config").join(&strategy_relative);
        if !strategy.is_file() {
            return Err(StageExecutorError(format!(
                "the strategy config bundle has no {}",
                strategy_relative.display()
            )));
        }
        let data_version_digest = data_version.to_string();
        let outcome = if multi {
            run_models(&StrategyModelsRequest {
                models: &model_dirs,
                strategy: &strategy,
                out: Some(&out),
                data_version_digest: Some(&data_version_digest),
            })
            .map_err(strategy_error)?
        } else {
            run(&StrategyRunRequest {
                model: &model_dirs[0],
                strategy: &strategy,
                out: Some(&out),
                data_version_digest: Some(&data_version_digest),
            })
            .map_err(strategy_error)?
        };
        let mut files = Vec::with_capacity(4);
        for name in ["decisions.ndjson", "summary.txt", "provenance.json"] {
            let path = outcome.root.join(name);
            let bytes = std::fs::read(&path).map_err(|error| {
                StageExecutorError(format!("cannot read the strategy artifact {name}: {error}"))
            })?;
            files.push(StageFile::bytes(name, bytes));
        }
        Ok::<StageOutput, StageExecutorError>(StageOutput { files })
    })
    .await;
    match result {
        Ok(Ok(mut output)) => {
            if let Some(manifest) = selection_manifest {
                let bytes = serde_json::to_vec(&manifest).map_err(|error| {
                    StageExecutorError(format!("cannot encode the model selection: {error}"))
                })?;
                output.files.push(StageFile::bytes("selection.json", bytes));
            }
            Ok(output)
        }
        Ok(Err(error)) => Err(error),
        Err(error) => Err(StageExecutorError(format!(
            "the strategy task failed: {error}"
        ))),
    }
}

fn build_selection_manifest(
    record: &StageRecord,
    config_files: &BTreeMap<String, String>,
    upstreams: &[StageRecord],
    artifact_ids: &[Digest],
) -> Result<ModelSelectionManifest, StageExecutorError> {
    let run_text = config_files
        .get("run.json")
        .ok_or_else(|| StageExecutorError("the config bundle has no run.json".to_owned()))?;
    let run: serde_json::Value = serde_json::from_str(run_text)
        .map_err(|error| StageExecutorError(format!("run.json is not valid JSON: {error}")))?;
    let strategy_name = run
        .get("strategy")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            StageExecutorError("the run config does not name a strategy file".to_owned())
        })?;
    let strategy_text = config_files.get(strategy_name).ok_or_else(|| {
        StageExecutorError(format!(
            "the config bundle has no strategy file {strategy_name}"
        ))
    })?;
    let strategy: serde_json::Value = serde_json::from_str(strategy_text).map_err(|error| {
        StageExecutorError(format!("{strategy_name} is not valid JSON: {error}"))
    })?;
    let baselines = strategy
        .get("model_baselines")
        .and_then(serde_json::Value::as_object);
    let mut entries = Vec::with_capacity(upstreams.len());
    for upstream in upstreams {
        let artifact = upstream.artifact.as_ref().ok_or_else(|| {
            StageExecutorError("the upstream model stage has no artifact".to_owned())
        })?;
        let model_id = upstream.provenance.model_version.clone();
        let baseline_ref = baselines
            .and_then(|map| map.get(&model_id))
            .and_then(serde_json::Value::as_str)
            .filter(|baseline| !baseline.trim().is_empty())
            .map(str::to_owned);
        entries.push(ModelSelectionEntry {
            model_id: model_id.clone(),
            model_version: upstream.provenance.model_version.clone(),
            model_artifact_id: artifact.artifact_id.clone(),
            baseline_ref,
        });
    }
    if let Some(missing) = entries.iter().find(|entry| entry.baseline_ref.is_none()) {
        return Err(StageExecutorError(format!(
            "model-baseline-missing: {} has no baseline reference",
            missing.model_id
        )));
    }
    let _ = artifact_ids;
    ModelSelectionManifest::new(
        record.provenance.data_version.clone(),
        record.config_id.clone(),
        record.provenance.config_hash.clone(),
        record.input.digest().clone(),
        entries,
    )
    .map_err(StageExecutorError)
}

/// Verify the upstream record is the succeeded model artifact the record names.
fn verify_upstream(
    record: &StageRecord,
    upstream: &StageRecord,
    artifact_id: &Digest,
    multi: bool,
) -> Result<(), StageExecutorError> {
    if upstream.kind != StageKind::Model {
        return Err(StageExecutorError(
            "the upstream stage is not a model stage".to_owned(),
        ));
    }
    if upstream.state != StageState::Succeeded {
        return Err(StageExecutorError(
            "the upstream model stage has not succeeded".to_owned(),
        ));
    }
    let artifact = upstream
        .artifact
        .as_ref()
        .ok_or_else(|| StageExecutorError("the upstream model stage has no artifact".to_owned()))?;
    if &artifact.artifact_id != artifact_id {
        return Err(StageExecutorError(
            "the upstream model stage publishes another artifact".to_owned(),
        ));
    }
    if upstream.provenance.data_version != record.provenance.data_version {
        return Err(StageExecutorError(
            "the upstream model stage belongs to another dataset".to_owned(),
        ));
    }
    let model_matches = if multi {
        record
            .provenance
            .model_version
            .split(',')
            .any(|version| version == upstream.provenance.model_version)
    } else {
        upstream.provenance.model_version == record.provenance.model_version
    };
    if !model_matches {
        return Err(StageExecutorError(
            "the upstream model stage uses another model version".to_owned(),
        ));
    }
    Ok(())
}

/// Resolve the strategy file named by the run config, refusing an unsafe path.
fn strategy_path(files: &[(String, Vec<u8>)]) -> Result<PathBuf, StageExecutorError> {
    let run = files
        .iter()
        .find(|(name, _)| name == "run.json")
        .ok_or_else(|| StageExecutorError("the config bundle has no run.json".to_owned()))?;
    let value: serde_json::Value = serde_json::from_slice(&run.1)
        .map_err(|error| StageExecutorError(format!("run.json is not valid JSON: {error}")))?;
    let name = value
        .get("strategy")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            StageExecutorError("the run config does not name a strategy file".to_owned())
        })?;
    safe_segments(name)?;
    Ok(PathBuf::from(name))
}

/// Stage the upstream model artifacts under a private root.
///
/// Each artifact is streamed with `get_file` and verified against the stage
/// manifest. The model bundle can be several gigabytes; the strategy executor
/// keeps it on disk and never builds one `Vec<u8>` for the whole bundle.
async fn stage_upstream_artifacts(
    objects: &Arc<dyn ObjectStore>,
    upstream: &StageRecord,
    root: &Path,
) -> Result<(), StageExecutorError> {
    let manifest = read_stage_manifest(objects, upstream)
        .await
        .map_err(|error| match error {
            ManifestRead::Missing => {
                StageExecutorError("the upstream model manifest is missing".to_owned())
            }
            ManifestRead::Invalid(message) => StageExecutorError(message),
            ManifestRead::Store(message) => StageExecutorError(format!(
                "the upstream model manifest could not be read: {message}"
            )),
        })?;
    if manifest.stage_run_id != upstream.stage_run_id || manifest.kind != StageKind::Model {
        return Err(StageExecutorError(
            "the upstream model manifest belongs to another stage".to_owned(),
        ));
    }
    let artifact = upstream
        .artifact
        .as_ref()
        .ok_or_else(|| StageExecutorError("the upstream model stage has no artifact".to_owned()))?;
    if manifest.artifacts != artifact.files {
        return Err(StageExecutorError(
            "the upstream model manifest disagrees with the stage artifact".to_owned(),
        ));
    }
    std::fs::create_dir_all(root).map_err(|error| {
        StageExecutorError(format!("cannot create {}: {error}", root.display()))
    })?;
    for file in &manifest.artifacts {
        let segments = safe_segments(&file.name)?;
        let target = segments
            .iter()
            .fold(root.to_path_buf(), |path, segment| path.join(segment));
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| {
                StageExecutorError(format!("cannot create {}: {error}", parent.display()))
            })?;
        }
        let (bytes, sha256) = objects
            .get_file(&StageManifest::blob_key(&file.sha256), &target)
            .await
            .map_err(|error| {
                StageExecutorError(format!(
                    "the upstream model artifact {} is missing: {error}",
                    file.name
                ))
            })?;
        if bytes != file.bytes || sha256 != file.sha256 {
            return Err(StageExecutorError(format!(
                "the upstream model artifact {} does not match its manifest",
                file.name
            )));
        }
    }
    Ok(())
}

/// Write relative files under a private root, refusing an escaping name.
fn write_files(root: &Path, files: &[(String, Vec<u8>)]) -> Result<(), StageExecutorError> {
    use std::io::Write;

    std::fs::create_dir_all(root).map_err(|error| {
        StageExecutorError(format!("cannot create {}: {error}", root.display()))
    })?;
    for (name, bytes) in files {
        let segments = safe_segments(name)?;
        let mut path = root.to_path_buf();
        for segment in &segments[..segments.len().saturating_sub(1)] {
            path.push(segment);
        }
        std::fs::create_dir_all(&path).map_err(|error| {
            StageExecutorError(format!("cannot create {}: {error}", path.display()))
        })?;
        let target = segments
            .iter()
            .fold(root.to_path_buf(), |path, segment| path.join(segment));
        let mut file = private_file(&target).map_err(|error| {
            StageExecutorError(format!("cannot create {}: {error}", target.display()))
        })?;
        file.write_all(bytes).map_err(|error| {
            StageExecutorError(format!("cannot write {}: {error}", target.display()))
        })?;
    }
    Ok(())
}

fn safe_segments(name: &str) -> Result<Vec<&str>, StageExecutorError> {
    if name.is_empty() || name.starts_with('/') || name.contains('\\') {
        return Err(StageExecutorError(format!(
            "the artifact name '{name}' is not a safe relative path"
        )));
    }
    let segments: Vec<&str> = name.split('/').collect();
    if segments
        .iter()
        .any(|segment| segment.is_empty() || *segment == "." || *segment == "..")
    {
        return Err(StageExecutorError(format!(
            "the artifact name '{name}' is not a safe relative path"
        )));
    }
    Ok(segments)
}

fn strategy_error(error: StrategyRunError) -> StageExecutorError {
    match error {
        StrategyRunError::UnsupportedEngine { engine, reason } => {
            StageExecutorError(format!("unsupported strategy engine '{engine}': {reason}"))
        }
        other => StageExecutorError(other.to_string()),
    }
}

fn client_error(error: ClientError) -> StageExecutorError {
    StageExecutorError(error.to_string())
}

/// A private staging directory removed on drop.
struct Staging(PathBuf);

impl Staging {
    fn new() -> Result<Self, StageExecutorError> {
        private_directory(&std::env::temp_dir(), "quantrule-strategy-stage")
            .map(Self)
            .map_err(|error| {
                StageExecutorError(format!(
                    "cannot create the strategy staging directory: {error}"
                ))
            })
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
