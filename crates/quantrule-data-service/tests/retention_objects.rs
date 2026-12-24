//! Dataset erase tombstones and the derived-ladder deletion sweep over Postgres.

use quantrule_api::{DatasetRecord, DatasetSummary, Digest, ProfileId};
use quantrule_data_service::DatasetCatalog;
use quantrule_data_service::migrations;
use quantrule_data_service::object_deletions;
use quantrule_data_service::postgres::PgDatasetCatalog;
use quantrule_runtime::adapters::memory::MemoryObjects;
use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in as apply};
use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, StoreError};

/// The sweep tests share the catalog's global deletion queue and reset the
/// same profile prefix; serialize them so one test cannot clear another's
/// pending event.
static SWEEP: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn profile(name: &str) -> ProfileId {
    ProfileId::parse(name).expect("the profile id")
}

/// Remove the test profiles so a rerun against the same database starts clean.
async fn reset(pool: &sqlx::PgPool) {
    sqlx::query("DELETE FROM catalog.retention_events WHERE profile_id LIKE 'sweep-%'")
        .execute(pool)
        .await
        .expect("the retention events");
    sqlx::query("DELETE FROM catalog.datasets WHERE profile_id LIKE 'sweep-%'")
        .execute(pool)
        .await
        .expect("the datasets");
}

fn record(seed: &[u8], name: &str) -> DatasetRecord {
    let data_version = Digest::sha256(seed);
    DatasetRecord {
        object_key: format!("datasets/{}", data_version.as_hex()),
        sha256: data_version.clone(),
        summary: DatasetSummary {
            data_version,
            name: name.to_owned(),
            candles: 10,
            first_bar: 1_704_067_200,
            last_bar: 1_704_067_860,
            bytes: 256,
            archived_at: None,
        },
        quality: None,
        created_at: "2026-11-15T09:00:00Z".to_owned(),
    }
}

async fn store_keys(objects: &MemoryObjects, record: &DatasetRecord) -> Vec<String> {
    let hex = record.summary.data_version.as_hex();
    let mut keys = vec![record.object_key.clone()];
    for timeframe in ["5m", "15m", "1h", "4h"] {
        for suffix in ["manifest.json", "ladder.csv"] {
            keys.push(format!("ladder/v1/{hex}/full/{timeframe}/{suffix}"));
        }
        keys.push(format!("ladder/{hex}/full/{timeframe}"));
    }
    for key in &keys {
        objects.store(key, b"bytes".to_vec()).await.expect("object");
    }
    keys
}

struct FailingObjects;

impl ObjectStore for FailingObjects {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, _key: &str, _bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        Box::pin(async { Ok(()) })
    }

    fn get(&self, _key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        Box::pin(async { Err(StoreError::missing("absent")) })
    }

    fn exists(&self, _key: &str) -> BoxFuture<Result<bool, StoreError>> {
        Box::pin(async { Ok(false) })
    }

    fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
        let key = key.to_owned();
        Box::pin(async move { Err(StoreError(format!("cannot delete {key}"))) })
    }
}

async fn event_state(pool: &sqlx::PgPool, version: &str) -> (Vec<String>, bool) {
    sqlx::query_as(
        "SELECT object_keys, objects_deleted_at IS NOT NULL
           FROM catalog.retention_events
          WHERE record_id = $1 AND action = 'erase'
          ORDER BY event_id DESC LIMIT 1",
    )
    .bind(version)
    .fetch_one(pool)
    .await
    .expect("the erase event")
}

async fn erase_record(catalog: &PgDatasetCatalog, profile: ProfileId, record: DatasetRecord) {
    let version = record.summary.data_version.to_string();
    catalog
        .insert(profile.clone(), record)
        .await
        .expect("insert");
    catalog
        .archive(
            profile.clone(),
            version.clone(),
            "2026-11-20T00:00:00Z".to_owned(),
        )
        .await
        .expect("archive");
    catalog.erase(profile, version).await.expect("erase");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at an empty, disposable Postgres"]
async fn the_sweep_removes_the_ladder_cache_and_completes_the_event() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name an empty, disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let _sweep = SWEEP.lock().await;
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "catalog", &migrations::available())
        .await
        .expect("the catalog migrations");
    reset(database.pool()).await;
    let catalog = PgDatasetCatalog::new(database.pool().clone());
    let dataset = record(b"sweep-success", "sweep.csv");
    let version = dataset.summary.data_version.to_string();
    let objects = MemoryObjects::default();
    let keys = store_keys(&objects, &dataset).await;
    erase_record(&catalog, profile("sweep-success"), dataset).await;

    let swept = object_deletions::sweep_once(database.pool(), &objects)
        .await
        .expect("the sweep");
    assert!(swept >= 1, "the pending dataset event was not swept");
    for key in &keys {
        assert!(
            !objects.exists(key).await.expect("the object"),
            "{key} survived the sweep"
        );
    }
    let (recorded, completed) = event_state(database.pool(), &version).await;
    assert_eq!(recorded, keys);
    assert!(completed, "the event was not completed");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at an empty, disposable Postgres"]
async fn a_failed_sweep_leaves_the_event_pending_for_a_retry() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name an empty, disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let _sweep = SWEEP.lock().await;
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "catalog", &migrations::available())
        .await
        .expect("the catalog migrations");
    reset(database.pool()).await;
    let catalog = PgDatasetCatalog::new(database.pool().clone());
    let dataset = record(b"sweep-retry", "retry.csv");
    let version = dataset.summary.data_version.to_string();
    erase_record(&catalog, profile("sweep-retry"), dataset).await;

    let swept = object_deletions::sweep_once(database.pool(), &FailingObjects)
        .await
        .expect("the failing sweep");
    assert_eq!(swept, 0);
    let (_, completed) = event_state(database.pool(), &version).await;
    assert!(!completed, "a failed delete completed the event");

    let objects = MemoryObjects::default();
    let swept = object_deletions::sweep_once(database.pool(), &objects)
        .await
        .expect("the retry");
    assert!(swept >= 1, "the retry did not complete the event");
    let (_, completed) = event_state(database.pool(), &version).await;
    assert!(completed, "the retry did not complete the event");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at an empty, disposable Postgres"]
async fn a_recreated_dataset_keeps_its_ladder_cache_during_the_sweep() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name an empty, disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let _sweep = SWEEP.lock().await;
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "catalog", &migrations::available())
        .await
        .expect("the catalog migrations");
    reset(database.pool()).await;
    let catalog = PgDatasetCatalog::new(database.pool().clone());
    let dataset = record(b"sweep-recreated", "recreated.csv");
    let version = dataset.summary.data_version.to_string();
    let objects = MemoryObjects::default();
    let keys = store_keys(&objects, &dataset).await;
    erase_record(&catalog, profile("sweep-recreated"), dataset.clone()).await;
    catalog
        .insert(profile("sweep-recreated"), dataset)
        .await
        .expect("the re-created dataset");

    let swept = object_deletions::sweep_once(database.pool(), &objects)
        .await
        .expect("the owner sweep");
    assert!(swept >= 1, "the re-created dataset event was not completed");
    for key in &keys {
        assert!(
            objects.exists(key).await.expect("the object"),
            "the sweep deleted a re-created dataset's object: {key}"
        );
    }
    let (_, completed) = event_state(database.pool(), &version).await;
    assert!(completed, "the re-created dataset event was not completed");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at an empty, disposable Postgres"]
async fn a_shared_dataset_keeps_its_ladder_cache() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name an empty, disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let _sweep = SWEEP.lock().await;
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "catalog", &migrations::available())
        .await
        .expect("the catalog migrations");
    reset(database.pool()).await;
    let catalog = PgDatasetCatalog::new(database.pool().clone());
    let dataset = record(b"sweep-shared", "shared.csv");
    let version = dataset.summary.data_version.to_string();
    let objects = MemoryObjects::default();
    let keys = store_keys(&objects, &dataset).await;
    catalog
        .insert(profile("sweep-shared-a"), dataset.clone())
        .await
        .expect("the first row");
    catalog
        .insert(profile("sweep-shared-b"), dataset)
        .await
        .expect("the second row");
    catalog
        .archive(
            profile("sweep-shared-a"),
            version.clone(),
            "2026-11-20T00:00:00Z".to_owned(),
        )
        .await
        .expect("archive");
    catalog
        .erase(profile("sweep-shared-a"), version.clone())
        .await
        .expect("erase");

    let swept = object_deletions::sweep_once(database.pool(), &objects)
        .await
        .expect("the shared sweep");
    assert!(swept >= 1);
    for key in &keys {
        assert!(
            objects.exists(key).await.expect("the object"),
            "{key} was deleted while another profile owns the dataset"
        );
    }
    let (_, completed) = event_state(database.pool(), &version).await;
    assert!(completed, "the shared event was not completed");
}
