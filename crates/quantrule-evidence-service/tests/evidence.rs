//! The evidence finalizer over in-memory services.

mod common;

use std::sync::{Arc, Mutex};

use quantrule_api::{
    ArtifactRef, Digest, ProfileId, RunState, RunSummary, StageName, StageProgress, StageStatus,
};
use quantrule_evidence_service::evidence::{
    EvidenceError, EvidenceServices, FinalizeOutcome, RunManifest, digest, finalize,
};
use quantrule_evidence_service::leader::LeaderLease;
use quantrule_evidence_service::runs::{
    CancelOutcome, ClaimOutcome, MemoryRuns, NewRun, RunArchiveOutcome, RunDatasetReference,
    RunEraseOutcome, RunRecord, RunStageCitation, RunStore, RunStoreError, SubmitOutcome, derive,
};
use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, StoreError};

fn profile(name: &str) -> ProfileId {
    ProfileId::parse(name).expect("profile")
}

fn new_run(suffix: &str) -> NewRun {
    let data_version = Digest::sha256(b"data");
    let config_hash = Digest::sha256(b"config");
    let image_digest = Digest::sha256(suffix.as_bytes());
    NewRun {
        run_id: derive(
            &data_version,
            &config_hash,
            "model:price-core@2026-12-12",
            &image_digest,
        ),
        lineage: Vec::new(),
        config_id: "cfg_abc".to_owned(),
        data_version,
        config_hash,
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest,
        model_artifact_id: None,
        owner: "default".to_owned(),
        submitted_at: "2026-11-13T00:00:00Z".to_owned(),
    }
}

fn computed_stages() -> Vec<StageProgress> {
    [
        StageName::Data,
        StageName::Model,
        StageName::Backtest,
        StageName::Evidence,
    ]
    .into_iter()
    .map(|name| StageProgress {
        name,
        state: if name == StageName::Evidence {
            StageStatus::Pending
        } else {
            StageStatus::Done
        },
        elapsed_ms: None,
    })
    .collect()
}

#[derive(Clone)]
struct CompleteFails {
    inner: MemoryRuns,
    fail: Arc<Mutex<bool>>,
}

impl RunStore for CompleteFails {
    fn submit(
        &self,
        profile: ProfileId,
        run: NewRun,
    ) -> BoxFuture<Result<SubmitOutcome, RunStoreError>> {
        self.inner.submit(profile, run)
    }

    fn list(
        &self,
        profile: ProfileId,
        status: Option<RunState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunSummary>, RunStoreError>> {
        self.inner.list(profile, status, limit)
    }

    fn get(
        &self,
        profile: ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<Option<RunRecord>, RunStoreError>> {
        self.inner.get(profile, run_id)
    }

    fn list_including_archived(
        &self,
        profile: ProfileId,
        status: Option<RunState>,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunSummary>, RunStoreError>> {
        self.inner.list_including_archived(profile, status, limit)
    }

    fn archive(
        &self,
        profile: ProfileId,
        run_id: String,
        archived_at: String,
    ) -> BoxFuture<Result<RunArchiveOutcome, RunStoreError>> {
        self.inner.archive(profile, run_id, archived_at)
    }

    fn erase(
        &self,
        profile: ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<RunEraseOutcome, RunStoreError>> {
        self.inner.erase(profile, run_id)
    }

    fn submitted_datasets(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunDatasetReference>, RunStoreError>> {
        self.inner.submitted_datasets(limit)
    }

    fn stage_citations(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<RunStageCitation>, RunStoreError>> {
        self.inner.stage_citations(limit)
    }

    fn mark_reconciled(
        &self,
        profile: ProfileId,
        kind: &str,
        record_key: String,
    ) -> BoxFuture<Result<(), RunStoreError>> {
        self.inner.mark_reconciled(profile, kind, record_key)
    }

    fn cancel(
        &self,
        profile: ProfileId,
        run_id: String,
    ) -> BoxFuture<Result<CancelOutcome, RunStoreError>> {
        self.inner.cancel(profile, run_id)
    }

    fn get_any(&self, run_id: String) -> BoxFuture<Result<Option<RunRecord>, RunStoreError>> {
        self.inner.get_any(run_id)
    }

    fn submitters(&self, run_id: String) -> BoxFuture<Result<Vec<ProfileId>, RunStoreError>> {
        self.inner.submitters(run_id)
    }

    fn claim(
        &self,
        run_id: String,
        holder: String,
        continuation: Option<u64>,
    ) -> BoxFuture<Result<ClaimOutcome, RunStoreError>> {
        self.inner.claim(run_id, holder, continuation)
    }

    fn heartbeat(
        &self,
        run_id: String,
        holder: String,
        term: u64,
    ) -> BoxFuture<Result<quantrule_evidence_service::runs::HeartbeatOutcome, RunStoreError>> {
        self.inner.heartbeat(run_id, holder, term)
    }

    fn computed(
        &self,
        run_id: String,
        term: u64,
        digest: Digest,
        artifacts: Vec<ArtifactRef>,
        stages: Vec<StageProgress>,
    ) -> BoxFuture<Result<RunRecord, RunStoreError>> {
        self.inner.computed(run_id, term, digest, artifacts, stages)
    }

    fn complete(
        &self,
        run_id: String,
        term: u64,
        leader_term: u64,
        digest: Digest,
        artifacts: Vec<ArtifactRef>,
        stages: Vec<StageProgress>,
    ) -> BoxFuture<Result<RunRecord, RunStoreError>> {
        let inner = self.inner.clone();
        let fail = Arc::clone(&self.fail);
        Box::pin(async move {
            let should_fail = {
                let mut fail = fail
                    .lock()
                    .map_err(|_| RunStoreError("the crash flag is poisoned".to_owned()))?;
                if *fail {
                    *fail = false;
                    true
                } else {
                    false
                }
            };
            if should_fail {
                return Err(RunStoreError("the evidence process was killed".to_owned()));
            }
            inner
                .complete(run_id, term, leader_term, digest, artifacts, stages)
                .await
        })
    }

    fn fail_finalization(
        &self,
        run_id: String,
        term: u64,
        leader_term: u64,
        error: String,
        stages: Vec<StageProgress>,
    ) -> BoxFuture<Result<RunRecord, RunStoreError>> {
        self.inner
            .fail_finalization(run_id, term, leader_term, error, stages)
    }

    fn fail(
        &self,
        run_id: String,
        term: u64,
        error: String,
        stages: Vec<StageProgress>,
    ) -> BoxFuture<Result<RunRecord, RunStoreError>> {
        self.inner.fail(run_id, term, error, stages)
    }
}

/// An object store whose next read fails, as a transient network error.
#[derive(Clone)]
struct StoreFailsOnce {
    inner: common::MemoryObjects,
    fail_next: Arc<Mutex<bool>>,
}

impl ObjectStore for StoreFailsOnce {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        self.inner.put(key, bytes)
    }

    fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        let inner = self.inner.clone();
        let key = key.to_owned();
        let fail_next = Arc::clone(&self.fail_next);
        Box::pin(async move {
            let fail = {
                let mut fail = fail_next
                    .lock()
                    .map_err(|_| StoreError("the fail flag is poisoned".to_owned()))?;
                if *fail {
                    *fail = false;
                    true
                } else {
                    false
                }
            };
            if fail {
                return Err(StoreError("the object store timed out".to_owned()));
            }
            inner.get(&key).await
        })
    }

    fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
        self.inner.exists(key)
    }

    fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
        self.inner.delete(key)
    }
}

struct Fixture {
    runs: MemoryRuns,
    objects: common::MemoryObjects,
    run_id: String,
    term: u64,
    leader_term: u64,
}

async fn fixture(suffix: &str) -> Fixture {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let submitted = runs
        .submit(profile("default"), new_run(suffix))
        .await
        .expect("submit");
    let run_id = submitted.record().run_id.to_string();
    let claimed = runs
        .claim(run_id.clone(), "test-worker".to_owned(), None)
        .await
        .expect("claim");
    let ClaimOutcome::Claimed(record) = claimed else {
        panic!("the run was not claimable");
    };
    let term = record.lease_term;
    let leader_term = runs
        .leader_lease()
        .acquire("test-evidence".to_owned())
        .await
        .expect("leader lease")
        .expect("this process is the leader");
    Fixture {
        runs,
        objects,
        run_id,
        term,
        leader_term,
    }
}

impl Fixture {
    fn services(&self) -> EvidenceServices {
        EvidenceServices {
            runs: Arc::new(self.runs.clone()) as Arc<dyn RunStore>,
            objects: Arc::new(self.objects.clone()),
            queue: None,
        }
    }

    /// Write one content-addressed blob and return its reference.
    async fn put(&self, name: &str, bytes: &[u8]) -> ArtifactRef {
        let sha256 = Digest::sha256(bytes);
        let key = RunManifest::blob_key(&sha256);
        self.objects.put(&key, bytes.to_vec()).await.expect("put");
        ArtifactRef {
            name: name.to_owned(),
            bytes: bytes.len() as u64,
            sha256,
        }
    }

    /// Publish a manifest for these references.
    async fn manifest(&self, artifacts: &[ArtifactRef]) -> RunManifest {
        let manifest =
            RunManifest::from_artifacts(&self.run_id, artifacts).expect("manifest artifacts");
        self.objects
            .put(
                &RunManifest::key(&self.run_id),
                manifest.to_bytes().expect("manifest bytes"),
            )
            .await
            .expect("manifest");
        manifest
    }

    /// Record the computed set; the manifest is written separately so a test
    /// can omit or disagree with it.
    async fn computed(
        &self,
        artifacts: Vec<ArtifactRef>,
        digest: Digest,
        stages: Vec<StageProgress>,
    ) -> RunRecord {
        self.runs
            .computed(self.run_id.clone(), self.term, digest, artifacts, stages)
            .await
            .expect("computed")
    }

    /// Publish the manifest and then record the same set.
    async fn publish(
        &self,
        artifacts: &[ArtifactRef],
        record_digest: Option<Digest>,
        stages: Vec<StageProgress>,
    ) -> RunRecord {
        let manifest = self.manifest(artifacts).await;
        self.computed(
            artifacts.to_vec(),
            record_digest.unwrap_or_else(|| manifest.digest.clone()),
            stages,
        )
        .await
    }

    async fn record(&self) -> RunRecord {
        self.runs
            .get_any(self.run_id.clone())
            .await
            .expect("get")
            .expect("record")
    }

    async fn finalize(&self) -> Result<FinalizeOutcome, EvidenceError> {
        finalize(self.run_id.clone(), &self.services(), self.leader_term).await
    }

    async fn finalize_with_objects(
        &self,
        objects: Arc<dyn ObjectStore>,
    ) -> Result<FinalizeOutcome, EvidenceError> {
        let services = EvidenceServices {
            runs: Arc::new(self.runs.clone()) as Arc<dyn RunStore>,
            objects,
            queue: None,
        };
        finalize(self.run_id.clone(), &services, self.leader_term).await
    }
}

#[tokio::test]
async fn a_computed_run_is_finalized_without_a_whole_file_get() {
    let fixture = fixture("streamed-finalize").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    let artifacts = vec![results];
    fixture.publish(&artifacts, None, computed_stages()).await;
    let outcome = fixture
        .finalize_with_objects(Arc::new(common::NoGetObjects::new(&fixture.objects)))
        .await
        .expect("the streamed finalize");
    assert_eq!(outcome, FinalizeOutcome::Succeeded);
}

#[tokio::test]
async fn a_computed_run_is_verified_and_finished() {
    let fixture = fixture("ok").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    let trades = fixture.put("trades.csv", b"entry,exit\n").await;
    let provenance = fixture.put("provenance.json", b"{\"image\":\"I1\"}").await;
    let artifacts = vec![results, trades, provenance.clone()];
    let canonical = digest(&artifacts);
    assert_ne!(
        canonical,
        digest(&[provenance]),
        "provenance is excluded from the digest"
    );
    fixture
        .publish(&artifacts, Some(canonical.clone()), computed_stages())
        .await;

    assert_eq!(
        fixture.finalize().await.expect("finalize"),
        FinalizeOutcome::Succeeded
    );
    let record = fixture.record().await;
    assert_eq!(record.status, RunState::Succeeded);
    assert_eq!(record.digest, Some(canonical));
    assert_eq!(record.error, None);
    let evidence_stage = record
        .stages
        .iter()
        .find(|stage| stage.name == StageName::Evidence)
        .expect("evidence stage");
    assert_eq!(evidence_stage.state, StageStatus::Done);
    assert!(
        fixture
            .objects
            .exists(&RunManifest::key(&fixture.run_id))
            .await
            .expect("manifest")
    );
    assert!(
        !fixture
            .objects
            .exists(&format!("runs/{}/results.json", fixture.run_id))
            .await
            .expect("per-name key")
    );
}

#[tokio::test]
async fn a_finalize_crash_leaves_the_run_running() {
    let fixture = fixture("crash").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    fixture
        .publish(std::slice::from_ref(&results), None, computed_stages())
        .await;
    let services = EvidenceServices {
        runs: Arc::new(CompleteFails {
            inner: fixture.runs.clone(),
            fail: Arc::new(Mutex::new(true)),
        }),
        objects: Arc::new(fixture.objects.clone()),
        queue: None,
    };
    let error = finalize(fixture.run_id.clone(), &services, fixture.leader_term)
        .await
        .expect_err("the crash must surface");
    assert!(matches!(error, EvidenceError::Store(_)), "{error:?}");

    let record = fixture.record().await;
    assert_eq!(record.status, RunState::Running);
    assert!(!record.artifacts.is_empty());
    let evidence_stage = record
        .stages
        .iter()
        .find(|stage| stage.name == StageName::Evidence)
        .expect("evidence stage");
    assert_eq!(evidence_stage.state, StageStatus::Pending);

    // Restart: the manifest and blobs are complete, so a second pass finishes.
    assert_eq!(
        fixture.finalize().await.expect("restart"),
        FinalizeOutcome::Succeeded
    );
    assert_eq!(fixture.record().await.status, RunState::Succeeded);
}

#[tokio::test]
async fn a_transient_store_failure_keeps_the_run_running_and_retries() {
    let fixture = fixture("store-once").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    fixture
        .publish(std::slice::from_ref(&results), None, computed_stages())
        .await;
    let services = EvidenceServices {
        runs: Arc::new(fixture.runs.clone()),
        objects: Arc::new(StoreFailsOnce {
            inner: fixture.objects.clone(),
            fail_next: Arc::new(Mutex::new(true)),
        }),
        queue: None,
    };
    let error = finalize(fixture.run_id.clone(), &services, fixture.leader_term)
        .await
        .expect_err("the transient store error must surface");
    assert!(matches!(error, EvidenceError::Store(_)), "{error:?}");

    let record = fixture.record().await;
    assert_eq!(record.status, RunState::Running);
    assert_eq!(record.error, None);
    assert_eq!(record.artifacts.len(), 1);
    let evidence_stage = record
        .stages
        .iter()
        .find(|stage| stage.name == StageName::Evidence)
        .expect("evidence stage");
    assert_eq!(evidence_stage.state, StageStatus::Pending);

    // The retry reads the same manifest and finishes the run.
    assert_eq!(
        fixture.finalize().await.expect("retry"),
        FinalizeOutcome::Succeeded
    );
    assert_eq!(fixture.record().await.status, RunState::Succeeded);
}

#[tokio::test]
async fn a_missing_manifest_blocks_success() {
    let fixture = fixture("no-manifest").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    fixture
        .computed(
            vec![results.clone()],
            digest(std::slice::from_ref(&results)),
            computed_stages(),
        )
        .await;
    assert_eq!(
        fixture.finalize().await.expect("finalize"),
        FinalizeOutcome::Failed
    );
    let record = fixture.record().await;
    assert_eq!(record.status, RunState::Failed);
    assert!(
        record
            .error
            .as_deref()
            .is_some_and(|error| error.contains("no artifact manifest"))
    );
}

#[tokio::test]
async fn a_manifest_that_disagrees_with_the_run_blocks_success() {
    let fixture = fixture("disagree").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    let other = fixture.put("other.csv", b"a,b\n").await;
    let manifest = fixture.manifest(std::slice::from_ref(&other)).await;
    fixture
        .computed(vec![results], manifest.digest.clone(), computed_stages())
        .await;
    assert_eq!(
        fixture.finalize().await.expect("finalize"),
        FinalizeOutcome::Failed
    );
    let record = fixture.record().await;
    assert_eq!(record.status, RunState::Failed);
    assert!(
        record
            .error
            .as_deref()
            .is_some_and(|error| error.contains("does not match the run record"))
    );
}

#[tokio::test]
async fn a_missing_artifact_blocks_success() {
    let fixture = fixture("missing").await;
    let missing = ArtifactRef {
        name: "results.json".to_owned(),
        bytes: 2,
        sha256: Digest::sha256(b"{}"),
    };
    let manifest = fixture.manifest(std::slice::from_ref(&missing)).await;
    fixture
        .computed(vec![missing], manifest.digest.clone(), computed_stages())
        .await;
    assert_eq!(
        fixture.finalize().await.expect("finalize"),
        FinalizeOutcome::Failed
    );
    let record = fixture.record().await;
    assert_eq!(record.status, RunState::Failed);
    assert!(
        record
            .error
            .as_deref()
            .is_some_and(|error| error.contains("missing"))
    );
    let evidence_stage = record
        .stages
        .iter()
        .find(|stage| stage.name == StageName::Evidence)
        .expect("evidence stage");
    assert_eq!(evidence_stage.state, StageStatus::Failed);
}

#[tokio::test]
async fn one_changed_artifact_blocks_success() {
    let fixture = fixture("changed").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    fixture
        .publish(std::slice::from_ref(&results), None, computed_stages())
        .await;
    let key = RunManifest::blob_key(&results.sha256);
    fixture
        .objects
        .put(&key, b"{\"profit\":9}".to_vec())
        .await
        .expect("overwrite");
    assert_eq!(
        fixture.finalize().await.expect("finalize"),
        FinalizeOutcome::Failed
    );
    let record = fixture.record().await;
    assert_eq!(record.status, RunState::Failed);
    assert!(
        record
            .error
            .as_deref()
            .is_some_and(|error| error.contains("does not match"))
    );
}

#[tokio::test]
async fn a_digest_mismatch_blocks_success() {
    let fixture = fixture("mismatch").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    fixture
        .publish(
            std::slice::from_ref(&results),
            Some(Digest::sha256(b"not-the-artifacts")),
            computed_stages(),
        )
        .await;
    assert_eq!(
        fixture.finalize().await.expect("finalize"),
        FinalizeOutcome::Failed
    );
    let record = fixture.record().await;
    assert_eq!(record.status, RunState::Failed);
    assert_eq!(record.digest, None);
    assert!(
        record
            .error
            .as_deref()
            .is_some_and(|error| error.contains("stored digest"))
    );
}

#[tokio::test]
async fn an_unfinished_stage_blocks_success() {
    let fixture = fixture("unfinished").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    let mut stages = computed_stages();
    for stage in &mut stages {
        if stage.name == StageName::Model {
            stage.state = StageStatus::Pending;
        }
    }
    fixture
        .publish(std::slice::from_ref(&results), None, stages)
        .await;
    assert_eq!(
        fixture.finalize().await.expect("finalize"),
        FinalizeOutcome::Failed
    );
    let record = fixture.record().await;
    assert_eq!(record.status, RunState::Failed);
    assert!(
        record
            .error
            .as_deref()
            .is_some_and(|error| error.contains("model"))
    );
}

#[tokio::test]
async fn a_finished_run_is_not_finalized_again() {
    let fixture = fixture("twice").await;
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    fixture
        .publish(std::slice::from_ref(&results), None, computed_stages())
        .await;
    let services = fixture.services();
    assert_eq!(
        finalize(fixture.run_id.clone(), &services, fixture.leader_term)
            .await
            .expect("first"),
        FinalizeOutcome::Succeeded
    );
    assert_eq!(
        finalize(fixture.run_id.clone(), &services, fixture.leader_term)
            .await
            .expect("second"),
        FinalizeOutcome::Skipped
    );
    assert_eq!(fixture.record().await.status, RunState::Succeeded);
}

#[tokio::test]
async fn a_cancelled_run_is_not_finalized() {
    let fixture = fixture("cancelled").await;
    fixture
        .runs
        .cancel(profile("default"), fixture.run_id.clone())
        .await
        .expect("cancel");
    assert_eq!(
        fixture.finalize().await.expect("finalize"),
        FinalizeOutcome::Skipped
    );
    assert_eq!(fixture.record().await.status, RunState::Cancelled);
}

#[tokio::test]
async fn two_profiles_share_one_finalized_run() {
    let fixture = fixture("shared").await;
    let submitted = fixture
        .runs
        .submit(profile("alpha"), new_run("shared"))
        .await
        .expect("submit");
    assert_eq!(submitted.record().run_id.to_string(), fixture.run_id);
    let results = fixture.put("results.json", b"{\"profit\":1}").await;
    fixture
        .publish(std::slice::from_ref(&results), None, computed_stages())
        .await;
    assert_eq!(
        fixture.finalize().await.expect("finalize"),
        FinalizeOutcome::Succeeded
    );
    for name in ["default", "alpha"] {
        let record = fixture
            .runs
            .get(profile(name), fixture.run_id.clone())
            .await
            .expect("get")
            .expect("record");
        assert_eq!(record.status, RunState::Succeeded);
    }
    assert!(
        fixture
            .runs
            .get(profile("beta"), fixture.run_id)
            .await
            .expect("get")
            .is_none()
    );
}
