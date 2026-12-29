//! Outbox, reconcile, and lease regression tests.

use super::*;

#[tokio::test]
async fn a_failed_run_clears_its_notification() {
    let store = MemoryRuns::default();
    let submitted = store
        .submit(profile("default"), run(b"outbox-failed"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let claimed = claimed(&store, &id).await;
    store
        .fail(
            id,
            claimed.lease_term,
            "the run failed".to_owned(),
            Vec::new(),
        )
        .await
        .expect("fail");
    let pending = store.pending(10).await.expect("pending");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].kind, NotificationKind::Finalized);
}

#[tokio::test]
async fn an_erase_records_a_release_tombstone() {
    let store = MemoryRuns::default();
    let submitted = store
        .submit(profile("default"), run(b"outbox-release"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let claimed = claimed(&store, &id).await;
    store
        .fail(
            id.clone(),
            claimed.lease_term,
            "the run failed".to_owned(),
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
    let pending = store.pending_releases().await.expect("releases");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].profile, profile("default"));
    assert_eq!(pending[0].reference_id, format!("run:{id}"));
    assert_eq!(pending[0].kind, DatasetReferenceKind::Run);
    assert_eq!(pending[0].data_version, Digest::sha256(b"data"));

    store
        .recorded(&pending[0], None)
        .await
        .expect("release recorded");
    assert!(store.pending_releases().await.expect("releases").is_empty());
}

#[tokio::test]
async fn recording_a_confirmed_release_again_rearms_it() {
    let store = MemoryRuns::default();
    let release = DatasetReferenceRelease {
        profile: profile("default"),
        data_version: Digest::sha256(b"data"),
        reference_id: "stage:recreated".to_owned(),
        kind: DatasetReferenceKind::Stage,
    };
    store.record(release.clone()).await.expect("first");
    let pending = store.pending_releases().await.expect("releases");
    assert_eq!(pending.len(), 1);
    store.recorded(&pending[0], None).await.expect("confirmed");
    assert!(store.pending_releases().await.expect("releases").is_empty());
    store.record(release).await.expect("re-record");
    let pending = store.pending_releases().await.expect("releases");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].reference_id, "stage:recreated");
}

#[tokio::test]
async fn recording_the_same_release_twice_keeps_one_tombstone() {
    let store = MemoryRuns::default();
    let release = DatasetReferenceRelease {
        profile: profile("default"),
        data_version: Digest::sha256(b"data"),
        reference_id: "run:twice".to_owned(),
        kind: DatasetReferenceKind::Run,
    };
    store.record(release.clone()).await.expect("first");
    store.record(release).await.expect("second");
    assert_eq!(store.pending_releases().await.expect("releases").len(), 1);
}

#[tokio::test]
async fn a_run_written_before_the_outbox_gets_its_intent_on_reconcile() {
    let store = MemoryRuns::default();
    store
        .submit(profile("default"), run(b"outbox-legacy"))
        .await
        .expect("submit");
    // A run row written before migration 0018 has no outbox row.
    store
        .inner
        .lock()
        .expect("the run lock")
        .notifications
        .clear();
    assert!(store.pending(10).await.expect("pending").is_empty());

    let report = crate::outbox::reconcile(&store, crate::outbox::ReconcileMode::Periodic)
        .await
        .expect("reconcile");
    assert_eq!(report.wanted, 1);
    assert_eq!(report.inserted, 1);
    assert_eq!(store.pending(10).await.expect("pending").len(), 1);
}

#[tokio::test]
async fn a_live_lease_is_not_wanted_and_an_expired_one_is() {
    let store = MemoryRuns::default();
    let submitted = store
        .submit(profile("default"), run(b"outbox-running-wanted"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    store
        .claim(id.clone(), HOLDER.to_owned(), None)
        .await
        .expect("claim");
    let record = store
        .get_any(id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.status, RunState::Running);
    assert_eq!(record.digest, None);
    assert!(
        store
            .wanted_notifications()
            .await
            .expect("wanted")
            .is_empty(),
        "a live lease was wanted"
    );

    store.expire_lease(&id);
    let wanted = store.wanted_notifications().await.expect("wanted");
    assert_eq!(wanted.len(), 1);
    assert_eq!(wanted[0].kind, NotificationKind::Requested);
}

#[tokio::test]
async fn a_running_run_without_a_digest_gets_a_missing_intent_on_the_periodic_pass() {
    let store = MemoryRuns::default();
    let submitted = store
        .submit(profile("default"), run(b"outbox-running-legacy"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    store
        .claim(id.clone(), HOLDER.to_owned(), None)
        .await
        .expect("claim");
    store.expire_lease(&id);
    // A run row written before migration 0018 has no outbox row.
    store
        .inner
        .lock()
        .expect("the run lock")
        .notifications
        .clear();
    assert!(store.pending(10).await.expect("pending").is_empty());

    let report = crate::outbox::reconcile(&store, crate::outbox::ReconcileMode::Periodic)
        .await
        .expect("reconcile");
    assert_eq!(report.wanted, 1);
    assert_eq!(report.inserted, 1);
    let pending = store.pending(10).await.expect("pending");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].kind, NotificationKind::Requested);
}

#[tokio::test]
async fn a_live_lease_is_not_stolen_and_the_holder_can_continue() {
    let store = MemoryRuns::default();
    let submitted = store
        .submit(profile("default"), run(b"lease-live"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let first = claimed(&store, &id).await;
    assert_eq!(first.lease_term, 1);
    assert_eq!(first.attempts, 1);

    let stolen = store
        .claim(id.clone(), "other-worker".to_owned(), None)
        .await
        .expect("other claim");
    assert!(matches!(stolen, ClaimOutcome::Running(_)));
    assert_eq!(
        store
            .get_any(id.clone())
            .await
            .expect("get")
            .expect("record")
            .attempts,
        1,
        "a live lease was stolen"
    );

    let ClaimOutcome::Claimed(continued) = store
        .claim(id.clone(), HOLDER.to_owned(), Some(first.lease_term))
        .await
        .expect("continuation")
    else {
        panic!("the same holder could not continue its retry");
    };
    assert_eq!(continued.lease_term, 2);
    assert_eq!(continued.attempts, 2);
}

#[tokio::test]
async fn an_expired_lease_is_reclaimed() {
    let store = MemoryRuns::default();
    let submitted = store
        .submit(profile("default"), run(b"lease-expired"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let first = claimed(&store, &id).await;
    store.expire_lease(&id);

    let ClaimOutcome::Claimed(second) = store
        .claim(id.clone(), "other-worker".to_owned(), None)
        .await
        .expect("reclaim")
    else {
        panic!("the expired lease was not reclaimed");
    };
    assert_eq!(second.lease_term, first.lease_term + 1);
    assert_eq!(second.attempts, 2);
    assert_eq!(second.lease_holder.as_deref(), Some("other-worker"));
}

#[tokio::test]
async fn a_stale_completion_or_failure_is_rejected() {
    let store = MemoryRuns::default();
    let leader = leader(&store).await;
    let submitted = store
        .submit(profile("default"), run(b"lease-stale"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let first = claimed(&store, &id).await;
    store.expire_lease(&id);
    let ClaimOutcome::Claimed(second) = store
        .claim(id.clone(), "other-worker".to_owned(), None)
        .await
        .expect("reclaim")
    else {
        panic!("the expired lease was not reclaimed");
    };

    let stale = store
        .complete(
            id.clone(),
            first.lease_term,
            leader,
            Digest::sha256(b"stale"),
            Vec::new(),
            done_stages(),
        )
        .await
        .expect("stale complete");
    assert_eq!(stale.status, RunState::Running);
    assert_eq!(stale.digest, None);
    let stale = store
        .fail(
            id.clone(),
            first.lease_term,
            "stale failure".to_owned(),
            done_stages(),
        )
        .await
        .expect("stale fail");
    assert_eq!(stale.status, RunState::Running);
    assert_eq!(stale.error, None);

    let current = store
        .complete(
            id.clone(),
            second.lease_term,
            leader,
            Digest::sha256(b"current"),
            Vec::new(),
            done_stages(),
        )
        .await
        .expect("current complete");
    assert_eq!(current.status, RunState::Succeeded);
    assert_eq!(current.lease_holder, None);
    assert_eq!(current.lease_expires_at, None);
    assert!(matches!(
        store
            .claim(id, "third-worker".to_owned(), None)
            .await
            .expect("terminal claim"),
        ClaimOutcome::Terminal(_)
    ));
}

#[tokio::test]
async fn a_heartbeat_renews_only_the_matching_live_term() {
    let store = MemoryRuns::default();
    let submitted = store
        .submit(profile("default"), run(b"lease-heartbeat"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let claimed = claimed(&store, &id).await;

    let renewed = store
        .heartbeat(id.clone(), HOLDER.to_owned(), claimed.lease_term)
        .await
        .expect("heartbeat");
    assert!(matches!(renewed, HeartbeatOutcome::Renewed(_)));
    assert!(matches!(
        store
            .heartbeat(id.clone(), "other-worker".to_owned(), claimed.lease_term)
            .await
            .expect("other heartbeat"),
        HeartbeatOutcome::Stale
    ));
    assert!(matches!(
        store
            .heartbeat(id.clone(), HOLDER.to_owned(), claimed.lease_term + 1)
            .await
            .expect("future term"),
        HeartbeatOutcome::Stale
    ));

    store.expire_lease(&id);
    assert!(matches!(
        store
            .heartbeat(id, HOLDER.to_owned(), claimed.lease_term)
            .await
            .expect("expired heartbeat"),
        HeartbeatOutcome::Stale
    ));
}
