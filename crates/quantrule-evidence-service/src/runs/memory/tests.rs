use super::*;
use crate::leader::LeaderLease;
use crate::lineage::RunLineageStore;
use crate::outbox::{ReconcileMode, reconcile};
use quantrule_api::{
    PackKind, PackProvenance, PackState, ReferenceKind, RunArtifactReference, RunId, StageName,
    StageStatus,
};

const HOLDER: &str = "test-worker";

fn profile(name: &str) -> ProfileId {
    ProfileId::parse(name).expect("profile")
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

async fn leader(store: &MemoryRuns) -> u64 {
    store
        .leader_lease()
        .acquire("test-evidence".to_owned())
        .await
        .expect("leader lease")
        .expect("this process is the leader")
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

fn lineage_reference(seed: &[u8]) -> RunArtifactReference {
    let id = Digest::sha256(seed);
    RunArtifactReference {
        kind: ReferenceKind::StrategyPack,
        id: id.clone(),
        hash: id,
        pack: Some(PackProvenance {
            kind: PackKind::Strategy,
            name: "compression-fade-5m".to_owned(),
            version: "1.0.0".to_owned(),
            owner: "operator".to_owned(),
            state: PackState::Frozen,
        }),
    }
}

#[tokio::test]
async fn a_lineage_conflict_leaves_the_submission_state_unchanged() {
    let store = MemoryRuns::default();
    let mut first = run(b"lineage-conflict");
    let reference = lineage_reference(b"pack");
    first.lineage = vec![reference.clone()];
    store
        .submit(profile("default"), first.clone())
        .await
        .expect("first");
    let pending = store.pending(10).await.expect("pending");
    assert_eq!(pending.len(), 1);
    store
        .published(pending[0].event_id)
        .await
        .expect("published");
    assert!(store.pending(10).await.expect("pending").is_empty());

    let mut conflicting = first.clone();
    conflicting.lineage = vec![lineage_reference(b"other")];
    let error = store
        .submit(profile("default"), conflicting)
        .await
        .expect_err("a different lineage must conflict");
    assert!(
        error.to_string().contains("different reference set"),
        "{error}"
    );
    assert!(
        store.pending(10).await.expect("pending").is_empty(),
        "a failed lineage submission rearmed the notification"
    );
    let lineage = store
        .lineage()
        .get(profile("default"), first.run_id.clone())
        .await
        .expect("read")
        .expect("recorded");
    assert_eq!(lineage.references, vec![reference]);
}

#[tokio::test]
async fn a_submission_records_its_lineage() {
    let store = MemoryRuns::default();
    let mut submission = run(b"lineage");
    let reference = lineage_reference(b"pack");
    submission.lineage = vec![reference.clone()];
    store
        .submit(profile("default"), submission.clone())
        .await
        .expect("submit");
    let lineage = store
        .lineage()
        .get(profile("default"), submission.run_id)
        .await
        .expect("read")
        .expect("recorded");
    assert_eq!(lineage.references, vec![reference]);
}

#[tokio::test]
async fn a_submission_is_created_once() {
    let store = MemoryRuns::default();
    let first = store
        .submit(profile("default"), run(b"one"))
        .await
        .expect("first");
    assert!(first.created());
    assert_eq!(first.record().status, RunState::Queued);
    let second = store
        .submit(profile("default"), run(b"one"))
        .await
        .expect("second");
    assert!(!second.created());
    assert_eq!(first.record().run_id, second.record().run_id);
    assert_eq!(
        store
            .list(profile("default"), None, 50)
            .await
            .expect("list")
            .len(),
        1
    );
}

#[tokio::test]
async fn a_cancelled_run_is_not_cancellable_again() {
    let store = MemoryRuns::default();
    let submitted = store
        .submit(profile("default"), run(b"one"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    assert!(matches!(
        store
            .cancel(profile("default"), id.clone())
            .await
            .expect("cancel"),
        CancelOutcome::Cancelled(_)
    ));
    assert!(matches!(
        store.cancel(profile("default"), id).await.expect("cancel"),
        CancelOutcome::Conflict(_)
    ));
}

#[tokio::test]
async fn the_status_filter_and_limit_apply() {
    let store = MemoryRuns::default();
    store
        .submit(profile("default"), run(b"one"))
        .await
        .expect("one");
    store
        .submit(profile("default"), run(b"two"))
        .await
        .expect("two");
    assert_eq!(
        store
            .list(profile("default"), Some(RunState::Queued), 1)
            .await
            .expect("list")
            .len(),
        1
    );
    assert_eq!(
        store
            .list(profile("default"), Some(RunState::Succeeded), 50)
            .await
            .expect("list")
            .len(),
        0
    );
}

fn new_run() -> NewRun {
    NewRun {
        run_id: RunId(Digest::sha256(b"worker")),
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

fn done_stages() -> Vec<StageProgress> {
    [
        StageName::Data,
        StageName::Model,
        StageName::Backtest,
        StageName::Evidence,
    ]
    .into_iter()
    .map(|name| StageProgress {
        name,
        state: StageStatus::Done,
        elapsed_ms: None,
    })
    .collect()
}

#[tokio::test]
async fn a_claim_is_atomic_and_one_shot() {
    let store = MemoryRuns::default();
    let run = store
        .submit(profile("default"), new_run())
        .await
        .expect("submit");
    let id = run.record().run_id.to_string();
    assert!(matches!(
        store
            .claim(id.clone(), HOLDER.to_owned(), None)
            .await
            .expect("claim"),
        ClaimOutcome::Claimed(_)
    ));
    assert!(matches!(
        store
            .claim(id.clone(), HOLDER.to_owned(), None)
            .await
            .expect("claim"),
        ClaimOutcome::Running(_)
    ));
    assert_eq!(
        store
            .get_any(id)
            .await
            .expect("get")
            .expect("record")
            .status,
        RunState::Running
    );
}

#[tokio::test]
async fn a_redelivery_reclaims_until_the_budget_is_spent() {
    let store = MemoryRuns::default();
    let run = store
        .submit(profile("default"), new_run())
        .await
        .expect("submit");
    let id = run.record().run_id.to_string();

    let ClaimOutcome::Claimed(first) = store
        .claim(id.clone(), HOLDER.to_owned(), None)
        .await
        .expect("first")
    else {
        panic!("the queued run was not claimed");
    };
    assert_eq!(first.attempts, 1);
    assert!(matches!(
        store
            .claim(id.clone(), HOLDER.to_owned(), None)
            .await
            .expect("live"),
        ClaimOutcome::Running(_)
    ));
    let ClaimOutcome::Claimed(second) = store
        .claim(id.clone(), HOLDER.to_owned(), Some(first.lease_term))
        .await
        .expect("second")
    else {
        panic!("the redelivery was not reclaimed");
    };
    assert_eq!(second.attempts, 2);
    let ClaimOutcome::Claimed(third) = store
        .claim(id.clone(), HOLDER.to_owned(), Some(second.lease_term))
        .await
        .expect("third")
    else {
        panic!("the second redelivery was not reclaimed");
    };
    assert_eq!(third.attempts, 3);
    let ClaimOutcome::Exhausted(spent) = store
        .claim(id, HOLDER.to_owned(), Some(third.lease_term))
        .await
        .expect("fourth")
    else {
        panic!("the fourth delivery was not exhausted");
    };
    assert_eq!(spent.attempts, 3);
}

#[tokio::test]
async fn a_computed_run_is_not_reclaimed() {
    let store = MemoryRuns::default();
    let run = store
        .submit(profile("default"), new_run())
        .await
        .expect("submit");
    let id = run.record().run_id.to_string();
    let ClaimOutcome::Claimed(claimed) = store
        .claim(id.clone(), HOLDER.to_owned(), None)
        .await
        .expect("claim")
    else {
        panic!("the run was not claimed");
    };
    store
        .computed(
            id.clone(),
            claimed.lease_term,
            Digest::sha256(b"canonical"),
            Vec::new(),
            done_stages(),
        )
        .await
        .expect("computed");
    assert!(matches!(
        store
            .claim(id, HOLDER.to_owned(), None)
            .await
            .expect("redelivery"),
        ClaimOutcome::Running(_)
    ));
}

#[tokio::test]
async fn only_a_running_run_can_be_completed_or_failed() {
    let store = MemoryRuns::default();
    let leader = leader(&store).await;
    let run = store
        .submit(profile("default"), new_run())
        .await
        .expect("submit");
    let id = run.record().run_id.to_string();

    let record = store
        .complete(
            id.clone(),
            0,
            leader,
            Digest::sha256(b"too-early"),
            Vec::new(),
            done_stages(),
        )
        .await
        .expect("complete");
    assert_eq!(record.status, RunState::Queued);
    assert_eq!(record.digest, None);

    let record = store
        .fail(id.clone(), 0, "too early".to_owned(), done_stages())
        .await
        .expect("fail");
    assert_eq!(record.status, RunState::Queued);
    assert_eq!(record.error, None);

    let ClaimOutcome::Claimed(claimed) = store
        .claim(id.clone(), HOLDER.to_owned(), None)
        .await
        .expect("claim")
    else {
        panic!("the run was not claimed");
    };
    store
        .complete(
            id.clone(),
            claimed.lease_term,
            leader,
            Digest::sha256(b"canonical"),
            Vec::new(),
            done_stages(),
        )
        .await
        .expect("complete");
    let record = store
        .fail(
            id,
            claimed.lease_term,
            "after success".to_owned(),
            done_stages(),
        )
        .await
        .expect("fail");
    assert_eq!(record.status, RunState::Succeeded);
    assert_eq!(record.error, None);
}

#[tokio::test]
async fn a_terminal_run_leaves_exactly_one_email_intent() {
    let store = MemoryRuns::default();
    let leader = leader(&store).await;
    let run = store
        .submit(profile("default"), new_run())
        .await
        .expect("submit");
    let id = run.record().run_id.to_string();
    let ClaimOutcome::Claimed(claimed) = store
        .claim(id.clone(), HOLDER.to_owned(), None)
        .await
        .expect("claim")
    else {
        panic!("the run was not claimed");
    };
    store
        .complete(
            id,
            claimed.lease_term,
            leader,
            Digest::sha256(b"canonical"),
            Vec::new(),
            done_stages(),
        )
        .await
        .expect("complete");
    let pending = store.pending(10).await.expect("pending");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].kind, NotificationKind::Finalized);
    // A startup reconcile must not create a second intent or revive worker messages.
    let report = reconcile(&store, ReconcileMode::Startup)
        .await
        .expect("reconcile");
    assert_eq!(report.inserted, 0);
    assert_eq!(store.pending(10).await.expect("pending").len(), 1);
}

#[tokio::test]
async fn a_completed_run_carries_its_artifacts_and_digest() {
    let store = MemoryRuns::default();
    let leader = leader(&store).await;
    let run = store
        .submit(profile("default"), new_run())
        .await
        .expect("submit");
    let id = run.record().run_id.to_string();
    let ClaimOutcome::Claimed(claimed) = store
        .claim(id.clone(), HOLDER.to_owned(), None)
        .await
        .expect("claim")
    else {
        panic!("the run was not claimed");
    };
    let digest = Digest::sha256(b"canonical");
    let artifact = ArtifactRef {
        name: "results.json".to_owned(),
        bytes: 32,
        sha256: Digest::sha256(b"results"),
    };
    let record = store
        .complete(
            id.clone(),
            claimed.lease_term,
            leader,
            digest.clone(),
            vec![artifact.clone()],
            done_stages(),
        )
        .await
        .expect("complete");
    assert_eq!(record.status, RunState::Succeeded);
    assert_eq!(record.digest, Some(digest));
    assert_eq!(record.detail().artifacts, vec![artifact]);
    assert!(
        record
            .stages
            .iter()
            .all(|stage| stage.state == StageStatus::Done)
    );
    assert!(matches!(
        store
            .claim(id, HOLDER.to_owned(), None)
            .await
            .expect("claim"),
        ClaimOutcome::Terminal(_)
    ));
}

#[tokio::test]
async fn a_failed_run_records_the_error() {
    let store = MemoryRuns::default();
    let run = store
        .submit(profile("default"), new_run())
        .await
        .expect("submit");
    let id = run.record().run_id.to_string();
    let ClaimOutcome::Claimed(claimed) = store
        .claim(id.clone(), HOLDER.to_owned(), None)
        .await
        .expect("claim")
    else {
        panic!("the run was not claimed");
    };
    let record = store
        .fail(
            id,
            claimed.lease_term,
            "model failed".to_owned(),
            done_stages(),
        )
        .await
        .expect("fail");
    assert_eq!(record.status, RunState::Failed);
    assert_eq!(record.error.as_deref(), Some("model failed"));
}

#[tokio::test]
async fn a_cancelled_run_is_terminal_for_the_worker() {
    let store = MemoryRuns::default();
    let run = store
        .submit(profile("default"), new_run())
        .await
        .expect("submit");
    let id = run.record().run_id.to_string();
    store
        .cancel(profile("default"), id.clone())
        .await
        .expect("cancel");
    assert!(matches!(
        store
            .claim(id, HOLDER.to_owned(), None)
            .await
            .expect("claim"),
        ClaimOutcome::Terminal(_)
    ));
}

#[tokio::test]
async fn a_committed_submission_records_one_notification() {
    let store = MemoryRuns::default();
    let submitted = store
        .submit(profile("default"), run(b"outbox-one"))
        .await
        .expect("submit");
    let wanted = store.wanted_notifications().await.expect("wanted");
    assert_eq!(wanted.len(), 1);
    assert_eq!(wanted[0].run_id, submitted.record().run_id);
    assert_eq!(wanted[0].kind, NotificationKind::Requested);
    assert_eq!(store.outstanding().await.expect("outstanding"), 1);
}

#[tokio::test]
async fn a_published_notification_is_not_pending_again() {
    let store = MemoryRuns::default();
    store
        .submit(profile("default"), run(b"outbox-publish"))
        .await
        .expect("submit");
    let pending = store.pending(10).await.expect("pending");
    assert_eq!(pending.len(), 1);
    store
        .published(pending[0].event_id)
        .await
        .expect("published");
    assert!(store.pending(10).await.expect("pending").is_empty());
    assert_eq!(store.outstanding().await.expect("outstanding"), 0);
}

#[tokio::test]
async fn a_restart_rearms_an_unfinished_run() {
    let store = MemoryRuns::default();
    store
        .submit(profile("default"), run(b"outbox-restart"))
        .await
        .expect("submit");
    let pending = store.pending(10).await.expect("pending");
    store
        .published(pending[0].event_id)
        .await
        .expect("published");
    let wanted = store.wanted_notifications().await.expect("wanted");
    let outcome = store
        .ensure(&wanted, ReconcileMode::Startup)
        .await
        .expect("ensure");
    assert_eq!(outcome.inserted, 0);
    assert_eq!(outcome.rearmed, 1);
    assert_eq!(store.pending(10).await.expect("pending").len(), 1);

    // A periodic pass does not rearm an already published row.
    let outcome = store
        .ensure(&wanted, ReconcileMode::Periodic)
        .await
        .expect("ensure");
    assert_eq!(outcome.inserted, 0);
    assert_eq!(outcome.rearmed, 0);
}

#[tokio::test]
async fn a_dead_lettered_queued_or_computed_intent_is_rearmed_by_age() {
    let store = MemoryRuns::with_lease_seconds(0);
    let submitted = store
        .submit(profile("default"), run(b"outbox-dead-letter"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let queued = store.pending(10).await.expect("pending");
    assert_eq!(queued[0].kind.routing_key(), "run.requested");
    store
        .published(queued[0].event_id)
        .await
        .expect("publish the queued intent");
    let wanted = store.wanted_notifications().await.expect("wanted");
    let outcome = store
        .ensure(&wanted, ReconcileMode::Periodic)
        .await
        .expect("periodic");
    assert_eq!(outcome.rearmed, 1);
    assert_eq!(store.pending(10).await.expect("pending").len(), 1);

    let _leader = leader(&store).await;
    let claimed = claimed(&store, &id).await;
    store
        .computed(
            id.clone(),
            claimed.lease_term,
            Digest::sha256(b"dead-letter-computed"),
            Vec::new(),
            done_stages(),
        )
        .await
        .expect("computed");
    let pending = store.pending(10).await.expect("pending");
    let computed = pending
        .iter()
        .find(|event| event.kind.routing_key() == "run.computed")
        .expect("the computed intent");
    store
        .published(computed.event_id)
        .await
        .expect("publish the computed intent");
    let wanted = store.wanted_notifications().await.expect("wanted");
    let outcome = store
        .ensure(&wanted, ReconcileMode::Periodic)
        .await
        .expect("periodic");
    assert_eq!(outcome.rearmed, 1);
    assert!(
        store
            .pending(10)
            .await
            .expect("pending")
            .iter()
            .any(|event| event.kind.routing_key() == "run.computed")
    );
}

#[tokio::test]
async fn a_computed_run_is_notified_and_a_finished_run_is_silent() {
    let store = MemoryRuns::default();
    let leader = leader(&store).await;
    let submitted = store
        .submit(profile("default"), run(b"outbox-computed"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let claimed = claimed(&store, &id).await;
    store
        .computed(
            id.clone(),
            claimed.lease_term,
            Digest::sha256(b"canonical"),
            Vec::new(),
            done_stages(),
        )
        .await
        .expect("computed");
    let wanted = store.wanted_notifications().await.expect("wanted");
    assert_eq!(wanted.len(), 1);
    assert_eq!(wanted[0].kind, NotificationKind::Computed);

    store
        .complete(
            id.clone(),
            claimed.lease_term,
            leader,
            Digest::sha256(b"canonical"),
            Vec::new(),
            done_stages(),
        )
        .await
        .expect("complete");
    assert!(
        store
            .wanted_notifications()
            .await
            .expect("wanted")
            .is_empty(),
        "a succeeded run wants no worker notification"
    );
    let pending = store.pending(10).await.expect("pending");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].kind, NotificationKind::Finalized);
}

mod outbox;
