//! Lease-epoch tests for the in-memory run store.
//!
//! A content-addressed run may be erased and submitted again. The new
//! incarnation must not reuse a term a stale worker still holds.

use super::MemoryRuns;
use crate::runs::{ClaimOutcome, NewRun, RunRecord, RunStore};
use quantrule_api::{Digest, ProfileId, RunId, RunState};

const HOLDER: &str = "test-worker";

fn profile(name: &str) -> ProfileId {
    ProfileId::parse(name).expect("profile")
}

fn run(seed: &[u8]) -> NewRun {
    NewRun {
        run_id: RunId(Digest::sha256(seed)),
        lineage: Vec::new(),
        config_id: "cfg_abc".to_owned(),
        data_version: Digest::sha256(b"data"),
        config_hash: Digest::sha256(b"config"),
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: Digest::sha256(b"image"),
        model_artifact_id: None,
        owner: "default".to_owned(),
        submitted_at: "2026-11-13T00:00:00Z".to_owned(),
    }
}

async fn claimed(store: &MemoryRuns, id: &str) -> RunRecord {
    let outcome = store
        .claim(id.to_owned(), HOLDER.to_owned(), None)
        .await
        .expect("claim");
    let ClaimOutcome::Claimed(record) = outcome else {
        panic!("the run was not claimed");
    };
    record
}

#[tokio::test]
async fn a_recreated_run_starts_above_the_erased_lease_term() {
    let store = MemoryRuns::default();
    let submission = run(b"recreated-term");
    let submitted = store
        .submit(profile("default"), submission.clone())
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let first = claimed(&store, &id).await;
    assert_eq!(first.lease_term, 1);
    store
        .fail(
            id.clone(),
            first.lease_term,
            "the first incarnation failed".to_owned(),
            Vec::new(),
        )
        .await
        .expect("fail");
    store
        .archive(
            profile("default"),
            id.clone(),
            "2026-11-22T00:00:00Z".to_owned(),
        )
        .await
        .expect("archive");
    store
        .erase(profile("default"), id.clone())
        .await
        .expect("erase");

    let recreated = store
        .submit(profile("default"), submission)
        .await
        .expect("re-create");
    assert!(recreated.created(), "the erased run was not re-created");
    let second = claimed(&store, &id).await;
    assert_eq!(
        second.lease_term, 2,
        "the re-created run reused the stale term"
    );

    let stale = store
        .fail(
            id,
            first.lease_term,
            "a stale attempt".to_owned(),
            Vec::new(),
        )
        .await
        .expect("stale fail");
    assert_eq!(stale.status, RunState::Running);
    assert_eq!(stale.lease_term, second.lease_term);
    assert_eq!(stale.error, None);
}
