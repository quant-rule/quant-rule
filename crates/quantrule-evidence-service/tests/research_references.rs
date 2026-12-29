//! Research dataset-reference ownership across create conflicts.

mod common;
mod research_routes_support;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{
    BaselineRecord, Digest, ImprovementDecision, ImprovementManifest, ImprovementPartition,
    ImprovementRunDetail, ImprovementRunSummary, ImprovementTier, InvalidationRecord, ProfileId,
    RunId,
};
use quantrule_evidence_service::outbox::RunOutbox;
use quantrule_evidence_service::releases::ReferenceReleaseLog;
use quantrule_evidence_service::research::ledger::store::ResearchNotification;
use quantrule_evidence_service::research::{
    CreateOutcome, DecisionWrite, ImprovementStore, ImprovementStoreError, MemoryImprovementStore,
    ResearchArchiveOutcome, ResearchDatasetReference, ResearchEraseOutcome,
};
use quantrule_evidence_service::runs::RunStore;
use quantrule_evidence_service::{EvidenceServices, EvidenceState};
use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::{Config, HealthRegistry};
use research_routes_support::{create, create_body, harness, profile, send};

/// A store that hides the rerun lookup, as two racing creates can.
struct RacedCreate {
    inner: Arc<MemoryImprovementStore>,
    existing: ImprovementRunDetail,
}

impl ImprovementStore for RacedCreate {
    fn create(
        &self,
        _profile: ProfileId,
        _manifest: ImprovementManifest,
        _created_at: String,
    ) -> BoxFuture<Result<CreateOutcome, ImprovementStoreError>> {
        let existing = self.existing.clone();
        Box::pin(async move { Ok(CreateOutcome::Existing(existing)) })
    }

    fn find_rerun(
        &self,
        _profile: ProfileId,
        _manifest: ImprovementManifest,
    ) -> BoxFuture<Result<Option<ImprovementRunDetail>, ImprovementStoreError>> {
        Box::pin(async { Ok(None) })
    }

    fn allocate_improvement_sequence(
        &self,
        profile: ProfileId,
        tier: ImprovementTier,
        date: String,
    ) -> BoxFuture<Result<u32, ImprovementStoreError>> {
        self.inner
            .allocate_improvement_sequence(profile, tier, date)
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

    fn pending_research_notifications(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ResearchNotification>, ImprovementStoreError>> {
        self.inner.pending_research_notifications(limit)
    }

    fn research_notification_published(
        &self,
        event_id: i64,
    ) -> BoxFuture<Result<(), ImprovementStoreError>> {
        self.inner.research_notification_published(event_id)
    }

    fn research_notification_failed(
        &self,
        event_id: i64,
        error: String,
    ) -> BoxFuture<Result<(), ImprovementStoreError>> {
        self.inner.research_notification_failed(event_id, error)
    }

    fn list(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ImprovementRunSummary>, ImprovementStoreError>> {
        self.inner.list(profile, limit)
    }

    fn list_including_archived(
        &self,
        profile: ProfileId,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ImprovementRunSummary>, ImprovementStoreError>> {
        self.inner.list_including_archived(profile, limit)
    }

    fn list_filtered(
        &self,
        profile: ProfileId,
        tier: Option<quantrule_api::ImprovementTier>,
        state: Option<quantrule_api::ImprovementRunState>,
        include_archived: bool,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ImprovementRunSummary>, ImprovementStoreError>> {
        self.inner
            .list_filtered(profile, tier, state, include_archived, limit)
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
        limit: usize,
    ) -> BoxFuture<Result<Vec<ResearchDatasetReference>, ImprovementStoreError>> {
        self.inner.submitted_datasets(limit)
    }

    fn mark_reconciled(
        &self,
        profile: ProfileId,
        kind: &str,
        record_key: String,
    ) -> BoxFuture<Result<(), ImprovementStoreError>> {
        self.inner.mark_reconciled(profile, kind, record_key)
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

#[tokio::test]
async fn an_archived_id_is_not_reused_and_keeps_its_dataset_reference() {
    let harness = harness();
    let first = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;
    let first_id = first.improvement_id.clone();
    let data_version = first.manifest.data_version.to_string();
    let first_reference = format!("research:{first_id}");

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{first_id}/archive"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);

    let mut body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    body["hypothesis"] = serde_json::json!("the next pre-registered hypothesis holds");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let second: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_ne!(second.improvement_id, first_id);
    assert!(second.improvement_id.ends_with("-02"));

    assert_eq!(
        harness
            .data
            .reference_ids(&profile("default"), &data_version),
        vec![
            first_reference,
            format!("research:{}", second.improvement_id),
        ]
    );
}

#[tokio::test]
async fn a_raced_duplicate_create_releases_its_new_reference() {
    let harness = harness();
    let existing = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;
    let data_version = existing.manifest.data_version.to_string();
    let existing_reference = format!("research:{}", existing.improvement_id);
    let store = Arc::new(RacedCreate {
        inner: Arc::clone(&harness.improvements),
        existing,
    });
    let state = Arc::new(EvidenceState::with_services(
        &Config::default(),
        HealthRegistry::new(),
        EvidenceServices {
            improvements: Some(store),
            runs: Some(Arc::clone(&harness.runs) as Arc<dyn RunStore>),
            outbox: Some(Arc::clone(&harness.runs) as Arc<dyn RunOutbox>),
            releases: Some(Arc::clone(&harness.runs) as Arc<dyn ReferenceReleaseLog>),
            objects: Some(Arc::new(harness.objects.clone())),
            queue: Some(Arc::new(harness.queue.clone())),
            data: Some(Arc::clone(&harness.data) as Arc<dyn quantrule_runtime::client::DataClient>),
            ..EvidenceServices::default()
        },
    ));
    let response = send(
        state,
        "default",
        Method::POST,
        "/research/runs",
        Some(create_body(
            ImprovementTier::Model,
            ImprovementPartition::ModelDev,
        )),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        harness
            .data
            .reference_ids(&profile("default"), &data_version),
        vec![existing_reference],
        "the raced create's own reference must be released"
    );
}

#[tokio::test]
async fn concurrent_creates_keep_both_dataset_references() {
    let harness = harness();

    let mut second_body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    second_body["hypothesis"] = serde_json::json!("the concurrent hypothesis holds");
    let (first, second) = tokio::join!(
        send(
            harness.state.clone(),
            "default",
            Method::POST,
            "/research/runs",
            Some(create_body(
                ImprovementTier::Model,
                ImprovementPartition::ModelDev,
            )),
        ),
        send(
            harness.state.clone(),
            "default",
            Method::POST,
            "/research/runs",
            Some(second_body),
        ),
    );
    assert_eq!(first.status(), StatusCode::CREATED);
    assert_eq!(second.status(), StatusCode::CREATED);
    let first: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(first).await).expect("first detail");
    let second: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(second).await).expect("second detail");
    assert_ne!(first.improvement_id, second.improvement_id);
    assert_eq!(
        &first.manifest.created_utc[..10],
        &second.manifest.created_utc[..10],
        "the concurrent creates crossed a UTC midnight"
    );

    let data_version = first.manifest.data_version.to_string();
    let mut expected = vec![
        format!("research:{}", first.improvement_id),
        format!("research:{}", second.improvement_id),
    ];
    expected.sort();
    assert_eq!(
        harness
            .data
            .reference_ids(&profile("default"), &data_version),
        expected
    );
}
