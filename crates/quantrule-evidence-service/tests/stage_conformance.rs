//! The shared `StageStore` conformance suite.
//!
//! The same contract runs against the memory store and, when
//! `QR_TEST_DATABASE_URL` names a disposable Postgres, the Postgres store. The
//! suite asserts the store contract, not a SQL dialect: content addressing,
//! idempotent creation, profile scoping, listing order, claim and attempt
//! semantics, complete/fail/cancel transitions, and artifact ordering.
//!
//! `conformance` holds the ordered contract phases, the retention and object
//! cases, and the fixtures shared by both.

mod conformance;

use quantrule_evidence_service::migrations;
use quantrule_evidence_service::stage::{MemoryStages, PgStageGate, PgStageStore, StageGate};

use conformance::{SWEEP, a_cited_stage_survives_retention, run_conformance, token};

#[tokio::test]
async fn the_memory_stage_store_conforms() {
    let store = MemoryStages::default();
    run_conformance(&store, &token()).await;
    a_cited_stage_survives_retention(&store, &token()).await;
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn the_postgres_stage_store_conforms() {
    use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in as apply};

    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let _sweep = SWEEP.lock().await;
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "runs", &migrations::available())
        .await
        .expect("the evidence migrations");
    let store = PgStageStore::new(database.pool().clone());
    run_conformance(&store, &token()).await;
    a_cited_stage_survives_retention(&store, &token()).await;

    // Two replicas share the database but not the session. The second gate
    // must wait for the first, which is the cross-replica exclusion the
    // recording and retention paths rely on.
    let first = PgStageGate::new(database.pool().clone());
    let second = PgStageGate::new(database.pool().clone());
    let held = first.lock().await.expect("the first gate");
    let waiting = tokio::spawn(async move {
        let guard = second.lock().await.expect("the second gate");
        guard.release().await.expect("the second release");
    });
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    assert!(!waiting.is_finished(), "the second replica took the gate");
    held.release().await.expect("the first release");
    waiting.await.expect("the second gate task");
}
