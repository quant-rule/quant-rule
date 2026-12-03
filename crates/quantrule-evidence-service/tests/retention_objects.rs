//! Regression tests for the deferred object-deletion sweep.
//!
//! The fast tier cannot reach Postgres, so the recreated-run case is ignored
//! unless `QR_TEST_DATABASE_URL` names a disposable database.

use quantrule_api::{Digest, ProfileId};
use quantrule_evidence_service::migrations;
use quantrule_evidence_service::object_deletions::sweep_once;
use quantrule_evidence_service::postgres::PgRunStore;
use quantrule_evidence_service::runs::{RunStore, derive};
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::adapters::memory::MemoryObjects;
use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in as apply};
use quantrule_service_api::{NewRun, RunManifest};

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn a_recreated_run_keeps_its_manifest_and_blob() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "runs", &migrations::available())
        .await
        .expect("the evidence migrations");
    let store = PgRunStore::new(database.pool().clone());
    let profile = ProfileId::parse("recreated-object-run").expect("profile");
    let data_version = Digest::sha256(b"recreated-object-data");
    let config_hash = Digest::sha256(b"recreated-object-config");
    let image = Digest::sha256(b"recreated-object-image");
    let run_id = derive(&data_version, &config_hash, "M1.0", &image);
    let run_id_text = run_id.to_string();
    store
        .submit(
            profile.clone(),
            NewRun {
                run_id: run_id.clone(),
                lineage: Vec::new(),
                config_id: "cfg_recreated".to_owned(),
                data_version,
                config_hash,
                model_version: "M1.0".to_owned(),
                image_digest: image,
                model_artifact_id: None,
                owner: profile.as_str().to_owned(),
                submitted_at: "2026-12-03T00:00:00Z".to_owned(),
            },
        )
        .await
        .expect("the recreated run");

    let blob = Digest::sha256(b"recreated-object-blob");
    let keys = vec![RunManifest::key(&run_id_text), RunManifest::blob_key(&blob)];
    sqlx::query(
        "INSERT INTO runs.retention_events
             (profile_id, kind, record_id, action, reason, bytes, object_keys)
         VALUES ($1, 'run', $2, 'erase', 'operator.erase', 0, $3)",
    )
    .bind(profile.as_str())
    .bind(&run_id_text)
    .bind(&keys)
    .execute(database.pool())
    .await
    .expect("the old erase event");

    let objects = MemoryObjects::default();
    for key in &keys {
        objects
            .store(key, b"still-owned".to_vec())
            .await
            .expect("the owned object");
    }
    sweep_once(database.pool(), &objects)
        .await
        .expect("the object sweep");

    for key in &keys {
        assert!(
            objects.exists(key).await.expect("the object exists"),
            "the sweep deleted a recreated run's {key}"
        );
    }
    let pending: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM runs.retention_events
          WHERE record_id = $1 AND objects_deleted_at IS NULL",
    )
    .bind(&run_id_text)
    .fetch_one(database.pool())
    .await
    .expect("the event state");
    assert_eq!(pending.0, 0, "the recreated-run event was not completed");
}
