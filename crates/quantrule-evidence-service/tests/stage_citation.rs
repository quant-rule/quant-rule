//! A stage artifact cannot be cited after the stage is gone.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use quantrule_api::{
    ArtifactRef, Digest, ProfileId, StageArtifact, StageInput, StageKind, StageProvenance,
};
use quantrule_evidence_service::migrations;
use quantrule_evidence_service::stage::{
    MemoryStages, NewStageRun, PgStageStore, StageClaimOutcome, StageDeleteOutcome, StageStore,
};
use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in as apply};
use quantrule_service_api::StageArtifactReferenceKind;

fn token() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    format!(
        "{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    )
}

fn profile(token: &str) -> ProfileId {
    ProfileId::parse(&format!("stage-citation-{token}")).expect("a citation profile id")
}

fn new_run(token: &str, submitted_at: &str) -> NewStageRun {
    let data_version = Digest::sha256(format!("data-{token}").as_bytes());
    NewStageRun::new(
        StageKind::Model,
        "cfg_citation".to_owned(),
        StageInput::DataVersion {
            data_version: data_version.clone(),
        },
        StageProvenance {
            data_version,
            config_hash: Digest::sha256(format!("config-{token}").as_bytes()),
            model_version: "model:price-core@2026-12-12".to_owned(),
            image_digest: Digest::sha256(format!("image-{token}").as_bytes()),
        },
        "citation".to_owned(),
        submitted_at.to_owned(),
    )
}

fn artifact(token: &str) -> StageArtifact {
    StageArtifact::from_files(vec![ArtifactRef {
        name: "citation.txt".to_owned(),
        bytes: 5,
        sha256: Digest::sha256(format!("citation-{token}").as_bytes()),
    }])
    .expect("the citation artifact")
}

async fn a_missing_artifact_cannot_be_cited(store: &dyn StageStore, token: &str) {
    let owner = profile(token);
    let created = store
        .create(owner.clone(), new_run(token, "2020-01-01T00:00:00Z"))
        .await
        .expect("the cited stage");
    let id = created.record().stage_run_id.clone();
    let StageClaimOutcome::Claimed(claimed) = store
        .claim(id.to_string(), "citation-worker".to_owned(), None)
        .await
        .expect("the citation claim")
    else {
        panic!("the citation stage was not claimed");
    };
    let citation = artifact(token);
    store
        .complete(id.to_string(), claimed.lease_term, citation.clone())
        .await
        .expect("the citation completion");

    let missing = Digest::sha256(b"missing-stage-artifact");
    let references = store
        .add_artifact_reference(
            owner.clone(),
            missing,
            "run:missing".to_owned(),
            quantrule_service_api::StageArtifactReferenceKind::Run,
        )
        .await
        .expect("the missing citation");
    assert_eq!(references, 0, "a missing stage artifact was cited");

    let references = store
        .add_artifact_reference(
            owner.clone(),
            citation.artifact_id.clone(),
            "run:present".to_owned(),
            quantrule_service_api::StageArtifactReferenceKind::Run,
        )
        .await
        .expect("the present citation");
    assert_eq!(references, 1, "the present stage artifact was not counted");
    store
        .release_artifact_reference(
            owner.clone(),
            citation.artifact_id.clone(),
            "run:present".to_owned(),
        )
        .await
        .expect("the citation release");
    assert!(
        matches!(
            store.delete(owner.clone(), id.to_string()).await,
            Ok(StageDeleteOutcome::Deleted(_))
        ),
        "the uncited stage was not deleted"
    );
    let references = store
        .add_artifact_reference(
            owner,
            citation.artifact_id,
            "run:after-delete".to_owned(),
            quantrule_service_api::StageArtifactReferenceKind::Run,
        )
        .await
        .expect("the post-delete citation");
    assert_eq!(references, 0, "a deleted stage artifact was cited");
}

async fn completed_stage(store: &PgStageStore, token: &str) -> (ProfileId, String, StageArtifact) {
    let owner = profile(token);
    let created = store
        .create(owner.clone(), new_run(token, "2020-01-01T00:00:00Z"))
        .await
        .expect("the citation stage");
    let id = created.record().stage_run_id.to_string();
    let StageClaimOutcome::Claimed(claimed) = store
        .claim(id.clone(), "citation-worker".to_owned(), None)
        .await
        .expect("the citation claim")
    else {
        panic!("the citation stage was not claimed");
    };
    let artifact = artifact(token);
    store
        .complete(id.clone(), claimed.lease_term, artifact.clone())
        .await
        .expect("the citation completion");
    (owner, id, artifact)
}

#[tokio::test]
async fn the_memory_stage_store_refuses_a_post_delete_citation() {
    let store = MemoryStages::default();
    let token = token();
    a_missing_artifact_cannot_be_cited(&store, &token).await;
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn the_postgres_stage_store_refuses_a_post_delete_citation() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "runs", &migrations::available())
        .await
        .expect("the evidence migrations");
    let store = PgStageStore::new(database.pool().clone());
    let token = token();
    a_missing_artifact_cannot_be_cited(&store, &token).await;
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn a_citation_insert_and_stage_delete_serialize() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = PgDatabase::connect(&url).await.expect("the Postgres pool");
    apply(database.pool(), "runs", &migrations::available())
        .await
        .expect("the evidence migrations");
    let store = PgStageStore::new(database.pool().clone());
    let pool = database.pool().clone();

    // Insert first: hold the stage row lock and the uncommitted citation, then
    // start a real delete. The delete must wait; after the commit it must see
    // the citation and protect the stage.
    let (owner, id, artifact) = completed_stage(&store, &token()).await;
    let reference_id = format!("run:{id}");
    let mut insert = pool.begin().await.expect("the insert transaction");
    let exists: Option<(String,)> = sqlx::query_as(
        "SELECT r.artifact_id
           FROM stage.runs r
           JOIN stage.submissions s ON s.stage_run_id = r.stage_run_id
          WHERE s.profile_id = $1 AND r.artifact_id = $2
          FOR UPDATE OF r",
    )
    .bind(owner.as_str())
    .bind(artifact.artifact_id.to_string())
    .fetch_optional(&mut *insert)
    .await
    .expect("the row lock");
    assert!(exists.is_some(), "the stage row was not locked");
    sqlx::query(
        "INSERT INTO stage.artifact_references
             (profile_id, artifact_id, reference_id, kind)
         VALUES ($1, $2, $3, 'run')",
    )
    .bind(owner.as_str())
    .bind(artifact.artifact_id.to_string())
    .bind(&reference_id)
    .execute(&mut *insert)
    .await
    .expect("the uncommitted citation");

    let delete_store = PgStageStore::new(pool.clone());
    let (delete_owner, delete_id) = (owner.clone(), id.clone());
    let mut delete =
        tokio::spawn(async move { delete_store.delete(delete_owner, delete_id).await });
    assert!(
        tokio::time::timeout(Duration::from_millis(250), &mut delete)
            .await
            .is_err(),
        "the delete did not wait for the citation transaction"
    );
    insert.commit().await.expect("the citation commit");
    let outcome = delete
        .await
        .expect("the delete task")
        .expect("the delete outcome");
    assert!(
        matches!(outcome, StageDeleteOutcome::Protected),
        "the delete did not protect the cited stage: {outcome:?}"
    );

    store
        .release_artifact_reference(owner.clone(), artifact.artifact_id.clone(), reference_id)
        .await
        .expect("the citation release");
    assert!(
        matches!(
            store
                .delete(owner.clone(), id)
                .await
                .expect("the cleanup delete"),
            StageDeleteOutcome::Deleted(_)
        ),
        "the released stage was not deleted"
    );

    // Delete first: hold the stage delete uncommitted, then start the real
    // citation insert. The insert must wait and then see the stage is gone.
    let (owner, id, artifact) = completed_stage(&store, &token()).await;
    let mut delete = pool.begin().await.expect("the delete transaction");
    sqlx::query("DELETE FROM stage.runs WHERE stage_run_id = $1")
        .bind(&id)
        .execute(&mut *delete)
        .await
        .expect("the uncommitted stage delete");
    let insert_store = PgStageStore::new(pool.clone());
    let (insert_owner, insert_id, insert_artifact) =
        (owner.clone(), id.clone(), artifact.artifact_id.clone());
    let mut insert = tokio::spawn(async move {
        insert_store
            .add_artifact_reference(
                insert_owner,
                insert_artifact,
                format!("run:{insert_id}"),
                StageArtifactReferenceKind::Run,
            )
            .await
    });
    assert!(
        tokio::time::timeout(Duration::from_millis(250), &mut insert)
            .await
            .is_err(),
        "the citation insert did not wait for the delete transaction"
    );
    delete.commit().await.expect("the stage delete commit");
    let references = insert
        .await
        .expect("the insert task")
        .expect("the insert outcome");
    assert_eq!(
        references, 0,
        "a citation was inserted after the stage was gone"
    );
}
