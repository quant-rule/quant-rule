//! Retention, citation, and object-sweep cases for the stage store.
//!
//! The cited-stage case runs against both stores; the Postgres cases exercise
//! the shared-blob sweep and the TTL deletion event. They are ignored in the
//! fast gate because they need `QR_TEST_DATABASE_URL`.

use quantrule_api::StageKind;
use quantrule_evidence_service::migrations;
use quantrule_evidence_service::stage::{
    PgStageStore, StageClaimOutcome, StageDeleteOutcome, StageStore,
};
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::adapters::memory::MemoryObjects;

use super::support::{SWEEP, artifacts, new_run, owned, profile, token};

pub(crate) async fn a_cited_stage_survives_retention(store: &dyn StageStore, token: &str) {
    let alpha = profile("cited", token);
    let run = owned(
        new_run(token, "cited", StageKind::Model, "2020-01-01T00:00:00Z"),
        &alpha,
    );
    let created = store
        .create(alpha.clone(), run)
        .await
        .expect("the cited stage");
    let id = created.record().stage_run_id.clone();
    let StageClaimOutcome::Claimed(claimed) = store
        .claim(id.to_string(), "cited-worker".to_owned(), None)
        .await
        .expect("the cited claim")
    else {
        panic!("the cited stage was not claimed");
    };
    let artifact = artifacts();
    store
        .complete(id.to_string(), claimed.lease_term, artifact.clone())
        .await
        .expect("the cited completion");
    store
        .add_artifact_reference(
            alpha.clone(),
            artifact.artifact_id.clone(),
            "signal:cited".to_owned(),
            quantrule_service_api::StageArtifactReferenceKind::Signal,
        )
        .await
        .expect("the cited reference");

    let expiry = store
        .purge_expired("2026-01-01T00:00:00Z")
        .await
        .expect("the cited retention");
    assert!(
        !expiry.stages.iter().any(|stage| stage.stage_run_id == id),
        "retention removed a cited stage"
    );
    assert!(
        store
            .get(alpha.clone(), id.to_string())
            .await
            .expect("the cited read")
            .is_some(),
        "the cited stage vanished"
    );

    store
        .release_artifact_reference(
            alpha.clone(),
            artifact.artifact_id.clone(),
            "signal:cited".to_owned(),
        )
        .await
        .expect("the cited release");
    let expiry = store
        .purge_expired("2026-01-01T00:00:00Z")
        .await
        .expect("the uncited retention");
    assert!(
        expiry.stages.iter().any(|stage| stage.stage_run_id == id),
        "retention kept an uncited stage"
    );
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn the_postgres_sweep_keeps_a_shared_stage_blob() {
    use quantrule_runtime::adapters::ObjectStore;
    use quantrule_runtime::adapters::memory::MemoryObjects;
    use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in as apply};
    use quantrule_service_api::StageManifest;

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
    let token = token();
    let owner = profile("shared-sweep", &token);
    let artifact = artifacts();

    let first = store
        .create(
            owner.clone(),
            owned(
                new_run(&token, "first", StageKind::Model, "2020-01-01T00:00:00Z"),
                &owner,
            ),
        )
        .await
        .expect("the first stage");
    let first_id = first.record().stage_run_id.clone();
    let StageClaimOutcome::Claimed(first_claim) = store
        .claim(first_id.to_string(), "shared-worker".to_owned(), None)
        .await
        .expect("the first claim")
    else {
        panic!("the first stage was not claimed");
    };
    store
        .complete(
            first_id.to_string(),
            first_claim.lease_term,
            artifact.clone(),
        )
        .await
        .expect("the first completion");

    let second = store
        .create(
            owner.clone(),
            owned(
                new_run(&token, "second", StageKind::Model, "2020-01-01T00:00:00Z"),
                &owner,
            ),
        )
        .await
        .expect("the second stage");
    let second_id = second.record().stage_run_id.clone();
    let StageClaimOutcome::Claimed(second_claim) = store
        .claim(second_id.to_string(), "shared-worker".to_owned(), None)
        .await
        .expect("the second claim")
    else {
        panic!("the second stage was not claimed");
    };
    store
        .complete(
            second_id.to_string(),
            second_claim.lease_term,
            artifact.clone(),
        )
        .await
        .expect("the second completion");

    let shared_key = StageManifest::blob_key(&artifact.files[0].sha256);
    let objects = MemoryObjects::default();
    objects
        .store(&shared_key, b"shared-stage-bytes".to_vec())
        .await
        .expect("the shared object");

    assert!(
        matches!(
            store.delete(owner.clone(), first_id.to_string()).await,
            Ok(StageDeleteOutcome::Deleted(_))
        ),
        "the first stage was not deleted"
    );
    sqlx::query(
        "UPDATE stage.retention_events
            SET created_at = now() - interval '1 hour'
          WHERE record_id = $1",
    )
    .bind(first_id.to_string())
    .execute(database.pool())
    .await
    .expect("the aged shared-stage event");
    let swept = quantrule_evidence_service::object_deletions::sweep_once(database.pool(), &objects)
        .await
        .expect("the object sweep");
    assert!(swept >= 1, "the pending event was not swept");
    assert!(
        objects
            .exists(&shared_key)
            .await
            .expect("the object exists"),
        "the sweep deleted a blob still owned by the second stage"
    );
    assert!(
        store
            .get(owner.clone(), second_id.to_string())
            .await
            .expect("the second stage read")
            .is_some(),
        "the second stage vanished"
    );
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn the_postgres_ttl_writes_an_object_deletion_event() {
    use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in as apply};
    use quantrule_service_api::StageManifest;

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
    let token = token();
    let owner = profile("ttl-event", &token);
    let artifact = artifacts();
    let stage = store
        .create(
            owner.clone(),
            owned(
                new_run(&token, "ttl", StageKind::Model, "2020-01-01T00:00:00Z"),
                &owner,
            ),
        )
        .await
        .expect("the ttl stage");
    let id = stage.record().stage_run_id.clone();
    let StageClaimOutcome::Claimed(claim) = store
        .claim(id.to_string(), "ttl-worker".to_owned(), None)
        .await
        .expect("the ttl claim")
    else {
        panic!("the ttl stage was not claimed");
    };
    store
        .complete(id.to_string(), claim.lease_term, artifact.clone())
        .await
        .expect("the ttl completion");

    let expiry = store
        .purge_expired("2026-01-01T00:00:00Z")
        .await
        .expect("the ttl retention");
    assert!(expiry.stages.iter().any(|stage| stage.stage_run_id == id));

    let keys: Option<(Vec<String>,)> = sqlx::query_as(
        "SELECT object_keys FROM stage.retention_events
          WHERE record_id = $1 ORDER BY event_id DESC LIMIT 1",
    )
    .bind(id.to_string())
    .fetch_optional(database.pool())
    .await
    .expect("the retention event");
    let keys = keys.expect("the TTL event was not written").0;
    sqlx::query(
        "UPDATE stage.retention_events
            SET created_at = now() - interval '1 hour'
          WHERE record_id = $1",
    )
    .bind(id.to_string())
    .execute(database.pool())
    .await
    .expect("the aged TTL event");
    assert!(
        keys.contains(&StageManifest::key(&id)),
        "the TTL event does not name the legacy stage manifest"
    );
    assert!(
        keys.contains(&StageManifest::term_key(&id, claim.lease_term)),
        "the TTL event does not name the live term manifest"
    );
    assert!(
        keys.iter().any(|key| key.starts_with("stages/blobs/")),
        "the TTL event does not name a stage blob"
    );

    #[derive(Clone, Copy)]
    struct FailingObjects;

    impl ObjectStore for FailingObjects {
        fn backend(&self) -> quantrule_runtime::adapters::Backend {
            quantrule_runtime::adapters::Backend::Filesystem
        }

        fn put(
            &self,
            _key: &str,
            _bytes: Vec<u8>,
        ) -> quantrule_runtime::adapters::BoxFuture<
            Result<(), quantrule_runtime::adapters::StoreError>,
        > {
            Box::pin(async { Ok(()) })
        }

        fn get(
            &self,
            key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<
            Result<Vec<u8>, quantrule_runtime::adapters::StoreError>,
        > {
            let key = key.to_owned();
            Box::pin(async move { Err(quantrule_runtime::adapters::StoreError::missing(&key)) })
        }

        fn exists(
            &self,
            _key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<
            Result<bool, quantrule_runtime::adapters::StoreError>,
        > {
            Box::pin(async { Ok(false) })
        }

        fn delete(
            &self,
            _key: &str,
        ) -> quantrule_runtime::adapters::BoxFuture<
            Result<(), quantrule_runtime::adapters::StoreError>,
        > {
            Box::pin(async {
                Err(quantrule_runtime::adapters::StoreError(
                    "the object store is down".to_owned(),
                ))
            })
        }
    }

    quantrule_evidence_service::object_deletions::sweep_once(database.pool(), &FailingObjects)
        .await
        .expect("the failed object sweep");
    let pending: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM stage.retention_events
          WHERE record_id = $1 AND objects_deleted_at IS NULL",
    )
    .bind(id.to_string())
    .fetch_one(database.pool())
    .await
    .expect("the pending event state");
    assert_eq!(pending.0, 1, "a failed object delete was confirmed");

    let retry = MemoryObjects::default();
    for key in &keys {
        retry
            .store(key, b"retry".to_vec())
            .await
            .expect("the retry object");
    }
    quantrule_evidence_service::object_deletions::sweep_once(database.pool(), &retry)
        .await
        .expect("the retry sweep");
    let pending: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM stage.retention_events
          WHERE record_id = $1 AND objects_deleted_at IS NULL",
    )
    .bind(id.to_string())
    .fetch_one(database.pool())
    .await
    .expect("the retried event state");
    assert_eq!(pending.0, 0, "the retry did not complete the event");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn the_postgres_shared_stage_ttl_writes_per_profile_events() {
    use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in as apply};
    use quantrule_service_api::StageManifest;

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
    let token = token();
    let alpha = profile("shared-ttl-alpha", &token);
    let beta = profile("shared-ttl-beta", &token);
    let first = owned(
        new_run(
            &token,
            "shared-ttl",
            StageKind::Model,
            "2020-01-01T00:00:00Z",
        ),
        &alpha,
    );
    let second = owned(
        new_run(
            &token,
            "shared-ttl",
            StageKind::Model,
            "2026-06-01T00:00:00Z",
        ),
        &beta,
    );
    let id = first.stage_run_id.clone();
    store
        .create(alpha.clone(), first)
        .await
        .expect("the early submission");
    store
        .create(beta.clone(), second)
        .await
        .expect("the fresh submission");
    let StageClaimOutcome::Claimed(claimed) = store
        .claim(id.to_string(), "shared-ttl-worker".to_owned(), None)
        .await
        .expect("the shared claim")
    else {
        panic!("the shared stage was not claimed");
    };
    let artifact = artifacts();
    store
        .complete(id.to_string(), claimed.lease_term, artifact.clone())
        .await
        .expect("the shared completion");

    let expiry = store
        .purge_expired("2026-01-01T00:00:00Z")
        .await
        .expect("the first retention pass");
    assert!(expiry.stages.is_empty());
    let events: Vec<(String, Vec<String>)> = sqlx::query_as(
        "SELECT profile_id, object_keys
           FROM stage.retention_events
          WHERE record_id = $1
          ORDER BY event_id",
    )
    .bind(id.to_string())
    .fetch_all(database.pool())
    .await
    .expect("the first retention events");
    assert_eq!(events.len(), 1, "the first expiry wrote one event");
    assert_eq!(events[0].0, alpha.as_str());
    assert!(
        events[0].1.is_empty(),
        "a shared submission's event named shared object keys"
    );
    assert!(
        store
            .get(beta.clone(), id.to_string())
            .await
            .expect("the beta read")
            .is_some(),
        "the fresh co-submitter vanished"
    );

    let expiry = store
        .purge_expired("2027-01-01T00:00:00Z")
        .await
        .expect("the second retention pass");
    assert_eq!(expiry.stages.len(), 1);
    let events: Vec<(String, Vec<String>)> = sqlx::query_as(
        "SELECT profile_id, object_keys
           FROM stage.retention_events
          WHERE record_id = $1
          ORDER BY event_id",
    )
    .bind(id.to_string())
    .fetch_all(database.pool())
    .await
    .expect("the second retention events");
    assert_eq!(events.len(), 2, "the last expiry omitted the beta event");
    assert_eq!(events[1].0, beta.as_str());
    assert!(
        events[1]
            .1
            .contains(&StageManifest::term_key(&id, claimed.lease_term)),
        "the last expiry event does not name the term manifest"
    );
    assert!(
        events[1]
            .1
            .contains(&StageManifest::blob_key(&artifact.files[0].sha256)),
        "the last expiry event does not name a stage blob"
    );
    assert!(
        store.get_any(id.to_string()).await.expect("read").is_none(),
        "the shared row survived the last expiry"
    );
}
