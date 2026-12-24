//! Shared-stage deletion, TTL, owner cancellation, and lease-epoch cases.
//!
//! These cases run against both the memory store and the Postgres store.

use quantrule_api::{ArtifactRef, StageArtifact, StageKind, StageState};
use quantrule_evidence_service::stage::{
    StageCancelOutcome, StageClaimOutcome, StageDeleteOutcome, StageHeartbeatOutcome, StageStore,
};

use super::support::{artifacts, digest, new_run, owned, profile};

pub(crate) async fn shared_stage_delete_keeps_co_submitter(store: &dyn StageStore, token: &str) {
    let alpha = profile("shared-delete-alpha", token);
    let beta = profile("shared-delete-beta", token);
    let first = owned(
        new_run(
            token,
            "shared-delete",
            StageKind::Model,
            "2020-01-01T00:00:00Z",
        ),
        &alpha,
    );
    let second = owned(
        new_run(
            token,
            "shared-delete",
            StageKind::Model,
            "2026-06-01T00:00:00Z",
        ),
        &beta,
    );
    assert_eq!(first.stage_run_id, second.stage_run_id);
    let id = first.stage_run_id.to_string();
    store
        .create(alpha.clone(), first)
        .await
        .expect("the first shared submission");
    store
        .create(beta.clone(), second)
        .await
        .expect("the second shared submission");
    let StageClaimOutcome::Claimed(claimed) = store
        .claim(id.clone(), "shared-delete-worker".to_owned(), None)
        .await
        .expect("the shared claim")
    else {
        panic!("the shared stage was not claimed");
    };
    let artifact = StageArtifact::from_files(vec![ArtifactRef {
        name: "unique.json".to_owned(),
        bytes: 6,
        sha256: digest(format!("shared-delete-{token}")),
    }])
    .expect("the unique shared-delete artifact");
    store
        .complete(id.clone(), claimed.lease_term, artifact.clone())
        .await
        .expect("the shared completion");

    let StageDeleteOutcome::Deleted(first_delete) = store
        .delete(alpha.clone(), id.clone())
        .await
        .expect("the first profile delete")
    else {
        panic!("the first profile did not delete its submission");
    };
    assert!(
        first_delete.artifact_hashes.is_empty(),
        "a shared delete named removed artifacts"
    );
    assert_eq!(first_delete.releases.len(), 1);
    assert_eq!(first_delete.releases[0].profile, alpha);
    assert_eq!(
        store
            .get(alpha.clone(), id.clone())
            .await
            .expect("alpha get"),
        None,
        "the deleting profile still sees the stage"
    );
    assert_eq!(
        store
            .get(beta.clone(), id.clone())
            .await
            .expect("beta get")
            .map(|record| record.state),
        Some(StageState::Succeeded),
        "the co-submitter lost its stage"
    );
    assert!(
        store
            .get_any(id.clone())
            .await
            .expect("worker read")
            .is_some(),
        "the shared row vanished before the last submission"
    );
    assert!(
        store
            .artifact_referenced(artifact.files[0].sha256.clone())
            .await
            .expect("artifact reference"),
        "the shared artifacts vanished with the first submission"
    );

    let StageDeleteOutcome::Deleted(last_delete) = store
        .delete(beta.clone(), id.clone())
        .await
        .expect("the last profile delete")
    else {
        panic!("the last profile did not delete its submission");
    };
    assert_eq!(last_delete.releases.len(), 1);
    assert_eq!(last_delete.releases[0].profile, beta);
    let mut expected_hashes: Vec<_> = artifact
        .files
        .iter()
        .map(|file| file.sha256.clone())
        .collect();
    expected_hashes.sort();
    expected_hashes.dedup();
    assert_eq!(last_delete.artifact_hashes, expected_hashes);
    assert!(
        store.get_any(id).await.expect("last worker read").is_none(),
        "the shared row survived the last submission"
    );
    assert!(
        !store
            .artifact_referenced(artifact.files[0].sha256.clone())
            .await
            .expect("artifact reference after last delete"),
        "the shared artifact survived the last submission"
    );
}

pub(crate) async fn shared_stage_ttl_expires_per_submission(store: &dyn StageStore, token: &str) {
    let alpha = profile("shared-ttl-alpha", token);
    let beta = profile("shared-ttl-beta", token);
    let first = owned(
        new_run(
            token,
            "shared-ttl",
            StageKind::Model,
            "2020-01-01T00:00:00Z",
        ),
        &alpha,
    );
    let second = owned(
        new_run(
            token,
            "shared-ttl",
            StageKind::Model,
            "2026-06-01T00:00:00Z",
        ),
        &beta,
    );
    let id = first.stage_run_id.to_string();
    store
        .create(alpha.clone(), first)
        .await
        .expect("the early submission");
    store
        .create(beta.clone(), second)
        .await
        .expect("the fresh submission");
    let StageClaimOutcome::Claimed(claimed) = store
        .claim(id.clone(), "shared-ttl-worker".to_owned(), None)
        .await
        .expect("the shared claim")
    else {
        panic!("the shared stage was not claimed");
    };
    let artifact = StageArtifact::from_files(vec![ArtifactRef {
        name: "unique-ttl.json".to_owned(),
        bytes: 6,
        sha256: digest(format!("shared-ttl-{token}")),
    }])
    .expect("the unique shared-ttl artifact");
    store
        .complete(id.clone(), claimed.lease_term, artifact.clone())
        .await
        .expect("the shared completion");

    let expiry = store
        .purge_expired("2026-01-01T00:00:00Z")
        .await
        .expect("the first retention pass");
    assert!(
        expiry.stages.is_empty(),
        "a shared stage with a fresh submission was removed"
    );
    let first_releases: Vec<_> = expiry
        .releases
        .iter()
        .filter(|release| release.reference_id == format!("stage:{id}"))
        .collect();
    assert_eq!(first_releases.len(), 1);
    assert_eq!(first_releases[0].profile, alpha);
    assert_eq!(
        store
            .get(alpha.clone(), id.clone())
            .await
            .expect("alpha get"),
        None,
        "the expired submission was kept"
    );
    assert!(
        store
            .get(beta.clone(), id.clone())
            .await
            .expect("beta get")
            .is_some(),
        "the fresh co-submitter expired early"
    );
    assert!(
        store
            .artifact_referenced(artifact.files[0].sha256.clone())
            .await
            .expect("artifact reference"),
        "the shared artifact expired with the first submission"
    );

    let expiry = store
        .purge_expired("2026-09-01T00:00:00Z")
        .await
        .expect("the second retention pass");
    assert!(
        expiry
            .stages
            .iter()
            .any(|stage| stage.stage_run_id.to_string() == id),
        "the expired last submission did not remove the stage"
    );
    let last_releases: Vec<_> = expiry
        .releases
        .iter()
        .filter(|release| release.reference_id == format!("stage:{id}"))
        .collect();
    assert_eq!(last_releases.len(), 1);
    assert_eq!(last_releases[0].profile, beta);
    assert!(
        store.get_any(id).await.expect("last worker read").is_none(),
        "the shared row survived the last expired submission"
    );
    assert!(
        !store
            .artifact_referenced(artifact.files[0].sha256.clone())
            .await
            .expect("artifact reference after retention"),
        "the shared artifact survived the last expired submission"
    );
}

pub(crate) async fn only_the_owner_cancels_a_shared_stage(store: &dyn StageStore, token: &str) {
    let alpha = profile("owner-cancel-alpha", token);
    let beta = profile("owner-cancel-beta", token);
    let first = owned(
        new_run(
            token,
            "owner-cancel",
            StageKind::Model,
            "2020-01-01T00:00:00Z",
        ),
        &alpha,
    );
    let second = owned(
        new_run(
            token,
            "owner-cancel",
            StageKind::Model,
            "2020-01-02T00:00:00Z",
        ),
        &beta,
    );
    let id = first.stage_run_id.to_string();
    store
        .create(alpha.clone(), first)
        .await
        .expect("the owner submission");
    store
        .create(beta.clone(), second)
        .await
        .expect("the co-submitter submission");
    let StageCancelOutcome::Conflict(conflict) = store
        .cancel(beta.clone(), id.clone())
        .await
        .expect("the co-submitter cancel")
    else {
        panic!("a co-submitter cancelled the shared stage");
    };
    assert_eq!(conflict.owner, alpha.as_str());
    assert_eq!(
        conflict.state,
        StageState::Queued,
        "the refused cancel changed the stage"
    );
    let StageCancelOutcome::Cancelled(cancelled) = store
        .cancel(alpha.clone(), id.clone())
        .await
        .expect("the owner cancel")
    else {
        panic!("the owner could not cancel the stage");
    };
    assert_eq!(cancelled.state, StageState::Cancelled);
}

pub(crate) async fn lease_epoch_survives_delete_and_recreate(store: &dyn StageStore, token: &str) {
    let alpha = profile("lease-epoch", token);
    let run = owned(
        new_run(
            token,
            "lease-epoch",
            StageKind::Model,
            "2020-01-01T00:00:00Z",
        ),
        &alpha,
    );
    let id = run.stage_run_id.to_string();
    store
        .create(alpha.clone(), run.clone())
        .await
        .expect("the first incarnation");
    let StageClaimOutcome::Claimed(first) = store
        .claim(id.clone(), "old-worker".to_owned(), None)
        .await
        .expect("the first claim")
    else {
        panic!("the first incarnation was not claimed");
    };
    assert_eq!(first.lease_term, 1);
    assert!(matches!(
        store
            .delete(alpha.clone(), id.clone())
            .await
            .expect("delete"),
        StageDeleteOutcome::Deleted(_)
    ));
    store
        .create(alpha.clone(), run)
        .await
        .expect("the second incarnation");
    let StageClaimOutcome::Claimed(second) = store
        .claim(id.clone(), "new-worker".to_owned(), None)
        .await
        .expect("the second claim")
    else {
        panic!("the second incarnation was not claimed");
    };
    assert!(
        second.lease_term > first.lease_term,
        "the lease term did not advance above the erased incarnation"
    );
    let stale = store
        .complete(id.clone(), first.lease_term, artifacts())
        .await
        .expect("the stale completion");
    assert_eq!(stale.state, StageState::Running);
    assert_eq!(
        stale.artifact, None,
        "a stale worker wrote the new artifact"
    );
    let stale = store
        .fail(id.clone(), first.lease_term, "stale".to_owned())
        .await
        .expect("the stale failure");
    assert_eq!(stale.state, StageState::Running);
    assert_eq!(stale.error, None, "a stale worker failed the new attempt");
    let StageHeartbeatOutcome::Stale = store
        .renew(id.clone(), "old-worker".to_owned(), first.lease_term)
        .await
        .expect("the stale renew")
    else {
        panic!("a stale worker renewed the new lease");
    };
    let completed = store
        .complete(id, second.lease_term, artifacts())
        .await
        .expect("the fresh completion");
    assert_eq!(completed.state, StageState::Succeeded);
}
