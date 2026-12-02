//! The configuration catalog, scanned from the fixture mount.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::{body_bytes, state_with_configs};
use quantrule_api::{ConfigOrigin, ConfigSummary, PROFILE_HEADER, ProfileId};
use quantrule_data_service::{
    ConfigCatalog, ConfigRecord, ConfigStoreError, DataServices, MemoryConfigs, router,
};
use quantrule_runtime::adapters::BoxFuture;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tower::ServiceExt;

async fn list_for(
    state: Arc<quantrule_data_service::DataState>,
    profile: &str,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::get("/catalog/configs")
                .header(PROFILE_HEADER, profile)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response")
}

async fn list(state: Arc<quantrule_data_service::DataState>) -> axum::response::Response {
    list_for(state, "default").await
}

/// A config catalog that counts writes, so a warm read can prove it did none.
#[derive(Default)]
struct CountingConfigs {
    inner: MemoryConfigs,
    upserts: AtomicUsize,
}

impl ConfigCatalog for CountingConfigs {
    fn upsert(
        &self,
        profile: ProfileId,
        record: ConfigRecord,
    ) -> BoxFuture<Result<(), ConfigStoreError>> {
        self.upserts.fetch_add(1, Ordering::SeqCst);
        self.inner.upsert(profile, record)
    }

    fn list(&self, profile: ProfileId) -> BoxFuture<Result<Vec<ConfigRecord>, ConfigStoreError>> {
        self.inner.list(profile)
    }

    fn get(
        &self,
        profile: ProfileId,
        config_id: String,
    ) -> BoxFuture<Result<Option<ConfigRecord>, ConfigStoreError>> {
        self.inner.get(profile, config_id)
    }
}

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/config")
}

fn temp_root(label: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "quantrule-configs-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock")
            .as_nanos()
    ))
}

fn copy_tree(source: &Path, target: &Path) {
    std::fs::create_dir_all(target).expect("create the copy");
    for entry in std::fs::read_dir(source).expect("read the source") {
        let entry = entry.expect("the source entry");
        let path = entry.path();
        let destination = target.join(entry.file_name());
        if path.is_dir() {
            copy_tree(&path, &destination);
        } else {
            std::fs::copy(&path, &destination).expect("copy the file");
        }
    }
}

fn state_with_root(
    root: PathBuf,
    configs: Arc<CountingConfigs>,
) -> Arc<quantrule_data_service::DataState> {
    let config = quantrule_runtime::Config {
        config_root: root,
        ..Default::default()
    };
    common::state(
        &config,
        DataServices {
            configs: Some(configs),
            ..DataServices::default()
        },
    )
}

async fn internal_config(
    state: Arc<quantrule_data_service::DataState>,
    config_id: &str,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::get(format!("/internal/v1/configs/{config_id}"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response")
}

#[tokio::test]
async fn the_mount_is_scanned_and_listed() {
    let response = list(state_with_configs().await).await;
    assert_eq!(response.status(), StatusCode::OK);
    let records: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(response).await).expect("configs");
    assert_eq!(records.len(), 4);

    let valid = records
        .iter()
        .find(|record| record.name == "valid/run.json")
        .expect("valid");
    assert!(valid.valid);
    assert_eq!(valid.origin, ConfigOrigin::Repository);
    assert!(valid.config_hash.is_some());

    let invalid = records
        .iter()
        .find(|record| record.name == "invalid/run.json")
        .expect("invalid");
    assert!(!invalid.valid);
    assert!(invalid.config_hash.is_none());
    assert!(
        invalid
            .message
            .as_deref()
            .is_some_and(|message| message.contains("missing-data.json")),
        "{:?}",
        invalid.message
    );
}

#[tokio::test]
async fn configs_are_profile_scoped_but_the_bundle_is_shared() {
    let state = state_with_configs().await;
    let default = list(Arc::clone(&state)).await;
    let default: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(default).await).expect("default");
    let alpha = list_for(Arc::clone(&state), "alpha").await;
    let alpha: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(alpha).await).expect("alpha");
    assert_eq!(default.len(), 4);
    assert_eq!(alpha.len(), 4);

    let response = upload(Arc::clone(&state), bundle()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let uploaded: ConfigSummary =
        serde_json::from_slice(&body_bytes(response).await).expect("upload");

    let default = list(Arc::clone(&state)).await;
    let default: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(default).await).expect("default");
    let alpha = list_for(state, "alpha").await;
    let alpha: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(alpha).await).expect("alpha");
    assert_eq!(default.len(), 5);
    assert_eq!(alpha.len(), 4);
    assert!(
        default
            .iter()
            .any(|config| config.config_id == uploaded.config_id)
    );
    assert!(
        !alpha
            .iter()
            .any(|config| config.config_id == uploaded.config_id)
    );
}

#[tokio::test]
async fn a_second_scan_does_not_duplicate() {
    let state = state_with_configs().await;
    let first = list(Arc::clone(&state)).await;
    let first: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(first).await).expect("first");
    let second = list(state).await;
    let second: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(second).await).expect("second");
    assert_eq!(first, second);
}

#[tokio::test]
async fn a_warm_internal_config_read_does_not_rescan_the_mount() {
    let root = temp_root("warm");
    copy_tree(&fixture_root(), &root);
    let configs = Arc::new(CountingConfigs::default());
    let state = state_with_root(root.clone(), Arc::clone(&configs));

    let response = list(Arc::clone(&state)).await;
    assert_eq!(response.status(), StatusCode::OK);
    let records: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(response).await).expect("configs");
    let valid = records
        .iter()
        .find(|record| record.name == "valid/run.json")
        .expect("valid");
    assert_eq!(configs.upserts.load(Ordering::SeqCst), 4);

    let response = internal_config(Arc::clone(&state), &valid.config_id).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        configs.upserts.load(Ordering::SeqCst),
        4,
        "a warm read upserted the mount again"
    );

    // Removing the mount proves the second read did not scan it: a scan would
    // fail to read the root and return an internal error.
    std::fs::remove_dir_all(&root).expect("remove the mount copy");
    let response = internal_config(state, &valid.config_id).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        configs.upserts.load(Ordering::SeqCst),
        4,
        "a warm read scanned or upserted the removed mount"
    );
}

#[tokio::test]
async fn an_unreadable_config_does_not_block_the_known_configs() {
    let root = temp_root("unreadable");
    copy_tree(&fixture_root(), &root);
    std::fs::create_dir_all(root.join("unreadable")).expect("the broken directory");
    // Invalid UTF-8 fails `read_to_string` without relying on permissions,
    // which a root-owned test process would bypass.
    std::fs::write(root.join("unreadable/run.json"), [0xff, 0xfe]).expect("the broken run file");
    let configs = Arc::new(CountingConfigs::default());
    let state = state_with_root(root.clone(), configs);

    let response = list(state).await;
    assert_eq!(response.status(), StatusCode::OK);
    let records: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(response).await).expect("configs");
    assert_eq!(records.len(), 4, "the readable configs are all listed");
    for expected in [
        "invalid/run.json",
        "valid/run.json",
        "valid-v4/run.json",
        "valid-v5/run.json",
    ] {
        assert!(
            records.iter().any(|record| record.name == expected),
            "{expected} was hidden by the unreadable config"
        );
    }
    assert!(
        !records
            .iter()
            .any(|record| record.name.contains("unreadable")),
        "an unreadable config must not produce a record"
    );
    std::fs::remove_dir_all(&root).expect("remove the mount copy");
}

#[tokio::test]
async fn a_missing_profile_is_refused() {
    let response = router(state_with_configs().await)
        .oneshot(
            Request::get("/catalog/configs")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("profile.not_found"), "{text}");
}

fn bundle() -> serde_json::Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/config/valid");
    let mut run: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("run.json")).expect("run"))
            .expect("run json");
    run["name"] = serde_json::json!("uploaded-run");
    let mut files = serde_json::Map::new();
    files.insert(
        "run.json".to_owned(),
        serde_json::json!(serde_json::to_string(&run).expect("run text")),
    );
    for name in [
        "data.json",
        "model.json",
        "execution.json",
        "portfolio.json",
    ] {
        files.insert(
            name.to_owned(),
            serde_json::json!(std::fs::read_to_string(root.join(name)).expect("fixture")),
        );
    }
    serde_json::json!({ "name": "uploaded", "files": files })
}

async fn upload(
    state: Arc<quantrule_data_service::DataState>,
    payload: serde_json::Value,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::post("/catalog/configs")
                .header(PROFILE_HEADER, "default")
                .header("content-type", "application/json")
                .body(Body::from(payload.to_string()))
                .expect("request"),
        )
        .await
        .expect("response")
}

#[tokio::test]
async fn an_uploaded_bundle_is_catalogued() {
    let state = state_with_configs().await;
    let response = upload(Arc::clone(&state), bundle()).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let record: ConfigSummary =
        serde_json::from_slice(&body_bytes(response).await).expect("config");
    assert!(record.valid);
    assert_eq!(record.origin, ConfigOrigin::Upload);
    assert_eq!(record.name, "uploaded");
    assert!(record.config_hash.is_some());

    let response = list(state).await;
    let records: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(response).await).expect("configs");
    assert_eq!(records.len(), 5);
    assert!(
        records
            .iter()
            .any(|item| item.config_id == record.config_id)
    );
}

#[tokio::test]
async fn a_duplicate_upload_is_a_lookup() {
    let state = state_with_configs().await;
    let first = upload(Arc::clone(&state), bundle()).await;
    assert_eq!(first.status(), StatusCode::CREATED);
    let first: ConfigSummary = serde_json::from_slice(&body_bytes(first).await).expect("first");
    let second = upload(state, bundle()).await;
    assert_eq!(second.status(), StatusCode::OK);
    let second: ConfigSummary = serde_json::from_slice(&body_bytes(second).await).expect("second");
    assert_eq!(first.config_id, second.config_id);
}

#[tokio::test]
async fn an_uploaded_invalid_bundle_is_catalogued_with_its_message() {
    let mut payload = bundle();
    payload["files"]
        .as_object_mut()
        .expect("files")
        .remove("data.json");
    let state = state_with_configs().await;
    let response = upload(Arc::clone(&state), payload).await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let record: ConfigSummary =
        serde_json::from_slice(&body_bytes(response).await).expect("config");
    assert!(!record.valid);
    assert!(record.config_hash.is_none());
    assert!(
        record
            .message
            .as_deref()
            .is_some_and(|message| message.contains("data.json")),
        "{:?}",
        record.message
    );
}

#[tokio::test]
async fn a_bundle_path_cannot_escape() {
    let mut payload = bundle();
    payload["files"]
        .as_object_mut()
        .expect("files")
        .insert("../escape.json".to_owned(), serde_json::json!("{}"));
    let response = upload(state_with_configs().await, payload).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("config.invalid"), "{text}");
}

#[tokio::test]
async fn a_bundle_without_run_json_is_refused() {
    let mut payload = bundle();
    payload["files"]
        .as_object_mut()
        .expect("files")
        .remove("run.json");
    let response = upload(state_with_configs().await, payload).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

async fn inspect(
    state: Arc<quantrule_data_service::DataState>,
    config_id: &str,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::get(format!("/catalog/configs/{config_id}"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response")
}

#[tokio::test]
async fn a_config_detail_redacts_server_paths() {
    use quantrule_api::ConfigDetail;
    let state = state_with_configs().await;
    let response = list(Arc::clone(&state)).await;
    let records: Vec<ConfigSummary> =
        serde_json::from_slice(&body_bytes(response).await).expect("configs");
    let valid = records
        .iter()
        .find(|record| record.name == "valid/run.json")
        .expect("valid");
    let response = inspect(state, &valid.config_id).await;
    assert_eq!(response.status(), StatusCode::OK);
    let detail: ConfigDetail = serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(detail.summary.config_id, valid.config_id);
    assert!(detail.summary.valid);
    let run = detail.run.expect("run section");
    assert!(run.get("output_root").is_none(), "{run}");
    let data = detail.data.expect("data section");
    assert!(
        data.get("source")
            .and_then(|source| source.get("path"))
            .is_none(),
        "{data}"
    );
    assert!(detail.references.is_empty());
}

#[tokio::test]
async fn an_unknown_config_detail_is_not_found() {
    let response = inspect(state_with_configs().await, "cfg_missing").await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("config.invalid"), "{text}");
}
