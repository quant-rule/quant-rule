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
    ];
    let fingerprints: std::collections::BTreeSet<&str> = lines
        .iter()
        .filter_map(|line| quantrule_model::model_dependency_fingerprint(line))
        .collect();
    assert_eq!(fingerprints.len(), 15);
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
    let mut wrong_schema = manifest.clone();
    wrong_schema.schema = "quantrule.model-bundle/v1".to_owned();
    store
        .put(
            &key,
            serde_json::to_vec(&wrong_schema).expect("wrong schema json"),
        )
        .await
        .expect("wrong schema manifest");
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
    store
        .put(
            &key,
            serde_json::to_vec(&manifest).expect("valid manifest json"),
        )
        .await
        .expect("restore valid manifest");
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
