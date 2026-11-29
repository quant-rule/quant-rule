//! A store wrapper that makes two research creates allocate the same id.
//!
//! The first two list calls wait at a barrier, so both route handlers compute
//! their next id from the same snapshot before either create is written. Every
//! other call is delegated unchanged.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use quantrule_api::{
    BaselineRecord, Digest, ImprovementDecision, ImprovementManifest, ImprovementRunDetail,
    ImprovementRunSummary, InvalidationRecord, ProfileId, RunId,
};
use quantrule_evidence_service::research::{
    CreateOutcome, DecisionWrite, ImprovementStore, ImprovementStoreError, MemoryImprovementStore,
    ResearchArchiveOutcome, ResearchDatasetReference, ResearchEraseOutcome,
};
use quantrule_runtime::adapters::BoxFuture;
use tokio::sync::Barrier;

/// The wrapper used by the concurrent-create regression test.
pub struct RacingStore {
    inner: Arc<MemoryImprovementStore>,
    barrier: Arc<Barrier>,
    list_calls: Arc<AtomicUsize>,
}

impl RacingStore {
    /// Wrap a memory store; the first two list calls arrive together.
    pub fn new(inner: Arc<MemoryImprovementStore>) -> Self {
        Self {
            inner,
            barrier: Arc::new(Barrier::new(2)),
            list_calls: Arc::new(AtomicUsize::new(0)),
        }
    }

    fn wait_for_the_pair(&self) -> BoxFuture<()> {
        let barrier = Arc::clone(&self.barrier);
        let calls = Arc::clone(&self.list_calls);
        Box::pin(async move {
            if calls.fetch_add(1, Ordering::SeqCst) < 2 {
                barrier.wait().await;
            }
        })
    }
}

impl ImprovementStore for RacingStore {
    fn create(
        &self,
        profile: ProfileId,
        manifest: ImprovementManifest,
        created_at: String,
    ) -> BoxFuture<Result<CreateOutcome, ImprovementStoreError>> {
        self.inner.create(profile, manifest, created_at)
    }

    fn link_run(
        &self,
        profile: ProfileId,
        improvement_id: String,
        pipeline_run_id: RunId,
        submitted_at: String,
    ) -> BoxFuture<Result<ImprovementRunDetail, ImprovementStoreError>> {
        self.inner
            .link_run(profile, improvement_id, pipeline_run_id, submitted_at)
    }

    fn link_digest(
        &self,
        profile: ProfileId,
        improvement_id: String,
        canonical_digest: Digest,
    ) -> BoxFuture<Result<ImprovementRunDetail, ImprovementStoreError>> {
        self.inner
            .link_digest(profile, improvement_id, canonical_digest)
    }

    fn decide_with_registry(
        &self,
        profile: ProfileId,
        improvement_id: String,
        write: DecisionWrite,
    ) -> BoxFuture<Result<ImprovementRunDetail, ImprovementStoreError>> {
        self.inner
            .decide_with_registry(profile, improvement_id, write)
    }

    fn decide(
        &self,
        profile: ProfileId,
        improvement_id: String,
        decision: ImprovementDecision,
        note: String,
        decided_at: String,
    ) -> BoxFuture<Result<ImprovementRunDetail, ImprovementStoreError>> {
        self.inner
            .decide(profile, improvement_id, decision, note, decided_at)
    }

    fn list(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ImprovementRunSummary>, ImprovementStoreError>> {
        let rows = self.inner.list(profile, limit);
        let wait = self.wait_for_the_pair();
        Box::pin(async move {
            let rows = rows.await?;
            wait.await;
            Ok(rows)
        })
    }

    fn list_including_archived(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ImprovementRunSummary>, ImprovementStoreError>> {
        let rows = self.inner.list_including_archived(profile, limit);
        let wait = self.wait_for_the_pair();
        Box::pin(async move {
            let rows = rows.await?;
            wait.await;
            Ok(rows)
        })
    }

    fn get(
        &self,
        profile: ProfileId,
        improvement_id: String,
    ) -> BoxFuture<Result<Option<ImprovementRunDetail>, ImprovementStoreError>> {
        self.inner.get(profile, improvement_id)
    }

    fn archive(
        &self,
        profile: ProfileId,
        improvement_id: String,
        archived_at: String,
    ) -> BoxFuture<Result<ResearchArchiveOutcome, ImprovementStoreError>> {
        self.inner.archive(profile, improvement_id, archived_at)
    }

    fn erase(
        &self,
        profile: ProfileId,
        improvement_id: String,
    ) -> BoxFuture<Result<ResearchEraseOutcome, ImprovementStoreError>> {
        self.inner.erase(profile, improvement_id)
    }

    fn submitted_datasets(
        &self,
    ) -> BoxFuture<Result<Vec<ResearchDatasetReference>, ImprovementStoreError>> {
        self.inner.submitted_datasets()
    }

    fn add_baseline(
        &self,
        profile: ProfileId,
        record: BaselineRecord,
    ) -> BoxFuture<Result<BaselineRecord, ImprovementStoreError>> {
        self.inner.add_baseline(profile, record)
    }

    fn add_invalidation(
        &self,
        profile: ProfileId,
        record: InvalidationRecord,
    ) -> BoxFuture<Result<InvalidationRecord, ImprovementStoreError>> {
        self.inner.add_invalidation(profile, record)
    }

    fn baselines(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<BaselineRecord>, ImprovementStoreError>> {
        self.inner.baselines(profile)
    }

    fn invalidations(
        &self,
        profile: ProfileId,
    ) -> BoxFuture<Result<Vec<InvalidationRecord>, ImprovementStoreError>> {
        self.inner.invalidations(profile)
    }
}
