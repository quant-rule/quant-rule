//! The diagnostic stage worker over in-memory services.

use std::sync::Arc;

use quantrule_api::StageState;
use quantrule_backtest_service::stage::{StageProcessOutcome, process_stage};
use quantrule_runtime::adapters::ObjectStore;
use quantrule_runtime::client::StageClient;
use quantrule_service_api::StageManifest;

use crate::support::{
    CancelDuring, CancelStagedDuring, Failure, Fixture, Success, dispatch, expected_artifact,
    manifest_key, output, services_with_computed_status, services_with_manifest_failure,
};

#[tokio::test]
async fn a_stage_succeeds_and_is_idempotent() {
    let fixture = Fixture::new(b"success").await;
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &fixture.services,
        &dispatch(Arc::new(Success(output().files))),
    )
    .await
    .expect("process");
    assert_eq!(outcome, StageProcessOutcome::Computed);

    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.state, StageState::Succeeded);
    assert_eq!(record.artifact, Some(expected_artifact()));
    assert_eq!(record.attempts, 1);
    assert!(
        fixture
            .objects
            .exists(&manifest_key(&record))
            .await
            .expect("manifest")
    );
    for file in &expected_artifact().files {
        assert!(
            fixture
                .objects
                .exists(&StageManifest::blob_key(&file.sha256))
                .await
                .expect("blob"),
            "{} is missing",
            file.name
        );
    }
    assert!(
        fixture
            .objects
            .keys()
            .iter()
            .all(|key| key.starts_with("stages/")),
        "the stage worker wrote a non-stage object"
    );
    assert!(
        fixture
            .objects
            .keys()
            .iter()
            .all(|key| !key.starts_with("runs/") && !key.starts_with("artifacts/")),
        "the stage worker wrote a run artifact"
    );
    let messages = fixture.queue.payloads("stage.computed");
    assert_eq!(messages.len(), 1);
    assert_eq!(fixture.queue.keys(), vec!["stage.computed".to_owned()]);
    let value: serde_json::Value = serde_json::from_slice(&messages[0]).expect("payload");
    assert_eq!(value["v"], serde_json::json!(1));
    assert_eq!(value["type"], serde_json::json!("stage.computed"));
    assert_eq!(value["payload"], serde_json::json!({}));
    assert_eq!(
        value["stage_run_id"].as_str(),
        Some(fixture.stage_run_id.as_str())
    );
    assert_eq!(value.as_object().map(serde_json::Map::len), Some(4));

    // A second delivery does not execute the stage again; it only republishes
    // the notification to close a lost publish.
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        true,
        &fixture.services,
        &dispatch(Arc::new(Failure("must not run"))),
    )
    .await
    .expect("second");
    assert_eq!(outcome, StageProcessOutcome::Skipped);
    assert_eq!(fixture.queue.payloads("stage.computed").len(), 2);
    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.artifact, Some(expected_artifact()));
}

#[tokio::test]
async fn an_executor_failure_records_the_error_and_publishes_the_failure() {
    let fixture = Fixture::new(b"failure").await;
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &fixture.services,
        &dispatch(Arc::new(Failure("the model refused the input"))),
    )
    .await
    .expect("process");
    assert_eq!(outcome, StageProcessOutcome::Failed);
    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.state, StageState::Failed);
    assert_eq!(record.error.as_deref(), Some("the model refused the input"));
    assert!(record.artifact.is_none());
    assert!(
        !fixture
            .objects
            .exists(&manifest_key(&record))
            .await
            .expect("manifest")
    );
    let messages = fixture.queue.payloads("stage.failed");
    assert_eq!(messages.len(), 1);
    let value: serde_json::Value = serde_json::from_slice(&messages[0]).expect("payload");
    assert_eq!(value["v"], serde_json::json!(1));
    assert_eq!(value["type"], serde_json::json!("stage.failed"));
    assert_eq!(value["payload"], serde_json::json!({}));
    assert_eq!(
        value["stage_run_id"].as_str(),
        Some(fixture.stage_run_id.as_str())
    );
    assert_eq!(value.as_object().map(serde_json::Map::len), Some(4));
}

#[tokio::test]
async fn a_stage_cancelled_before_the_claim_is_not_executed() {
    let fixture = Fixture::new(b"cancel-before").await;
    fixture
        .evidence
        .cancel(
            &quantrule_api::ProfileId::parse("default").expect("profile"),
            fixture.stage_run_id.clone(),
        )
        .await
        .expect("cancel");
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &fixture.services,
        &dispatch(Arc::new(Success(output().files))),
    )
    .await
    .expect("process");
    assert_eq!(outcome, StageProcessOutcome::Skipped);
    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.state, StageState::Cancelled);
    assert!(record.artifact.is_none());
    assert!(
        !fixture
            .objects
            .exists(&manifest_key(&record))
            .await
            .expect("manifest")
    );
}

#[tokio::test]
async fn a_cancel_before_the_first_cas_write_leaves_no_manifest() {
    let fixture = Fixture::new(b"cancel-mid").await;
    let executor = CancelDuring {
        evidence: fixture.evidence.clone(),
        stage_run_id: fixture.stage_run_id.clone(),
    };
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &fixture.services,
        &dispatch(Arc::new(executor)),
    )
    .await
    .expect("process");
    assert_eq!(outcome, StageProcessOutcome::Skipped);
    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.state, StageState::Cancelled);
    assert!(record.artifact.is_none());
    assert!(
        !fixture
            .objects
            .exists(&manifest_key(&record))
            .await
            .expect("manifest"),
        "a cancelled stage exposed a manifest"
    );
    assert!(
        fixture
            .objects
            .keys()
            .iter()
            .all(|key| !key.contains("/manifest")),
        "a cancelled stage exposed an artifact"
    );
}

#[tokio::test]
async fn a_cancelled_stage_removes_its_staged_files() {
    let fixture = Fixture::new(b"cancel-staged").await;
    let directory = std::env::temp_dir().join(format!(
        "quantrule-stage-model-cancel-{}-{}",
        std::process::id(),
        "staged"
    ));
    let _ = std::fs::remove_dir_all(&directory);
    let executor = CancelStagedDuring {
        evidence: fixture.evidence.clone(),
        stage_run_id: fixture.stage_run_id.clone(),
        directory: directory.clone(),
    };
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &fixture.services,
        &dispatch(Arc::new(executor)),
    )
    .await
    .expect("process");
    assert_eq!(outcome, StageProcessOutcome::Skipped);
    assert!(
        !directory.exists(),
        "a cancelled stage left its staged files"
    );
}

#[tokio::test]
async fn a_killed_worker_leaves_no_visible_artifact_and_may_retry() {
    let fixture = Fixture::new(b"partial").await;
    let services = services_with_manifest_failure(&fixture);
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &services,
        &dispatch(Arc::new(Success(output().files))),
    )
    .await
    .expect("process");
    assert!(matches!(outcome, StageProcessOutcome::Retry { .. }));
    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.state, StageState::Running);
    assert!(record.artifact.is_none());
    assert!(
        !fixture
            .objects
            .exists(&manifest_key(&record))
            .await
            .expect("manifest"),
        "a killed worker exposed a manifest"
    );
}

#[tokio::test]
async fn a_cancel_after_the_last_check_leaves_no_manifest_and_does_not_retry() {
    let fixture = Fixture::new(b"cancel-last").await;
    let services = crate::support::services_with_cancel_on_manifest(&fixture);
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &services,
        &dispatch(Arc::new(Success(output().files))),
    )
    .await
    .expect("process");
    assert_eq!(outcome, StageProcessOutcome::Skipped);
    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.state, StageState::Cancelled);
    assert!(record.artifact.is_none());
    assert!(
        !fixture
            .objects
            .exists(&manifest_key(&record))
            .await
            .expect("manifest"),
        "a cancelled stage exposed a manifest"
    );
    assert!(fixture.queue.keys().is_empty());
}

#[tokio::test]
async fn a_stale_attempt_cleanup_keeps_the_live_term_manifest() {
    let fixture = Fixture::new(b"lease-steal").await;
    let services = crate::support::services_with_steal_on_manifest(&fixture);
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &services,
        &dispatch(Arc::new(Success(output().files))),
    )
    .await
    .expect("process");
    assert_eq!(outcome, StageProcessOutcome::Skipped);

    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.lease_term, 2, "the hook did not steal the lease");
    assert_eq!(record.state, StageState::Running);
    assert!(
        fixture
            .objects
            .exists(&StageManifest::term_key(
                &record.stage_run_id,
                record.lease_term
            ))
            .await
            .expect("live manifest"),
        "the stale attempt removed the live term manifest"
    );
    assert!(
        !fixture
            .objects
            .exists(&StageManifest::term_key(&record.stage_run_id, 1))
            .await
            .expect("stale manifest"),
        "the stale attempt left its own manifest"
    );
    assert!(
        fixture.queue.keys().is_empty(),
        "a stale attempt published a terminal event"
    );
}

#[tokio::test]
async fn a_transient_stage_computed_failure_retries_and_keeps_the_manifest() {
    for status in [500, 503] {
        let fixture = Fixture::new(format!("computed-retry-{status}").as_bytes()).await;
        let services = services_with_computed_status(&fixture, status);
        let outcome = process_stage(
            fixture.stage_run_id.clone(),
            None,
            false,
            &services,
            &dispatch(Arc::new(Success(output().files))),
        )
        .await
        .expect("process");
        assert_eq!(
            outcome,
            StageProcessOutcome::Retry {
                delay: std::time::Duration::from_secs(5),
                term: 1,
            },
            "a {status} stage completion was not retryable"
        );
        let record = fixture
            .evidence
            .get_stage(fixture.stage_run_id.clone())
            .await
            .expect("get")
            .expect("record");
        assert_eq!(record.state, StageState::Running);
        assert!(
            fixture
                .objects
                .exists(&manifest_key(&record))
                .await
                .expect("manifest"),
            "a transient {status} failure removed the manifest"
        );
        assert!(fixture.queue.keys().is_empty());
    }
}

#[tokio::test]
async fn a_definitive_stage_computed_rejection_removes_the_manifest() {
    let fixture = Fixture::new(b"computed-rejected").await;
    let services = services_with_computed_status(&fixture, 400);
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &services,
        &dispatch(Arc::new(Success(output().files))),
    )
    .await
    .expect("process");
    assert_eq!(outcome, StageProcessOutcome::Skipped);
    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.state, StageState::Running);
    assert!(
        !fixture
            .objects
            .exists(&manifest_key(&record))
            .await
            .expect("manifest"),
        "a definitive rejection left the manifest visible"
    );
    assert!(fixture.queue.keys().is_empty());
}

#[tokio::test]
async fn a_kind_without_an_executor_fails_instead_of_succeeding() {
    let fixture = Fixture::new(b"no-executor").await;
    let outcome = process_stage(
        fixture.stage_run_id.clone(),
        None,
        false,
        &fixture.services,
        &quantrule_backtest_service::stage::StageDispatch::new(),
    )
    .await
    .expect("process");
    assert_eq!(outcome, StageProcessOutcome::Failed);
    let record = fixture
        .evidence
        .get_stage(fixture.stage_run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.state, StageState::Failed);
    assert!(
        record
            .error
            .as_deref()
            .is_some_and(|error| error.contains("no executor")),
        "{:?}",
        record.error
    );
}
