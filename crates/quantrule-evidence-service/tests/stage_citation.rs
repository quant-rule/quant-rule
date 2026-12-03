//! A stage artifact cannot be cited after the stage is gone.

use std::sync::atomic::{AtomicU64, Ordering};

use quantrule_api::{
    ArtifactRef, Digest, ProfileId, StageArtifact, StageInput, StageKind, StageProvenance,
};
use quantrule_evidence_service::migrations;
use quantrule_evidence_service::stage::{
    MemoryStages, NewStageRun, PgStageStore, StageClaimOutcome, StageDeleteOutcome, StageStore,
};
use quantrule_runtime::adapters::postgres::{PgDatabase, apply_migrations_in as apply};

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
            model_version: "M1.0".to_owned(),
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
