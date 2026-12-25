//! Durable simulation mark-mirror deletion and sweep against Postgres.
//!
//! The fast gate exercises the memory store; this opt-in target runs when
//! `QR_TEST_DATABASE_URL` names a disposable Postgres database.

use std::collections::BTreeMap;

use quantrule_api::{Digest, ProfileId};
use quantrule_runtime::adapters::memory::MemoryObjects;
use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in};
use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, StoreError};
use quantrule_simulation::{CheckConfig, Control, OracleSpec, WindowSpec};
use quantrule_simulation_service::migrations;
use quantrule_simulation_service::postgres::PgSimulationStore;
use quantrule_simulation_service::records::NewSimulation;
use quantrule_simulation_service::retention::{object_keys, sweep_once};
use quantrule_simulation_service::store::{EraseOutcome, SimulationStore};

fn profile() -> ProfileId {
    ProfileId::parse("retention-sweep").expect("the test profile")
}

fn new_run(sim_id: &str) -> NewSimulation {
    NewSimulation {
        sim_id: sim_id.to_owned(),
        premise: "erase leaves no mark mirror".to_owned(),
        bundle: Digest::sha256(b"retention-bundle"),
        inputs: "unspecified".to_owned(),
        inputs_digest: Digest::sha256(b"retention-inputs"),
        seed: 0,
        criteria: "min_events=30".to_owned(),
        data_version: "fixture".to_owned(),
        model_version: "model:price-core@2026-12-25".to_owned(),
        registry_version: "2026-12-25.1".to_owned(),
        partition: "strategy_dev".to_owned(),
        window_spec: WindowSpec {
            event_codes: vec![149],
            window_bars: 400,
            candidate_zone: (0, 200),
            max_windows: 3,
            min_windows: 1,
            seed: 0,
            overlap_bars: 0,
            from_ts: None,
            to_ts: None,
        },
        oracle_spec: OracleSpec {
            horizon_bars: 60,
            target_atr: 2.0,
            stop_atr: 1.0,
            bad_stop_atr: 1.5,
            bad_target_atr: 1.0,
            entry_offset_max: 2,
        },
        check_config: CheckConfig {
            run_id: sim_id.to_owned(),
            event_code: 149,
            from: 0,
            to: i64::MAX,
            from_text: "2018-01-01".to_owned(),
            to_text: "2022-12-31".to_owned(),
            horizon_bars: 20,
            confirmation_bars: 0,
            cost_bps: 6.0,
            control: Control::Event,
            sides: BTreeMap::new(),
        },
        created_at: "2026-11-22T00:00:00Z".to_owned(),
    }
}

struct FailingObjects;

impl ObjectStore for FailingObjects {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, _key: &str, _bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        Box::pin(async { Ok(()) })
    }

    fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        let key = key.to_owned();
        Box::pin(async move { Err(StoreError::missing(&key)) })
    }

    fn exists(&self, _key: &str) -> BoxFuture<Result<bool, StoreError>> {
        Box::pin(async { Ok(false) })
    }

    fn delete(&self, _key: &str) -> BoxFuture<Result<(), StoreError>> {
        Box::pin(async { Err(StoreError("the object store is down".to_owned())) })
    }
}

async fn reset(pool: &sqlx::PgPool, sim_id: &str) {
    sqlx::query("DELETE FROM simulation.runs WHERE sim_id = $1")
        .bind(sim_id)
        .execute(pool)
        .await
        .expect("the run cleanup");
    sqlx::query("DELETE FROM simulation.retention_events WHERE record_id = $1")
        .bind(sim_id)
        .execute(pool)
        .await
        .expect("the event cleanup");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn a_recreated_run_keeps_its_mark_mirrors_during_the_sweep() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply_migrations_in(database.pool(), "simulation", &migrations::available())
        .await
        .expect("the simulation migrations");
    let pool = database.pool().clone();
    let store = PgSimulationStore::new(pool.clone());
    let sim_id = "sim_pg_retention_recreated";
    reset(&pool, sim_id).await;
    store
        .create(profile(), new_run(sim_id))
        .await
        .expect("the simulation run");
    store
        .archive(
            profile(),
            sim_id.to_owned(),
            "2026-11-22T00:00:00Z".to_owned(),
        )
        .await
        .expect("the archive");
    let EraseOutcome::Erased(receipt) = store
        .erase(profile(), sim_id.to_owned())
        .await
        .expect("the erase")
    else {
        panic!("the archived simulation was not erased");
    };
    store
        .create(profile(), new_run(sim_id))
        .await
        .expect("the re-created simulation run");
    let objects = MemoryObjects::default();
    for key in &receipt.object_keys {
        objects
            .store(key, b"live mirror".to_vec())
            .await
            .expect("the re-created mirror");
    }
    assert_eq!(
        sweep_once(&pool, &objects).await.expect("the owner sweep"),
        1
    );
    for key in &receipt.object_keys {
        assert!(
            objects.exists(key).await.expect("the mirror exists"),
            "the sweep deleted a re-created run's mirror: {key}"
        );
    }
    let completed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM simulation.retention_events
          WHERE record_id = $1 AND object_keys IS NOT NULL AND objects_deleted_at IS NOT NULL",
    )
    .bind(sim_id)
    .fetch_one(&pool)
    .await
    .expect("the completed count");
    assert_eq!(completed, 1, "the re-created event was not completed");
    reset(&pool, sim_id).await;
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn the_postgres_erase_tombstone_survives_a_failed_delete_and_the_sweep_completes_it() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply_migrations_in(database.pool(), "simulation", &migrations::available())
        .await
        .expect("the simulation migrations");
    let pool = database.pool().clone();
    let store = PgSimulationStore::new(pool.clone());
    let sim_id = "sim_pg_retention_sweep";
    reset(&pool, sim_id).await;
    store
        .create(profile(), new_run(sim_id))
        .await
        .expect("the simulation run");
    store
        .archive(
            profile(),
            sim_id.to_owned(),
            "2026-11-22T00:00:00Z".to_owned(),
        )
        .await
        .expect("the archive");
    let EraseOutcome::Erased(receipt) = store
        .erase(profile(), sim_id.to_owned())
        .await
        .expect("the erase")
    else {
        panic!("the archived simulation was not erased");
    };
    assert_eq!(receipt.object_keys, object_keys(sim_id));

    let objects = MemoryObjects::default();
    for key in &receipt.object_keys {
        objects
            .store(key, b"mirror".to_vec())
            .await
            .expect("the mirror");
    }
    // Simulate a crash or an object-store failure before the route deletes the
    // mirrors: the event is durable and still pending.
    assert_eq!(
        sweep_once(&pool, &FailingObjects)
            .await
            .expect("the failing sweep"),
        0
    );
    let pending: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM simulation.retention_events
          WHERE record_id = $1 AND object_keys IS NOT NULL AND objects_deleted_at IS NULL",
    )
    .bind(sim_id)
    .fetch_one(&pool)
    .await
    .expect("the pending count");
    assert_eq!(pending, 1, "a failed delete confirmed the event");

    assert_eq!(
        sweep_once(&pool, &objects).await.expect("the retry sweep"),
        1
    );
    for key in &receipt.object_keys {
        assert!(
            !objects.exists(key).await.expect("the mirror exists"),
            "the sweep left a mark mirror: {key}"
        );
    }
    let completed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM simulation.retention_events
          WHERE record_id = $1 AND object_keys IS NOT NULL AND objects_deleted_at IS NOT NULL",
    )
    .bind(sim_id)
    .fetch_one(&pool)
    .await
    .expect("the completed count");
    assert_eq!(completed, 1, "the sweep did not mark the event complete");
    reset(&pool, sim_id).await;
}
