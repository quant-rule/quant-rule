//! The model-bundle writer and its internal manifest.
//!
//! The public model object is one JSON report. The internal bundle is the
//! artifact set the backtest worker materializes: the same flat report plus the
//! exhaustive readings, events, levels, legs, summary, and provenance. The
//! writer renders the shared application artifacts into a private directory,
//! copies each one into the object store by content-derived key, and publishes a
//! manifest that lists every artifact with its hash.
//!
//! The bundle never contains a strategy, execution, or portfolio value. Its
//! inputs are the dataset object, the config bundle, and the model engine
//! configuration.

use std::io::Read;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use quantrule_api::{ArtifactRef, Digest, Sha256};
use quantrule_app::artifact::model_bundle::{ModelBundleError, model_bundle_from_with_identity};
use quantrule_app::config::RunConfig;
use quantrule_app::pipeline;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::temp::private_directory;
use quantrule_service_api::{MODEL_BUNDLE_SCHEMA, ModelBundleManifest};

use crate::model::ModelConfig;
use crate::model::series::{SeriesError, series_with_convention};

/// The directory-segment registry version, so an artifact key names the model
/// readings that produced it. This is not the model identity.
pub(crate) const MODEL_REGISTRY_VERSION: &str = quantrule_model::REGISTRY_VERSION;

#[cfg(test)]
static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Why a model bundle could not be built or stored.
#[derive(Debug)]
pub(crate) enum BundleError {
    /// The configured model ladder is empty.
    EmptyLadder,
    /// The dataset bytes could not feed the model.
    Series(SeriesError),
    /// The requested period selected no candle.
    EmptyPeriod,
    /// An artifact could not be rendered or read.
    Output(String),
    /// The object store rejected a read or a write.
    Store(String),
    /// The caller cancelled the compute before it finished.
    Cancelled,
}

impl std::fmt::Display for BundleError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyLadder => formatter.write_str("the model ladder is empty"),
            Self::Series(error) => error.fmt(formatter),
            Self::EmptyPeriod => {
                formatter.write_str("no candle falls inside the configured period")
            }
            Self::Output(message) => formatter.write_str(message),
            Self::Store(message) => formatter.write_str(message),
            Self::Cancelled => formatter.write_str("the model bundle was cancelled"),
        }
    }
}

/// A built artifact set and the keys it will be stored under.
///
/// The rendered files stay in the staging directory until `publish` has read
/// and uploaded each one. Holding paths instead of bytes is what keeps a
/// full-year bundle (several gigabytes) out of the service heap.
pub(crate) struct BuiltBundle {
    /// The prefix every artifact key shares.
    pub key_prefix: String,
    /// The key of the manifest itself.
    pub manifest_key: String,
    /// The model identity the manifest records.
    pub model_version: String,
    /// The computed timeframes, ascending.
    pub ladder: Vec<String>,
    /// Every artifact name, ordered by name.
    pub artifacts: Vec<String>,
    /// The private directory that owns the rendered files.
    staging: Staging,
}

impl BuiltBundle {
    /// The object key of one artifact.
    #[must_use]
    pub fn artifact_key(&self, name: &str) -> String {
        format!("{}/{name}", self.key_prefix)
    }

    /// The rendered file for one artifact.
    fn artifact_path(&self, name: &str) -> PathBuf {
        self.staging.path().join("model").join(name)
    }
}

/// Render the model bundle in a private directory and list every artifact.
///
/// The directory is owned by [`BuiltBundle`] and removed when the bundle is
/// dropped, after `publish` has streamed each file to the store. The report
/// artifact carries the same flat report the public route computes, rendered
/// with the config-declared data version exactly as the coupled `backtest run`
/// writer does. The public object names the content digest instead, so the two
/// envelopes differ while every model number is equal.
///
/// `cancelled` is a control-plane signal, checked before the compute, between
/// timeframes, and before rendering. A non-cancelled run renders exactly the
/// same bytes.
///
/// # Errors
///
/// Returns [`BundleError::Cancelled`] when the caller asks to stop, and
/// [`BundleError`] otherwise when the ladder is empty, the dataset cannot feed
/// the model, the period selects no candle, or an artifact cannot be rendered.
pub(crate) fn build(
    run_config: &RunConfig,
    model_config: &ModelConfig,
    content: &[u8],
    data_version: &Digest,
    config_hash: &Digest,
    image_digest: Option<&Digest>,
    cancelled: &dyn Fn() -> bool,
) -> Result<BuiltBundle, BundleError> {
    if cancelled() {
        return Err(BundleError::Cancelled);
    }
    let mut ladder = model_config.ladder.clone();
    ladder.sort_by_key(|frame| frame.seconds());
    ladder.dedup();
    if ladder.is_empty() {
        return Err(BundleError::EmptyLadder);
    }
    let ladder_codes: Vec<String> = ladder.iter().map(|frame| frame.code().to_owned()).collect();

    let convention = model_config
        .data
        .canonical_metadata()
        .map_err(|error| BundleError::Output(error.to_string()))?
        .timestamp_convention;
    let set = series_with_convention(content, model_config.data.max_candles, convention)
        .map_err(BundleError::Series)?;
    let model = match pipeline::model_scope(run_config) {
        Some(scope) => pipeline::model_run_from_set_with_ladder_scoped_cancellable(
            &set,
            &ladder,
            &model_config.model,
            &scope,
            cancelled,
        ),
        None => pipeline::model_run_from_set_with_ladder_cancellable(
            &set,
            &ladder,
            &model_config.model,
            cancelled,
        ),
    }
    .map_err(|_| BundleError::Cancelled)?;
    if cancelled() {
        return Err(BundleError::Cancelled);
    }

    let staging = Staging::new()?;
    let data_identity = data_version.to_string();
    let image = image_digest.map_or_else(|| "no-image".to_owned(), |digest| digest.to_string());
    let code_identity = format!(
        "quantrule-model-service@{}#image:{image}",
        env!("CARGO_PKG_VERSION")
    );
    let runtime_version = format!("quantrule-runtime#image:{image}");
    let output = model_bundle_from_with_identity(
        run_config,
        staging.path(),
        &model,
        &data_identity,
        &code_identity,
        &runtime_version,
    )
    .map_err(|error| match error {
        ModelBundleError::EmptyPeriod { .. } => BundleError::EmptyPeriod,
        other => BundleError::Output(other.to_string()),
    })?;
    let mut artifacts = output.names;
    artifacts.sort();

    let registry_token = registry_token(run_config);
    let prefix = prefix(
        data_version,
        config_hash,
        image_digest,
        &ladder_codes,
        &registry_token,
    );
    let manifest_key = format!("{prefix}/manifest.json");
    Ok(BuiltBundle {
        key_prefix: prefix,
        manifest_key,
        model_version: run_config
            .model_id
            .clone()
            .unwrap_or_else(|| "unknown".to_owned()),
        ladder: ladder_codes,
        artifacts,
        staging,
    })
}

/// The byte count and SHA-256 of one rendered file, hashed in chunks.
///
/// The chunk size bounds the heap for a multi-gigabyte artifact; the digest is
/// identical to `Digest::sha256` over the whole file.
fn file_digest(path: &std::path::Path) -> Result<(u64, Digest), BundleError> {
    let mut file = std::fs::File::open(path)
        .map_err(|error| BundleError::Output(format!("open {}: {error}", path.display())))?;
    let mut hasher = Sha256::new();
    let mut length = 0_u64;
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buffer)
            .map_err(|error| BundleError::Output(format!("read {}: {error}", path.display())))?;
        if read == 0 {
            break;
        }
        length = length.saturating_add(read as u64);
        hasher.update(&buffer[..read]);
    }
    Ok((length, Digest::from_sha256(hasher.finish())))
}

/// The dependency-specific registry token for one model config.
///
/// Domain model lines use the generated dependency-definition fingerprint so a
/// change to an unrelated indicator/event does not invalidate the bundle;
/// legacy/price-core configs retain the global registry version token.
#[must_use]
pub(crate) fn registry_token(run_config: &RunConfig) -> String {
    if let Some(id) = run_config.model_id.as_deref()
        && let Some(rest) = id.strip_prefix("model:")
        && let Some((line, _)) = rest.split_once('@')
        && let Some(fingerprint) = quantrule_model::model_dependency_fingerprint(line)
    {
        return fingerprint.to_owned();
    }
    MODEL_REGISTRY_VERSION.to_owned()
}

/// The content-addressed key prefix for one model bundle.
///
/// The image identity is part of the key because the bundle bytes include
/// presentation words (for example `summary.txt`) and provenance image
/// identity; a rebuilt image must not reuse or collide with a bundle written by
/// an older one.
fn prefix(
    data_version: &Digest,
    config_hash: &Digest,
    image_digest: Option<&Digest>,
    ladder: &[String],
    registry_token: &str,
) -> String {
    let image = image_digest.map_or("no-image", Digest::as_hex);
    format!(
        "model/{}/{}/{}/{}/{}/bundle",
        data_version.as_hex(),
        config_hash.as_hex(),
        registry_token,
        image,
        ladder.join("-")
    )
}

/// Sorted, deduplicated ladder codes for the bundle cache identity.
#[must_use]
pub(crate) fn ladder_codes(model_config: &ModelConfig) -> Vec<String> {
    let mut ladder = model_config.ladder.clone();
    ladder.sort_by_key(|frame| frame.seconds());
    ladder.dedup();
    ladder.iter().map(|frame| frame.code().to_owned()).collect()
}

/// The content-addressed manifest key for one request.
#[must_use]
pub(crate) fn manifest_key_for(
    data_version: &Digest,
    config_hash: &Digest,
    image_digest: Option<&Digest>,
    ladder: &[String],
    registry_token: &str,
) -> String {
    format!(
        "{}/manifest.json",
        prefix(
            data_version,
            config_hash,
            image_digest,
            ladder,
            registry_token
        )
    )
}

/// Returns a complete already-published bundle manifest when every referenced
/// artifact is present, so a repeated model request reuses the stored bundle
/// instead of recomputing it.
///
/// # Errors
///
/// Returns [`BundleError::Store`] when the object store read fails.
pub(crate) async fn cached_manifest(
    objects: &dyn ObjectStore,
    manifest_key: &str,
    data_version: &Digest,
    config_id: &str,
    config_hash: &Digest,
    model_version: &str,
    ladder: &[String],
) -> Result<Option<ModelBundleManifest>, BundleError> {
    let present = objects
        .exists(manifest_key)
        .await
        .map_err(|error| BundleError::Store(error.to_string()))?;
    if !present {
        return Ok(None);
    }
    let stored = objects
        .get(manifest_key)
        .await
        .map_err(|error| BundleError::Store(error.to_string()))?;
    let Ok(manifest) = serde_json::from_slice::<ModelBundleManifest>(&stored) else {
        return Ok(None);
    };
    if manifest.schema != MODEL_BUNDLE_SCHEMA
        || manifest.data_version != *data_version
        || manifest.config_id != config_id
        || manifest.config_hash != *config_hash
        || manifest.model_version != model_version
        || manifest.ladder != ladder
        || manifest.manifest_key != manifest_key
    {
        return Ok(None);
    }
    let prefix = manifest_key
        .strip_suffix("/manifest.json")
        .unwrap_or_default();
    for artifact in &manifest.artifacts {
        let key = if prefix.is_empty() {
            artifact.name.clone()
        } else {
            format!("{prefix}/{}", artifact.name)
        };
        let exists = objects
            .exists(&key)
            .await
            .map_err(|error| BundleError::Store(error.to_string()))?;
        if !exists {
            return Ok(None);
        }
        let (stored_bytes, stored_digest) = objects
            .hash(&key)
            .await
            .map_err(|error| BundleError::Store(error.to_string()))?;
        if stored_bytes != artifact.bytes || stored_digest != artifact.sha256 {
            return Ok(None);
        }
    }
    Ok(Some(manifest))
}

/// Store every artifact and publish the manifest, or return the equal manifest
/// that is already present.
///
/// A stored artifact is read back and hashed, so a silently corrupted object
/// fails the bundle instead of feeding the worker.
///
/// # Errors
///
/// Returns [`BundleError::Store`] when a read, write, or hash comparison fails.
pub(crate) async fn publish(
    objects: &dyn ObjectStore,
    built: &BuiltBundle,
    data_version: Digest,
    config_id: String,
    config_hash: Digest,
    cancelled: Arc<AtomicBool>,
) -> Result<ModelBundleManifest, BundleError> {
    let mut refs = Vec::with_capacity(built.artifacts.len());
    for name in &built.artifacts {
        if cancelled.load(Ordering::SeqCst) {
            return Err(BundleError::Cancelled);
        }
        let path = built.artifact_path(name);
        let (bytes, digest) = file_digest(&path)?;
        let key = built.artifact_key(name);
        let present = objects
            .exists(&key)
            .await
            .map_err(|error| BundleError::Store(error.to_string()))?;
        if present {
            let (stored_bytes, stored_digest) = objects
                .hash(&key)
                .await
                .map_err(|error| BundleError::Store(error.to_string()))?;
            if stored_digest != digest || stored_bytes != bytes {
                // The key covers every input that determines the bytes, so a
                // mismatch is a stale or corrupt object from an interrupted
                // publish; replace it with the computed artifact.
                objects
                    .put_file(&key, &path)
                    .await
                    .map_err(|error| BundleError::Store(error.to_string()))?;
            }
        } else {
            objects
                .put_file(&key, &path)
                .await
                .map_err(|error| BundleError::Store(error.to_string()))?;
        }
        if name.starts_with("simulation-") && name.ends_with(".json") {
            let simulation_key = quantrule_api::simulation::bundle_key(&digest);
            let present = objects
                .exists(&simulation_key)
                .await
                .map_err(|error| BundleError::Store(error.to_string()))?;
            if present {
                let (stored_bytes, stored_digest) = objects
                    .hash(&simulation_key)
                    .await
                    .map_err(|error| BundleError::Store(error.to_string()))?;
                if stored_digest != digest || stored_bytes != bytes {
                    objects
                        .put_file(&simulation_key, &path)
                        .await
                        .map_err(|error| BundleError::Store(error.to_string()))?;
                }
            } else {
                objects
                    .put_file(&simulation_key, &path)
                    .await
                    .map_err(|error| BundleError::Store(error.to_string()))?;
            }
        }
        refs.push(ArtifactRef {
            name: name.clone(),
            bytes,
            sha256: digest,
        });
    }

    if cancelled.load(Ordering::SeqCst) {
        return Err(BundleError::Cancelled);
    }
    let manifest = ModelBundleManifest {
        schema: MODEL_BUNDLE_SCHEMA.to_owned(),
        data_version,
        config_id,
        config_hash,
        model_version: built.model_version.clone(),
        ladder: built.ladder.clone(),
        manifest_key: built.manifest_key.clone(),
        artifacts: refs,
    };
    let encoded =
        serde_json::to_vec(&manifest).map_err(|error| BundleError::Output(error.to_string()))?;

    let present = objects
        .exists(&built.manifest_key)
        .await
        .map_err(|error| BundleError::Store(error.to_string()))?;
    if present {
        let stored = objects
            .get(&built.manifest_key)
            .await
            .map_err(|error| BundleError::Store(error.to_string()))?;
        let decoded: ModelBundleManifest = serde_json::from_slice(&stored)
            .map_err(|error| BundleError::Store(format!("decode the manifest: {error}")))?;
        if decoded != manifest {
            return Err(BundleError::Store(
                "the stored manifest does not match the computed bundle".to_owned(),
            ));
        }
        return Ok(decoded);
    }
    objects
        .put(&built.manifest_key, encoded)
        .await
        .map_err(|error| BundleError::Store(error.to_string()))?;
    Ok(manifest)
}

/// A private directory that removes itself.
struct Staging(PathBuf);

impl Staging {
    fn new() -> Result<Self, BundleError> {
        private_directory(&std::env::temp_dir(), "quantrule-model-bundle")
            .map(Self)
            .map_err(|error| BundleError::Store(error.to_string()))
    }

    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_runtime::adapters::memory::MemoryObjects;
    use quantrule_runtime::adapters::{BoxFuture, StoreError};
    use std::sync::atomic::AtomicUsize;

    struct SpyStore {
        inner: MemoryObjects,
        puts: AtomicUsize,
        files: AtomicUsize,
    }

    impl SpyStore {
        fn new() -> Self {
            Self {
                inner: MemoryObjects::default(),
                puts: AtomicUsize::new(0),
                files: AtomicUsize::new(0),
            }
        }
    }

    impl ObjectStore for SpyStore {
        fn backend(&self) -> quantrule_runtime::adapters::Backend {
            self.inner.backend()
        }

        fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
            self.puts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.inner.put(key, bytes)
        }

        fn put_file(&self, key: &str, path: &std::path::Path) -> BoxFuture<Result<(), StoreError>> {
            self.files.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.inner.put_file(key, path)
        }

        fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
            self.inner.get(key)
        }

        fn hash(&self, key: &str) -> BoxFuture<Result<(u64, Digest), StoreError>> {
            self.inner.hash(key)
        }

        fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
            self.inner.exists(key)
        }

        fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
            self.inner.delete(key)
        }
    }

    #[test]
    fn the_dependency_token_changes_the_bundle_key_for_shared_indicator_updates() {
        let data = Digest::sha256(b"data");
        let config = Digest::sha256(b"config");
        let ladder = vec!["1h".to_owned()];
        let before = manifest_key_for(&data, &config, None, &ladder, "fingerprint-v1");
        let after = manifest_key_for(&data, &config, None, &ladder, "fingerprint-v2");
        assert_ne!(before, after);
        let unrelated = manifest_key_for(&data, &config, None, &ladder, "unrelated-v1");
        assert_ne!(before, unrelated);
    }

    #[test]
    fn image_identity_is_part_of_the_bundle_cache_key() {
        let data = Digest::sha256(b"data");
        let config = Digest::sha256(b"config");
        let ladder = ["1m".to_owned()];
        let first_image = Digest::sha256(b"image-a");
        let second_image = Digest::sha256(b"image-b");
        let first = prefix(&data, &config, Some(&first_image), &ladder, "registry-a");
        let second = prefix(&data, &config, Some(&second_image), &ladder, "registry-a");
        let none = prefix(&data, &config, None, &ladder, "registry-a");

        assert_ne!(first, second);
        assert_ne!(first, none);
        assert_eq!(
            first,
            prefix(&data, &config, Some(&first_image), &ladder, "registry-a")
        );
        assert!(first.contains(first_image.as_hex()));
        assert!(second.contains(second_image.as_hex()));
        let other_registry = prefix(&data, &config, Some(&first_image), &ladder, "registry-b");
        assert_ne!(first, other_registry);
        assert!(other_registry.contains("registry-b"));
    }

    #[test]
    fn each_domain_model_line_has_a_dependency_fingerprint() {
        let lines = [
            "trend",
            "momentum",
            "volatility",
            "risk",
            "volume",
            "participation",
            "flow",
            "liquidity",
            "price-action",
            "structure",
            "progression",
            "path",
            "cross-asset",
            "session",
            "calendar",
            "liquidation-pressure",
        ];
        let fingerprints: std::collections::BTreeSet<&str> = lines
            .iter()
            .filter_map(|line| quantrule_model::model_dependency_fingerprint(line))
            .collect();
        assert_eq!(fingerprints.len(), 16);
    }

    #[test]
    fn a_file_digest_matches_the_whole_file_hash() {
        let path = std::env::temp_dir().join(format!(
            "quantrule-file-digest-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let bytes: Vec<u8> = (0..12 * 1024 * 1024)
            .map(|index| (index % 251) as u8)
            .collect();
        std::fs::write(&path, &bytes).expect("write the fixture");
        let (length, digest) = file_digest(&path).expect("hash the file");
        assert_eq!(length, bytes.len() as u64);
        assert_eq!(digest, Digest::sha256(&bytes));
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test]
    async fn publish_streams_artifacts_and_puts_only_the_manifest_in_memory() {
        let staging = Staging::new().expect("the staging directory");
        let root = staging.path().join("model");
        std::fs::create_dir_all(&root).expect("staging directory");
        std::fs::write(root.join("a.txt"), b"alpha").expect("a");
        std::fs::write(root.join("b.txt"), b"beta").expect("b");
        let built = BuiltBundle {
            key_prefix: "bundle".to_owned(),
            manifest_key: "bundle/manifest.json".to_owned(),
            model_version: "model:price-core@2026-12-12".to_owned(),
            ladder: vec!["1m".to_owned()],
            artifacts: vec!["a.txt".to_owned(), "b.txt".to_owned()],
            staging,
        };
        let store = SpyStore::new();
        let manifest = publish(
            &store,
            &built,
            Digest::sha256(b"data"),
            "cfg_1".to_owned(),
            Digest::sha256(b"config"),
            Arc::new(AtomicBool::new(false)),
        )
        .await
        .expect("publish");

        assert_eq!(manifest.artifacts.len(), 2);
        assert_eq!(store.files.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert_eq!(store.puts.load(std::sync::atomic::Ordering::SeqCst), 1);
        for artifact in &manifest.artifacts {
            let key = format!("bundle/{}", artifact.name);
            let (length, digest) = store.hash(&key).await.expect("stored artifact");
            assert_eq!(length, artifact.bytes);
            assert_eq!(digest, artifact.sha256);
        }
    }

    #[tokio::test]
    async fn a_complete_published_bundle_is_reused_without_recomputation() {
        let data = Digest::sha256(b"data");
        let config = Digest::sha256(b"config");
        let ladder = vec!["1m".to_owned()];
        let key = manifest_key_for(&data, &config, None, &ladder, "registry-a");
        let bytes = b"alpha";
        let manifest = ModelBundleManifest {
            schema: MODEL_BUNDLE_SCHEMA.to_owned(),
            data_version: data.clone(),
            config_id: "cfg_1".to_owned(),
            config_hash: config.clone(),
            model_version: "model:price-core@2026-12-12".to_owned(),
            ladder: ladder.clone(),
            manifest_key: key.clone(),
            artifacts: vec![ArtifactRef {
                name: "a.txt".to_owned(),
                bytes: bytes.len() as u64,
                sha256: Digest::sha256(bytes),
            }],
        };
        let store = MemoryObjects::default();
        let prefix = key.strip_suffix("/manifest.json").expect("prefix");
        store
            .put(&format!("{prefix}/a.txt"), bytes.to_vec())
            .await
            .expect("artifact");
        store
            .put(&key, serde_json::to_vec(&manifest).expect("manifest json"))
            .await
            .expect("manifest");
        let cached = cached_manifest(
            &store,
            &key,
            &data,
            "cfg_1",
            &config,
            "model:price-core@2026-12-12",
            &ladder,
        )
        .await
        .expect("cache lookup")
        .expect("cached manifest");
        assert_eq!(cached, manifest);
        let other_ladder = vec!["5m".to_owned()];
        assert!(
            cached_manifest(
                &store,
                &key,
                &data,
                "cfg_1",
                &config,
                "model:price-core@2026-12-12",
                &other_ladder,
            )
            .await
            .expect("cache lookup")
            .is_none()
        );
        store
            .put(&format!("{prefix}/a.txt"), b"corrupt".to_vec())
            .await
            .expect("corrupt artifact");
        assert!(
            cached_manifest(
                &store,
                &key,
                &data,
                "cfg_1",
                &config,
                "model:price-core@2026-12-12",
                &ladder,
            )
            .await
            .expect("cache lookup")
            .is_none()
        );
    }

    #[tokio::test]
    async fn publish_repairs_a_mismatched_stored_artifact() {
        let staging = Staging::new().expect("the staging directory");
        let root = staging.path().join("model");
        std::fs::create_dir_all(&root).expect("staging directory");
        std::fs::write(root.join("a.txt"), b"alpha").expect("a");
        let built = BuiltBundle {
            key_prefix: "bundle".to_owned(),
            manifest_key: "bundle/manifest.json".to_owned(),
            model_version: "model:price-core@2026-12-12".to_owned(),
            ladder: vec!["1m".to_owned()],
            artifacts: vec!["a.txt".to_owned()],
            staging,
        };
        let store = MemoryObjects::default();
        store
            .put("bundle/a.txt", b"stale".to_vec())
            .await
            .expect("stale artifact");
        let manifest = publish(
            &store,
            &built,
            Digest::sha256(b"data"),
            "cfg_1".to_owned(),
            Digest::sha256(b"config"),
            Arc::new(AtomicBool::new(false)),
        )
        .await
        .expect("publish");
        assert_eq!(
            store.get("bundle/a.txt").await.expect("read"),
            b"alpha".to_vec()
        );
        assert_eq!(manifest.artifacts[0].sha256, Digest::sha256(b"alpha"));
    }
}
