//! Shared-run ownership tests.
//!
//! A content-addressed run can have several submitting profiles. Cancellation
//! belongs to the first submitter, and every submitter is a notification target.

use super::*;
use crate::runs::NewRun;
use quantrule_api::{Digest, ProfileId, RunId};

fn profile(name: &str) -> ProfileId {
    ProfileId::parse(name).expect("profile")
}

fn run(seed: &[u8]) -> NewRun {
    NewRun {
        run_id: RunId(Digest::sha256(seed)),
        lineage: Vec::new(),
        config_id: "cfg_shared".to_owned(),
        data_version: Digest::sha256(b"data"),
        config_hash: Digest::sha256(b"config"),
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: Digest::sha256(b"image"),
        model_artifact_id: None,
        owner: "alpha".to_owned(),
        submitted_at: "2026-12-04T00:00:00Z".to_owned(),
    }
}

#[tokio::test]
async fn two_profiles_share_one_run() {
    let store = MemoryRuns::default();
    let shared = run(b"shared");
    store
        .submit(profile("alpha"), shared.clone())
        .await
        .expect("alpha");
    store.submit(profile("beta"), shared).await.expect("beta");
    for name in ["alpha", "beta"] {
        assert_eq!(
            store
                .list(profile(name), None, 50)
                .await
                .expect("list")
                .len(),
            1
        );
    }
    assert_eq!(
        store
            .list(profile("gamma"), None, 50)
            .await
            .expect("gamma list")
            .len(),
        0
    );
    let run_id = store
        .list(profile("alpha"), None, 50)
        .await
        .expect("alpha list")[0]
        .run_id
        .to_string();
    assert_eq!(
        store.submitters(run_id.clone()).await.expect("submitters"),
        vec![profile("alpha"), profile("beta")]
    );
    assert!(matches!(
        store
            .cancel(profile("beta"), run_id.clone())
            .await
            .expect("beta cancel"),
        CancelOutcome::Conflict(_)
    ));
    assert!(matches!(
        store
            .cancel(profile("alpha"), run_id)
            .await
            .expect("alpha cancel"),
        CancelOutcome::Cancelled(_)
    ));
}
