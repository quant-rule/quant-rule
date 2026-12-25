//! Regression tests for the deferred object-deletion sweep.
//!
//! The fast tier cannot reach Postgres, so the recreated-run case is ignored
//! unless `QR_TEST_DATABASE_URL` names a disposable database.

use quantrule_api::{Digest, ProfileId};
use quantrule_evidence_service::migrations;
use quantrule_evidence_service::object_deletions::sweep_once;
use quantrule_evidence_service::object_locks::{ObjectLocks, PgObjectLocks};
use quantrule_evidence_service::postgres::PgRunStore;
use quantrule_evidence_service::reconcile::release_citations_all;
use quantrule_evidence_service::releases::{CitationKind, CitationRelease, ReferenceReleaseLog};
use quantrule_evidence_service::runs::{ClaimOutcome, RunEraseOutcome, RunStore, derive};
use quantrule_evidence_service::stage::PgStageStore;
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::adapters::memory::MemoryObjects;
use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in as apply};
use quantrule_runtime::client::MemoryDataClient;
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
    let run_id = derive(
        &data_version,
        &config_hash,
        "model:price-core@2026-12-12",
        &image,
    );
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
                model_version: "model:price-core@2026-12-12".to_owned(),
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
             (profile_id, kind, record_id, action, reason, bytes, object_keys, created_at)
         VALUES ($1, 'run', $2, 'erase', 'operator.erase', 0, $3,
                 now() - interval '1 hour')",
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

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn a_legacy_shared_artifact_key_is_never_deleted() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "runs", &migrations::available())
        .await
        .expect("the evidence migrations");
    let profile = ProfileId::parse("legacy-shared-key").expect("profile");
    let record_id = "legacy-shared-key-run";
    let blob = Digest::sha256(b"legacy-shared-key-blob");
    let key = RunManifest::legacy_blob_key(&blob);
    sqlx::query(
        "INSERT INTO runs.retention_events
             (profile_id, kind, record_id, action, reason, bytes, object_keys, created_at)
         VALUES ($1, 'run', $2, 'erase', 'operator.erase', 0, $3,
                 now() - interval '1 hour')",
    )
    .bind(profile.as_str())
    .bind(record_id)
    .bind(vec![key.clone()])
    .execute(database.pool())
    .await
    .expect("the legacy erase event");

    let objects = MemoryObjects::default();
    objects
        .store(&key, b"shared-with-data".to_vec())
        .await
        .expect("the legacy object");
    sweep_once(database.pool(), &objects)
        .await
        .expect("the legacy sweep");
    assert!(
        objects.exists(&key).await.expect("the object exists"),
        "the sweep deleted a legacy shared artifact key"
    );
    let pending: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM runs.retention_events
          WHERE record_id = $1 AND objects_deleted_at IS NULL",
    )
    .bind(record_id)
    .fetch_one(database.pool())
    .await
    .expect("the legacy event state");
    assert_eq!(pending.0, 0, "the legacy event was not completed");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn a_recent_blob_deletion_waits_for_the_grace_window() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "runs", &migrations::available())
        .await
        .expect("the evidence migrations");
    let profile = ProfileId::parse("grace-window-run").expect("profile");
    let record_id = "grace-window-object-run";
    let blob = Digest::sha256(b"grace-window-blob");
    let key = RunManifest::blob_key(&blob);
    sqlx::query(
        "INSERT INTO runs.retention_events
             (profile_id, kind, record_id, action, reason, bytes, object_keys)
         VALUES ($1, 'run', $2, 'erase', 'operator.erase', 0, $3)",
    )
    .bind(profile.as_str())
    .bind(record_id)
    .bind(vec![key.clone()])
    .execute(database.pool())
    .await
    .expect("the recent erase event");

    let objects = MemoryObjects::default();
    objects
        .store(&key, b"recently-published".to_vec())
        .await
        .expect("the recent object");
    sweep_once(database.pool(), &objects)
        .await
        .expect("the grace sweep");
    assert!(
        objects.exists(&key).await.expect("the object exists"),
        "the sweep deleted a blob inside the publish grace window"
    );
    let pending: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM runs.retention_events
          WHERE record_id = $1 AND objects_deleted_at IS NULL",
    )
    .bind(record_id)
    .fetch_one(database.pool())
    .await
    .expect("the grace event state");
    assert_eq!(pending.0, 1, "the grace window completed the event early");

    sqlx::query(
        "UPDATE runs.retention_events
            SET created_at = now() - interval '1 hour'
          WHERE record_id = $1",
    )
    .bind(record_id)
    .execute(database.pool())
    .await
    .expect("the aged event");
    sweep_once(database.pool(), &objects)
        .await
        .expect("the aged sweep");
    assert!(
        !objects.exists(&key).await.expect("the object exists"),
        "the aged blob was not deleted"
    );
    let pending: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM runs.retention_events
          WHERE record_id = $1 AND objects_deleted_at IS NULL",
    )
    .bind(record_id)
    .fetch_one(database.pool())
    .await
    .expect("the aged event state");
    assert_eq!(pending.0, 0, "the aged event was not completed");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn an_erased_run_writes_a_citation_release_tombstone() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "runs", &migrations::available())
        .await
        .expect("the evidence migrations");
    let store = PgRunStore::new(database.pool().clone());
    let profile = ProfileId::parse("citation-release-run").expect("profile");
    let data_version = Digest::sha256(b"citation-release-data");
    let config_hash = Digest::sha256(b"citation-release-config");
    let image = Digest::sha256(b"citation-release-image");
    let run_id = derive(
        &data_version,
        &config_hash,
        "model:price-core@2026-12-12",
        &image,
    );
    let run_id_text = run_id.to_string();
    store
        .submit(
            profile.clone(),
            NewRun {
                run_id: run_id.clone(),
                lineage: Vec::new(),
                config_id: "cfg_citation_release".to_owned(),
                data_version,
                config_hash,
                model_version: "model:price-core@2026-12-12".to_owned(),
                image_digest: image,
                model_artifact_id: None,
                owner: profile.as_str().to_owned(),
                submitted_at: "2026-12-03T00:00:00Z".to_owned(),
            },
        )
        .await
        .expect("the citation run");
    let ClaimOutcome::Claimed(claimed) = store
        .claim(
            run_id_text.clone(),
            "citation-release-worker".to_owned(),
            None,
        )
        .await
        .expect("the citation claim")
    else {
        panic!("the citation run was not claimed");
    };
    store
        .fail(
            run_id_text.clone(),
            claimed.lease_term,
            "the citation run failed".to_owned(),
            Vec::new(),
        )
        .await
        .expect("the citation failure");
    store
        .archive(
            profile.clone(),
            run_id_text.clone(),
            "2026-12-03T00:00:00Z".to_owned(),
        )
        .await
        .expect("the citation archive");

    let citation = CitationRelease {
        profile: profile.clone(),
        kind: CitationKind::Stage,
        artifact_id: Digest::sha256(b"citation-release-artifact"),
        reference_id: format!("run:{run_id_text}"),
    };
    assert!(
        matches!(
            store
                .erase_with_citations(profile.clone(), run_id_text.clone(), vec![citation.clone()],)
                .await
                .expect("the citation erase"),
            RunEraseOutcome::Erased(_)
        ),
        "the citation run was not erased"
    );

    let pending = store
        .pending_citations()
        .await
        .expect("the pending citations");
    assert!(
        pending.iter().any(|row| row == &citation),
        "the erase did not write the citation tombstone"
    );
    let closed = PgDatabase::connect(&url)
        .await
        .expect("the closed Postgres pool");
    closed.pool().close().await;
    let failing_stages = PgStageStore::new(closed.pool().clone());
    assert!(
        release_citations_all(&store, Some(&failing_stages), None)
            .await
            .is_err(),
        "a stage citation release against a closed pool succeeded"
    );
    let pending = store
        .pending_citations()
        .await
        .expect("the failed stage citations");
    assert!(
        pending.iter().any(|row| row == &citation),
        "the failed stage release was confirmed"
    );

    let stages = PgStageStore::new(database.pool().clone());
    let released = release_citations_all(&store, Some(&stages), None)
        .await
        .expect("the citation release sweep");
    assert!(released >= 1, "the citation sweep released nothing");
    let pending = store
        .pending_citations()
        .await
        .expect("the confirmed citations");
    assert!(
        !pending.iter().any(|row| row == &citation),
        "the citation tombstone remained pending"
    );

    let signal = CitationRelease {
        profile,
        kind: CitationKind::Signal,
        artifact_id: Digest::sha256(b"citation-release-signal"),
        reference_id: format!("run:{run_id_text}"),
    };
    store
        .record_citation(signal.clone())
        .await
        .expect("the signal tombstone");
    assert!(
        release_citations_all(&store, None, None).await.is_err(),
        "a signal citation release without a data client succeeded"
    );
    let pending = store
        .pending_citations()
        .await
        .expect("the failed signal citations");
    assert!(
        pending.iter().any(|row| row == &signal),
        "the failed signal release was confirmed"
    );
    let data = MemoryDataClient::default();
    release_citations_all(&store, None, Some(&data))
        .await
        .expect("the signal release retry");
    let pending = store
        .pending_citations()
        .await
        .expect("the released signal citations");
    assert!(
        !pending.iter().any(|row| row == &signal),
        "the signal tombstone remained pending"
    );
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn an_erase_event_names_every_term_manifest_and_the_sweep_removes_them() {
    use quantrule_api::ArtifactRef;
    use quantrule_evidence_service::runs::RunArchiveOutcome;

    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "runs", &migrations::available())
        .await
        .expect("the evidence migrations");
    let store = PgRunStore::new(database.pool().clone());
    let profile = ProfileId::parse("erase-term-manifest").expect("profile");
    let data_version = Digest::sha256(b"erase-term-manifest-data");
    let config_hash = Digest::sha256(b"erase-term-manifest-config");
    let image = Digest::sha256(b"erase-term-manifest-image");
    let run_id = derive(
        &data_version,
        &config_hash,
        "model:price-core@2026-12-12",
        &image,
    );
    let run_id_text = run_id.to_string();

    sqlx::query("DELETE FROM runs.retention_events WHERE profile_id = $1 AND record_id = $2")
        .bind(profile.as_str())
        .bind(&run_id_text)
        .execute(database.pool())
        .await
        .expect("the old erase events");
    sqlx::query("DELETE FROM runs.submissions WHERE run_id = $1")
        .bind(&run_id_text)
        .execute(database.pool())
        .await
        .expect("the old submissions");
    sqlx::query("DELETE FROM runs.runs WHERE run_id = $1")
        .bind(&run_id_text)
        .execute(database.pool())
        .await
        .expect("the old run");

    store
        .submit(
            profile.clone(),
            NewRun {
                run_id: run_id.clone(),
                lineage: Vec::new(),
                config_id: "cfg_erase_term".to_owned(),
                data_version,
                config_hash,
                model_version: "model:price-core@2026-12-12".to_owned(),
                image_digest: image,
                model_artifact_id: None,
                owner: profile.as_str().to_owned(),
                submitted_at: "2026-12-05T00:00:00Z".to_owned(),
            },
        )
        .await
        .expect("the term-manifest run");

    let ClaimOutcome::Claimed(first) = store
        .claim(run_id_text.clone(), "erase-term-worker".to_owned(), None)
        .await
        .expect("the first claim")
    else {
        panic!("the queued run was not claimed");
    };
    let ClaimOutcome::Claimed(second) = store
        .claim(
            run_id_text.clone(),
            "erase-term-worker".to_owned(),
            Some(first.lease_term),
        )
        .await
        .expect("the continuation claim")
    else {
        panic!("the same-holder continuation was not claimed");
    };
    let term = second.lease_term;
    assert_eq!(term, first.lease_term + 1);

    let artifact_bytes = b"{\"term-manifest\":true}".to_vec();
    let artifact = ArtifactRef {
        name: "results.json".to_owned(),
        bytes: artifact_bytes.len() as u64,
        sha256: Digest::sha256(&artifact_bytes),
    };
    store
        .computed(
            run_id_text.clone(),
            term,
            Digest::sha256(b"erase-term-manifest-digest"),
            vec![artifact.clone()],
            Vec::new(),
        )
        .await
        .expect("the computed term");
    store
        .fail(
            run_id_text.clone(),
            term,
            "the term run failed".to_owned(),
            Vec::new(),
        )
        .await
        .expect("the failed term");
    let RunArchiveOutcome::Archived(_) = store
        .archive(
            profile.clone(),
            run_id_text.clone(),
            "2026-12-05T01:00:00Z".to_owned(),
        )
        .await
        .expect("the archive")
    else {
        panic!("the failed run was not archived");
    };

    let objects = MemoryObjects::default();
    let manifest_keys = RunManifest::keys(&run_id_text, term);
    for key in &manifest_keys {
        objects
            .store(key, b"manifest".to_vec())
            .await
            .expect("the term manifest");
    }
    let blob_key = RunManifest::blob_key(&artifact.sha256);
    objects
        .store(&blob_key, artifact_bytes.clone())
        .await
        .expect("the artifact blob");

    let RunEraseOutcome::Erased(receipt) = store
        .erase(profile.clone(), run_id_text.clone())
        .await
        .expect("the erase")
    else {
        panic!("the archived run was not erased");
    };
    assert!(receipt.removed_run);
    assert!(receipt.deferred_objects);

    let event: (Vec<String>,) = sqlx::query_as(
        "SELECT object_keys FROM runs.retention_events
          WHERE profile_id = $1 AND record_id = $2 AND action = 'erase'
          ORDER BY event_id DESC LIMIT 1",
    )
    .bind(profile.as_str())
    .bind(&run_id_text)
    .fetch_one(database.pool())
    .await
    .expect("the erase event");
    for key in &manifest_keys {
        assert!(
            event.0.contains(key),
            "the erase event omitted the manifest key {key}"
        );
    }
    assert!(
        event.0.contains(&blob_key),
        "the erase event omitted the blob key"
    );

    sqlx::query(
        "UPDATE runs.retention_events
            SET created_at = now() - interval '1 hour'
          WHERE profile_id = $1 AND record_id = $2",
    )
    .bind(profile.as_str())
    .bind(&run_id_text)
    .execute(database.pool())
    .await
    .expect("the aged event");
    sweep_once(database.pool(), &objects)
        .await
        .expect("the aged sweep");
    for key in &manifest_keys {
        assert!(
            !objects.exists(key).await.expect("the manifest exists"),
            "the sweep left the manifest key {key}"
        );
    }
    assert!(
        !objects.exists(&blob_key).await.expect("the blob exists"),
        "the sweep left the blob key"
    );
    let pending: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM runs.retention_events
          WHERE profile_id = $1 AND record_id = $2 AND action = 'erase'
            AND objects_deleted_at IS NULL",
    )
    .bind(profile.as_str())
    .bind(&run_id_text)
    .fetch_one(database.pool())
    .await
    .expect("the event state");
    assert_eq!(pending.0, 0, "the term-manifest event was not completed");

    sqlx::query("DELETE FROM runs.retention_events WHERE profile_id = $1 AND record_id = $2")
        .bind(profile.as_str())
        .bind(&run_id_text)
        .execute(database.pool())
        .await
        .expect("the erase-event cleanup");
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn the_object_lock_serializes_the_sweep_with_a_new_artifact_commit() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "runs", &migrations::available())
        .await
        .expect("the evidence migrations");
    let pool = database.pool().clone();
    let old_record = "object-lock-race-erased";
    let blob = Digest::sha256(b"object-lock-race-blob");
    let key = RunManifest::blob_key(&blob);
    sqlx::query("DELETE FROM runs.retention_events WHERE record_id = $1")
        .bind(old_record)
        .execute(&pool)
        .await
        .expect("the previous race event cleanup");
    sqlx::query(
        "INSERT INTO runs.retention_events
             (profile_id, kind, record_id, action, reason, bytes, object_keys, created_at)
         VALUES ('object-lock-race-old', 'run', $1, 'erase', 'operator.erase', 0, $2,
                 now() - interval '1 hour')",
    )
    .bind(old_record)
    .bind(vec![key.clone()])
    .execute(&pool)
    .await
    .expect("the old deletion event");

    let objects = MemoryObjects::default();
    objects
        .store(&key, b"shared-blob".to_vec())
        .await
        .expect("the content-addressed blob");
    let locks = PgObjectLocks::new(pool.clone());
    let guard = locks
        .lock_keys(std::slice::from_ref(&key))
        .await
        .expect("the object lock");
    let sweep_pool = pool.clone();
    let sweep_objects = objects.clone();
    let mut sweep = tokio::spawn(async move { sweep_once(&sweep_pool, &sweep_objects).await });
    assert!(
        tokio::time::timeout(std::time::Duration::from_millis(200), &mut sweep)
            .await
            .is_err(),
        "the sweep must wait on the object lock before its owner check"
    );
    assert!(
        objects.exists(&key).await.expect("the blob still exists"),
        "the locked sweep deleted the blob before the owner recheck"
    );

    let store = PgRunStore::new(pool.clone());
    let owner = ProfileId::parse("object-lock-race-new").expect("profile");
    let data_version = Digest::sha256(b"object-lock-race-data");
    let config_hash = Digest::sha256(b"object-lock-race-config");
    let image = Digest::sha256(b"object-lock-race-image");
    let run_id = derive(
        &data_version,
        &config_hash,
        "model:price-core@2026-12-12",
        &image,
    );
    let run_id_text = run_id.to_string();
    sqlx::query("DELETE FROM runs.retention_events WHERE record_id = $1")
        .bind(&run_id_text)
        .execute(&pool)
        .await
        .expect("the previous new-run event cleanup");
    store
        .submit(
            owner.clone(),
            NewRun {
                run_id: run_id.clone(),
                lineage: Vec::new(),
                config_id: "cfg_object_lock".to_owned(),
                data_version,
                config_hash,
                model_version: "model:price-core@2026-12-12".to_owned(),
                image_digest: image,
                model_artifact_id: None,
                owner: owner.as_str().to_owned(),
                submitted_at: "2026-12-03T00:00:00Z".to_owned(),
            },
        )
        .await
        .expect("the racing run");
    let ClaimOutcome::Claimed(claimed) = store
        .claim(run_id_text.clone(), "object-lock-worker".to_owned(), None)
        .await
        .expect("the racing run claim")
    else {
        panic!("the racing run was not claimed");
    };
    let artifact = quantrule_api::ArtifactRef {
        name: "results.json".to_owned(),
        bytes: 11,
        sha256: blob.clone(),
    };
    store
        .computed(
            run_id_text.clone(),
            claimed.lease_term,
            Digest::sha256(b"object-lock-race-digest"),
            vec![artifact],
            Vec::new(),
        )
        .await
        .expect("the racing run artifact commit");

    drop(guard);
    let swept = tokio::time::timeout(std::time::Duration::from_secs(5), sweep)
        .await
        .expect("the sweep finished after the lock was released")
        .expect("the sweep task joined")
        .expect("the sweep result");
    assert!(swept >= 1, "the pending retention event was not drained");
    assert!(
        objects.exists(&key).await.expect("the blob survives"),
        "the sweep deleted a blob owned by the newly committed run"
    );
    let pending: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM runs.retention_events
          WHERE record_id = $1 AND objects_deleted_at IS NULL",
    )
    .bind(old_record)
    .fetch_one(&pool)
    .await
    .expect("the event state");
    assert_eq!(
        pending.0, 0,
        "the old event was not completed after the recheck"
    );
    sqlx::query("DELETE FROM runs.retention_events WHERE record_id = $1")
        .bind(old_record)
        .execute(&pool)
        .await
        .expect("the race event cleanup");
}
