//! Cancellation at each of the four documented boundaries.

use super::support::*;

/// An evidence client that cancels the run as the computed write lands.
#[derive(Clone)]
struct CancelOnComputed {
    inner: MemoryEvidence,
}

impl EvidenceClient for CancelOnComputed {
    fn claim(
        &self,
        run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> quantrule_runtime::adapters::BoxFuture<
        Result<quantrule_service_api::RunClaimOutcome, ClientError>,
    > {
        self.inner.claim(run_id, holder, continuation)
    }

    fn heartbeat(
        &self,
        run_id: String,
        holder: String,
        term: u64,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.heartbeat(run_id, holder, term)
    }

    fn get_run(
        &self,
        run_id: String,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<Option<RunRecord>, ClientError>> {
        self.inner.get_run(run_id)
    }

    fn computed(
        &self,
        run_id: String,
        _term: u64,
        _digest: Digest,
        _artifacts: Vec<ArtifactRef>,
        _stages: Vec<quantrule_api::StageProgress>,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<RunRecord, ClientError>> {
        let inner = self.inner.clone();
        Box::pin(async move {
            let profile = ProfileId::parse("default").expect("profile");
            let _ = inner.cancel(&profile, run_id.clone()).await?;
            let record =
                inner
                    .get_run(run_id)
                    .await?
                    .ok_or_else(|| ClientError::InvalidResponse {
                        service: Service::Evidence,
                        message: "the run vanished".to_owned(),
                    })?;
            Ok(record)
        })
    }

    fn failed(
        &self,
        run_id: String,
        term: u64,
        error: String,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.failed(run_id, term, error, stages)
    }

    fn add_stage_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
        kind: quantrule_service_api::StageArtifactReferenceKind,
    ) -> quantrule_runtime::adapters::BoxFuture<
        Result<quantrule_service_api::StageArtifactReferenceCount, ClientError>,
    > {
        self.inner
            .add_stage_artifact_reference(profile, artifact_id, reference_id, kind)
    }

    fn release_stage_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
    ) -> quantrule_runtime::adapters::BoxFuture<
        Result<quantrule_service_api::StageArtifactReferenceCount, ClientError>,
    > {
        self.inner
            .release_stage_artifact_reference(profile, artifact_id, reference_id)
    }
}

#[tokio::test]
async fn a_cancel_after_the_manifest_write_removes_it() {
    let fixture = fixture().await;
    let services = services_with(
        &fixture,
        Arc::new(CancelOnComputed {
            inner: fixture.runs.clone(),
        }),
        Arc::clone(&fixture.services.data),
        Arc::clone(&fixture.services.model),
    );
    assert_eq!(
        process(fixture.run_id.clone(), None, &services)
            .await
            .expect("process"),
        ProcessOutcome::Skipped
    );
    let record = fixture
        .runs
        .get_any(fixture.run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.status, RunState::Cancelled);
    assert!(record.digest.is_none());
    assert!(record.artifacts.is_empty());
    assert!(
        !fixture
            .objects
            .exists(&RunManifest::term_key(&fixture.run_id, 1))
            .await
            .expect("manifest"),
        "a cancelled run left its manifest"
    );
    assert!(
        !fixture
            .objects
            .exists(&RunManifest::key(&fixture.run_id))
            .await
            .expect("manifest"),
        "a cancelled run left the shared manifest"
    );
    assert!(fixture.queue.keys().is_empty());
}

/// An evidence client that reports the run missing on the Nth status check.
#[derive(Clone)]
struct MissingOnCheck {
    inner: MemoryEvidence,
    missing_on: usize,
    checks: Arc<Mutex<usize>>,
}

impl EvidenceClient for MissingOnCheck {
    fn claim(
        &self,
        run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> quantrule_runtime::adapters::BoxFuture<
        Result<quantrule_service_api::RunClaimOutcome, ClientError>,
    > {
        self.inner.claim(run_id, holder, continuation)
    }

    fn heartbeat(
        &self,
        run_id: String,
        holder: String,
        term: u64,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.heartbeat(run_id, holder, term)
    }

    fn get_run(
        &self,
        run_id: String,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<Option<RunRecord>, ClientError>> {
        let inner = self.inner.clone();
        let checks = Arc::clone(&self.checks);
        let missing_on = self.missing_on;
        Box::pin(async move {
            let count = {
                let mut checks = checks.lock().expect("the check counter");
                *checks += 1;
                *checks
            };
            if count == missing_on {
                return Ok(None);
            }
            inner.get_run(run_id).await
        })
    }

    fn computed(
        &self,
        run_id: String,
        term: u64,
        digest: Digest,
        artifacts: Vec<ArtifactRef>,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.computed(run_id, term, digest, artifacts, stages)
    }

    fn failed(
        &self,
        run_id: String,
        term: u64,
        error: String,
        stages: Vec<quantrule_api::StageProgress>,
    ) -> quantrule_runtime::adapters::BoxFuture<Result<RunRecord, ClientError>> {
        self.inner.failed(run_id, term, error, stages)
    }

    fn add_stage_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
        kind: quantrule_service_api::StageArtifactReferenceKind,
    ) -> quantrule_runtime::adapters::BoxFuture<
        Result<quantrule_service_api::StageArtifactReferenceCount, ClientError>,
    > {
        self.inner
            .add_stage_artifact_reference(profile, artifact_id, reference_id, kind)
    }

    fn release_stage_artifact_reference(
        &self,
        profile: ProfileId,
        artifact_id: Digest,
        reference_id: String,
    ) -> quantrule_runtime::adapters::BoxFuture<
        Result<quantrule_service_api::StageArtifactReferenceCount, ClientError>,
    > {
        self.inner
            .release_stage_artifact_reference(profile, artifact_id, reference_id)
    }
}

#[tokio::test]
async fn a_missing_run_after_the_manifest_write_removes_it() {
    let fixture = fixture().await;
    let services = services_with(
        &fixture,
        Arc::new(MissingOnCheck {
            inner: fixture.runs.clone(),
            missing_on: 6,
            checks: Arc::new(Mutex::new(0)),
        }),
        Arc::clone(&fixture.services.data),
        Arc::clone(&fixture.services.model),
    );
    assert_eq!(
        process(fixture.run_id.clone(), None, &services)
            .await
            .expect("process"),
        ProcessOutcome::Skipped
    );
    assert!(
        !fixture
            .objects
            .exists(&RunManifest::term_key(&fixture.run_id, 1))
            .await
            .expect("manifest"),
        "an erased run left its manifest"
    );
    let record = fixture
        .runs
        .get_any(fixture.run_id.clone())
        .await
        .expect("get")
        .expect("record");
    assert_eq!(record.status, RunState::Running);
    assert!(record.digest.is_none());
}

#[tokio::test]
async fn a_cancel_at_each_boundary_leaves_no_artifact() {
    for boundary in 1..=6 {
        let fixture = fixture().await;
        let evidence = BoundaryEvidence {
            inner: fixture.runs.clone(),
            cancel_on: boundary,
            checks: Arc::new(Mutex::new(0)),
        };
        let services = services_with(
            &fixture,
            Arc::new(evidence),
            Arc::clone(&fixture.services.data),
            Arc::clone(&fixture.services.model),
        );
        assert_eq!(
            process(fixture.run_id.clone(), None, &services)
                .await
                .expect("process"),
            ProcessOutcome::Skipped,
            "boundary {boundary}"
        );
        let record = fixture
            .runs
            .get_any(fixture.run_id.clone())
            .await
            .expect("get")
            .expect("record");
        assert_eq!(record.status, RunState::Running, "boundary {boundary}");
        assert!(record.digest.is_none(), "boundary {boundary}");
        assert!(record.artifacts.is_empty(), "boundary {boundary}");
        assert!(
            !fixture
                .objects
                .exists(&RunManifest::key(&fixture.run_id))
                .await
                .expect("manifest"),
            "boundary {boundary} published a manifest"
        );
        if boundary < 3 {
            assert!(
                fixture
                    .objects
                    .keys()
                    .iter()
                    .all(|key| !key.starts_with("artifacts/")),
                "boundary {boundary} wrote an artifact"
            );
        }
        assert!(
            fixture.queue.keys().is_empty(),
            "boundary {boundary} published a terminal message"
        );
        let expected_model_calls = usize::from(boundary > 2);
        assert_eq!(
            fixture.model.calls(),
            expected_model_calls,
            "boundary {boundary}"
        );
    }
}
