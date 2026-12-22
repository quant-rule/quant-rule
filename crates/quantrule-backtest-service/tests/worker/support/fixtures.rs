//! Deterministic fixtures and bundle builders for the backtest worker tests.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use quantrule_api::{ArtifactRef, Digest, ProfileId};
use quantrule_backtest_service::backtest::WorkerServices;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::client::{MemoryDataClient, MemoryEvidence, MemoryModel, MemoryStageClient};
use quantrule_service_api::{
    ConfigBundle, DatasetObject, ModelBundleManifest, NewRun, derive_run_id as derive,
};

use super::common::{self, canonical};
use super::fakes::MemoryQueue;

pub fn csv() -> Vec<u8> {
    let mut text = String::new();
    for offset in 0..250 {
        let hour = offset / 60;
        let minute = offset % 60;
        let open = 100.0 + offset as f64 * 0.01;
        text.push_str(&format!(
            "2024-01-01 {hour:02}:{minute:02}:00+00:00,{open},{},{},{},10\n",
            open + 0.5,
            open - 0.5,
            open + 0.25
        ));
    }
    canonical(&text)
}

pub fn bundle(root: &Path) -> ConfigBundle {
    let mut files = BTreeMap::new();
    for name in [
        "run.json",
        "data.json",
        "model.json",
        "execution.json",
        "portfolio.json",
        "strategy.json",
    ] {
        let path = root.join(name);
        if path.is_file() {
            files.insert(
                name.to_owned(),
                std::fs::read_to_string(path).expect("config file"),
            );
        }
    }
    ConfigBundle {
        config_id: "cfg_valid_v4".to_owned(),
        references: Vec::new(),
        config_hash: quantrule_app::config::fingerprint_bundle(&files, &[]).ok(),
        files,
        valid: true,
        message: None,
    }
}

pub struct Fixture {
    pub services: WorkerServices,
    pub stages: MemoryStageClient,
    pub data: MemoryDataClient,
    pub runs: MemoryEvidence,
    pub queue: MemoryQueue,
    pub objects: common::MemoryObjects,
    pub model: MemoryModel,
    pub config_id: String,
    pub config: ConfigBundle,
    pub invalid_config_id: String,
    pub data_version: Digest,
    pub config_hash: Digest,
    pub run_id: String,
    pub baseline: Vec<(String, Vec<u8>)>,
    pub baseline_digest: Digest,
    pub manifest: ModelBundleManifest,
}

static NEXT_TEMP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// A private test directory that removes itself.
pub struct TempDir(std::path::PathBuf);

impl TempDir {
    pub fn new(label: &str) -> Self {
        Self(std::env::temp_dir().join(format!(
            "quantrule-worker-test-{label}-{}-{}",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        )))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Every file under a bundle root, sorted by name.
pub fn read_bundle(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(root: &Path, directory: &Path, files: &mut Vec<(String, Vec<u8>)>) {
        let mut entries: Vec<std::path::PathBuf> = std::fs::read_dir(directory)
            .expect("the bundle directory")
            .map(|entry| entry.expect("a bundle entry").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                walk(root, &path, files);
            } else if path.is_file() {
                let name = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                files.push((name, std::fs::read(&path).expect("the artifact bytes")));
            }
        }
    }
    let mut files = Vec::new();
    walk(root, root, &mut files);
    files.sort_by(|left, right| left.0.cmp(&right.0));
    files
}

pub fn refs(files: &[(String, Vec<u8>)]) -> Vec<ArtifactRef> {
    files
        .iter()
        .map(|(name, bytes)| ArtifactRef {
            name: name.clone(),
            bytes: bytes.len() as u64,
            sha256: Digest::sha256(bytes),
        })
        .collect()
}

/// The coupled `backtest run` baseline over a materialized config and dataset.
pub fn coupled_baseline(config: &ConfigBundle, dataset: &[u8]) -> (Vec<(String, Vec<u8>)>, Digest) {
    let workspace = quantrule_backtest_service::backtest::Workspace::create(config, dataset)
        .expect("the baseline workspace");
    let out = TempDir::new("baseline");
    let config_hash = config.config_hash.as_ref().map(ToString::to_string);
    let data_version_digest = Digest::sha256(dataset).to_string();
    let outcome = quantrule_app::service::AppService::run_backtest(
        &quantrule_app::stages::backtest::BacktestRequest {
            config: &workspace.run_config(),
            strategy: &workspace.strategy(),
            out: Some(out.path()),
            config_hash: config_hash.as_deref(),
            data_version_digest: Some(&data_version_digest),
        },
    )
    .expect("the coupled baseline");
    let files = read_bundle(&outcome.root);
    let digest = quantrule_service_api::canonical_digest(&refs(&files));
    (files, digest)
}

/// Build the model bundle the model service would publish, from the same
/// materialized config and candles, and register it with the fake.
pub async fn model_bundle(
    config: &ConfigBundle,
    dataset: &[u8],
    data_version: &Digest,
    profile: &ProfileId,
    objects: &common::MemoryObjects,
    model: &MemoryModel,
) -> (Vec<(String, Vec<u8>)>, ModelBundleManifest) {
    let workspace = quantrule_backtest_service::backtest::Workspace::create(config, dataset)
        .expect("the model workspace");
    let run_config =
        quantrule_app::config::RunConfig::load(&workspace.run_config()).expect("run config");
    let out = TempDir::new("model-bundle");
    let run = quantrule_app::pipeline::run_model(&run_config).expect("the model run");
    let built =
        quantrule_app::artifact::model_bundle::model_bundle_from(&run_config, out.path(), &run)
            .expect("the model bundle");
    let mut artifacts = Vec::with_capacity(built.names.len());
    for name in &built.names {
        let bytes = std::fs::read(built.path.join(name)).expect("the model artifact");
        objects
            .put(&format!("model/bundle/{name}"), bytes.clone())
            .await
            .expect("the model object");
        artifacts.push((name.clone(), bytes));
    }
    artifacts.sort_by(|left, right| left.0.cmp(&right.0));
    let manifest = ModelBundleManifest {
        schema: quantrule_service_api::MODEL_BUNDLE_SCHEMA.to_owned(),
        data_version: data_version.clone(),
        config_id: config.config_id.clone(),
        config_hash: config.config_hash.clone().expect("the config hash"),
        model_version: "model:price-core@2026-12-12".to_owned(),
        ladder: vec![
            "1m".to_owned(),
            "5m".to_owned(),
            "15m".to_owned(),
            "1h".to_owned(),
        ],
        manifest_key: "model/bundle/manifest.json".to_owned(),
        artifacts: refs(&artifacts),
    };
    model.add_bundle(profile, manifest.clone());
    (artifacts, manifest)
}

pub async fn fixture() -> Fixture {
    let profile = ProfileId::parse("default").expect("profile");
    let objects = common::MemoryObjects::default();
    let data = MemoryDataClient::default();
    let runs = MemoryEvidence::default();
    let queue = MemoryQueue::default();
    let model = MemoryModel::new();
    let stages = MemoryStageClient::default();

    let dataset = csv();
    let data_version = Digest::sha256(&dataset);
    let key = format!("datasets/{}", data_version.as_hex());
    objects.put(&key, dataset.clone()).await.expect("put");
    data.add_dataset(
        &profile,
        DatasetObject {
            data_version: data_version.clone(),
            object_key: key,
            sha256: data_version.clone(),
            candles: 250,
            first_bar: 1_704_067_200,
            last_bar: 1_704_067_200 + 249 * 60,
            bytes: dataset.len() as u64,
        },
    );

    let valid =
        bundle(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/config/valid-v4"));
    let invalid = ConfigBundle {
        config_id: "cfg_invalid".to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([(
            "run.json".to_owned(),
            std::fs::read_to_string(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/fixtures/config/invalid/run.json"),
            )
            .expect("invalid run"),
        )]),
        valid: false,
        message: Some("the bundle has no data.json".to_owned()),
        config_hash: None,
    };
    data.add_config(&profile, valid.clone());
    data.add_config(&profile, invalid.clone());

    let (baseline, baseline_digest) = coupled_baseline(&valid, &dataset);
    let (_, manifest) =
        model_bundle(&valid, &dataset, &data_version, &profile, &objects, &model).await;

    let config_hash = valid.config_hash.clone().expect("hash");
    let image = Digest::sha256(b"image");
    let run_id = derive(
        &data_version,
        &config_hash,
        "model:price-core@2026-12-12",
        &image,
    );
    let new_run = NewRun {
        run_id,
        lineage: Vec::new(),
        config_id: valid.config_id.clone(),
        data_version: data_version.clone(),
        config_hash: config_hash.clone(),
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: image,
        model_artifact_id: None,
        owner: "default".to_owned(),
        submitted_at: "2026-11-13T00:00:00Z".to_owned(),
    };
    let submitted = runs.submit(&profile, new_run).await.expect("submit");
    let run_id = submitted.run_id.to_string();

    let services = WorkerServices {
        evidence: Arc::new(runs.clone()),
        data: Arc::new(data.clone()),
        model: Arc::new(model.clone()),
        stages: Arc::new(stages.clone()),
        objects: Arc::new(objects.clone()),
        queue: Arc::new(queue.clone()),
        holder: "test-worker".to_owned(),
        image_digest: None,
    };
    Fixture {
        services,
        stages,
        data,
        runs,
        queue,
        objects,
        model,
        config_id: valid.config_id.clone(),
        config: valid,
        invalid_config_id: invalid.config_id,
        data_version,
        config_hash,
        run_id,
        baseline,
        baseline_digest,
        manifest,
    }
}
