//! Shared harness and helpers for the research-route tests.
//!
//! Each integration test binary uses a different subset of this harness, so an
//! unused helper in one binary is expected rather than dead production code.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use crate::common::body_bytes;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use quantrule_api::{
    ArtifactRef, Digest, ImprovementPartition, ImprovementRunDetail, ImprovementTier,
    PROFILE_HEADER, PackKind, PackProvenance, PackState, ReferenceKind, RunArtifactReference,
};
use quantrule_evidence_service::annotations::{AnnotationStore, MemoryAnnotations};
use quantrule_evidence_service::governance::MemoryGovernanceStore;
use quantrule_evidence_service::leader::LeaderLease;
use quantrule_evidence_service::research::{ImprovementStore, MemoryImprovementStore};
use quantrule_evidence_service::runs::{MemoryRuns, NewRun, RunStore, derive};
use quantrule_evidence_service::{EvidenceServices, EvidenceState, router};
use quantrule_runtime::adapters::memory::MemoryObjects;
use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, Queue, QueueError};
use quantrule_runtime::client::MemoryDataClient;
use quantrule_runtime::{Config, HealthRegistry};
use quantrule_service_api::{ConfigBundle, DatasetObject, RunManifest};
use tower::ServiceExt;

type Messages = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

#[derive(Clone, Default)]
pub struct MemoryQueue {
    inner: Messages,
}

impl Queue for MemoryQueue {
    fn backend(&self) -> Backend {
        Backend::InProcess
    }

    fn publish(&self, key: &str, payload: Vec<u8>) -> BoxFuture<Result<(), QueueError>> {
        let inner = Arc::clone(&self.inner);
        let key = key.to_owned();
        Box::pin(async move {
            inner
                .lock()
                .map_err(|_| QueueError("the queue lock is poisoned".to_owned()))?
                .push((key, payload));
            Ok(())
        })
    }
}

impl MemoryQueue {
    pub fn messages(&self) -> Vec<(String, Vec<u8>)> {
        self.inner.lock().expect("the queue lock").clone()
    }
}

pub struct Harness {
    pub state: Arc<EvidenceState>,
    pub improvements: Arc<MemoryImprovementStore>,
    pub governance: Arc<MemoryGovernanceStore>,
    pub runs: Arc<MemoryRuns>,
    pub objects: MemoryObjects,
    pub queue: MemoryQueue,
    pub data: Arc<MemoryDataClient>,
    pub data_version: Digest,
    pub config_hash: Digest,
    pub image_digest: Digest,
}

pub fn profile(name: &str) -> quantrule_api::ProfileId {
    quantrule_api::ProfileId::parse(name).expect("profile")
}

fn dataset(version: &Digest) -> DatasetObject {
    DatasetObject {
        data_version: version.clone(),
        object_key: format!("datasets/{}", version.as_hex()),
        sha256: version.clone(),
        candles: 10,
        first_bar: quantrule_api::date_to_epoch("2018-01-01"),
        last_bar: quantrule_api::date_to_epoch("2020-12-31"),
        bytes: 100,
    }
}

fn config(id: &str, seed: &[u8], coupled: bool) -> ConfigBundle {
    let run_json = if coupled {
        serde_json::json!({"model_id": "model:price-core@2026-12-12", "strategy": "strategy.json"})
            .to_string()
    } else {
        serde_json::json!({"model_id": "model:price-core@2026-12-12"}).to_string()
    };
    let mut files = BTreeMap::from([
        ("run.json".to_owned(), run_json),
        (
            "data.json".to_owned(),
            r#"{"from":"2018-01-01","to":"2020-12-31"}"#.to_owned(),
        ),
    ]);
    if coupled {
        files.insert(
            "strategy.json".to_owned(),
            r#"{"schema":"quantrule.strategy/v1"}"#.to_owned(),
        );
    }
    ConfigBundle {
        config_id: id.to_owned(),
        references: Vec::new(),
        files,
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(seed)),
    }
}

/// A coupled config with an explicit data window, for the partition test.
pub fn config_with_window(id: &str, seed: &[u8], from: &str, to: &str) -> ConfigBundle {
    let run_json =
        serde_json::json!({"model_id": "model:price-core@2026-12-12", "strategy": "strategy.json"})
            .to_string();
    ConfigBundle {
        config_id: id.to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([
            ("run.json".to_owned(), run_json),
            (
                "strategy.json".to_owned(),
                r#"{"schema":"quantrule.strategy/v1"}"#.to_owned(),
            ),
            (
                "data.json".to_owned(),
                serde_json::json!({"from": from, "to": to}).to_string(),
            ),
        ]),
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(seed)),
    }
}

fn pack_reference(kind: ReferenceKind, pack_kind: PackKind, seed: &[u8]) -> RunArtifactReference {
    let id = Digest::sha256(seed);
    RunArtifactReference {
        kind,
        id: id.clone(),
        hash: id,
        pack: Some(PackProvenance {
            kind: pack_kind,
            name: format!("{pack_kind}-pack"),
            version: "1.0.0".to_owned(),
            owner: "operator".to_owned(),
            state: PackState::Frozen,
        }),
    }
}

/// A coupled v4 config whose data and execution documents use non-default names.
pub fn config_with_custom_filenames(
    id: &str,
    seed: &[u8],
    data_name: &str,
    execution_name: &str,
    from: &str,
    to: &str,
) -> ConfigBundle {
    let run_json = serde_json::json!({
        "schema": "quantrule.run/v4",
        "model_id": "model:price-core@2026-12-12",
        "data": data_name,
        "model": "model.json",
        "execution": execution_name,
        "strategy": "strategy.json"
    })
    .to_string();
    ConfigBundle {
        config_id: id.to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([
            ("run.json".to_owned(), run_json),
            (
                "strategy.json".to_owned(),
                r#"{"schema":"quantrule.strategy/v1"}"#.to_owned(),
            ),
            ("model.json".to_owned(), "{}".to_owned()),
            (
                data_name.to_owned(),
                serde_json::json!({"from": from, "to": to}).to_string(),
            ),
            (
                execution_name.to_owned(),
                serde_json::json!({"fee_rate": 0.001, "slippage_bps": 2.0}).to_string(),
            ),
        ]),
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(seed)),
    }
}

/// A coupled v5 config in fold mode, optionally citing a model artifact.
pub fn v5_config(
    id: &str,
    seed: &[u8],
    data_name: &str,
    with_model_artifact: bool,
) -> ConfigBundle {
    let strategy = Digest::sha256(b"v5 strategy");
    let portfolio = Digest::sha256(b"v5 portfolio");
    let execution = Digest::sha256(b"v5 execution");
    let mut references = vec![
        pack_reference(
            ReferenceKind::StrategyPack,
            PackKind::Strategy,
            b"v5 strategy",
        ),
        pack_reference(
            ReferenceKind::PortfolioPolicy,
            PackKind::Portfolio,
            b"v5 portfolio",
        ),
        pack_reference(
            ReferenceKind::ExecutionModel,
            PackKind::Execution,
            b"v5 execution",
        ),
    ];
    let mut run = serde_json::json!({
        "schema": "quantrule.run/v5",
        "model_id": "model:price-core@2026-12-12",
        "data": data_name,
        "model": "model.json",
        "strategy_pack": {"id": strategy.to_string(), "hash": strategy.to_string()},
        "portfolio_policy": {"id": portfolio.to_string(), "hash": portfolio.to_string()},
        "execution_model": {"id": execution.to_string(), "hash": execution.to_string()},
        "account": {"initial_cash": 10000.0, "currency": "USD"},
        "output_root": "out"
    });
    if with_model_artifact {
        let model = Digest::sha256(b"v5 model");
        run["model_artifact"] =
            serde_json::json!({"id": model.to_string(), "hash": model.to_string()});
        references.push(RunArtifactReference {
            kind: ReferenceKind::ModelArtifact,
            id: model.clone(),
            hash: model,
            pack: None,
        });
    }
    ConfigBundle {
        config_id: id.to_owned(),
        references,
        files: BTreeMap::from([
            ("run.json".to_owned(), run.to_string()),
            ("model.json".to_owned(), "{}".to_owned()),
            (
                data_name.to_owned(),
                r#"{"from":"2018-01-01","to":"2020-12-31"}"#.to_owned(),
            ),
        ]),
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(seed)),
    }
}

pub fn harness() -> Harness {
    let data = Arc::new(MemoryDataClient::default());
    let data_version = Digest::sha256(b"research dataset");
    let config_hash = Digest::sha256(b"coupled config");
    for owner in ["default", "alpha"] {
        let owner = profile(owner);
        data.add_dataset(&owner, dataset(&data_version));
        data.add_config(&owner, config("cfg_full", b"coupled config", true));
        data.add_config(&owner, config("cfg_model_only", b"model only", false));
    }
    let improvements = Arc::new(MemoryImprovementStore::default());
    let governance = Arc::new(MemoryGovernanceStore::default());
    let annotations = Arc::new(MemoryAnnotations::default());
    let runs = Arc::new(MemoryRuns::default());
    let objects = MemoryObjects::default();
    let queue = MemoryQueue::default();
    let image_digest = Digest::sha256(b"no-image-digest");
    let config = Config {
        image_digest: Some(image_digest.clone()),
        ..Config::default()
    };
    let state = Arc::new(EvidenceState::with_services(
        &config,
        HealthRegistry::new(),
        EvidenceServices {
            improvements: Some(improvements.clone()),
            governance: Some(governance.clone()),
            annotations: Some(annotations.clone() as Arc<dyn AnnotationStore>),
            runs: Some(runs.clone()),
            outbox: Some(runs.clone()),
            releases: Some(runs.clone()),
            objects: Some(Arc::new(objects.clone())),
            queue: Some(Arc::new(queue.clone())),
            data: Some(data.clone()),
            ..EvidenceServices::default()
        },
    ));
    Harness {
        state,
        improvements,
        governance,
        runs,
        objects,
        queue,
        data,
        data_version,
        config_hash,
        image_digest,
    }
}

pub fn create_body(tier: ImprovementTier, partition: ImprovementPartition) -> serde_json::Value {
    let criteria = match tier {
        ImprovementTier::Model => serde_json::Value::Null,
        _ => serde_json::json!("criteria_1"),
    };
    serde_json::json!({
        "tier": tier.as_str(),
        "hypothesis": "the pre-registered research hypothesis holds",
        "partition": partition.as_str(),
        "data_version": Digest::sha256(b"research dataset").to_string(),
        "config_id": "cfg_full",
        "criteria_id": criteria,
        "green_criteria": {"return_target": 0.1},
        "baseline": null,
        "code_commit": "c236539f",
        "seed": 0,
        "analytics": true
    })
}

pub async fn send(
    state: Arc<EvidenceState>,
    owner: &str,
    method: Method,
    path: &str,
    body: Option<serde_json::Value>,
) -> axum::response::Response {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header(PROFILE_HEADER, owner);
    let body = match body {
        Some(value) => {
            request = request.header("content-type", "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    router(state)
        .oneshot(request.body(body).expect("request"))
        .await
        .expect("response")
}

pub async fn create(
    harness: &Harness,
    owner: &str,
    tier: ImprovementTier,
    partition: ImprovementPartition,
) -> ImprovementRunDetail {
    let response = send(
        harness.state.clone(),
        owner,
        Method::POST,
        "/research/runs",
        Some(create_body(tier, partition)),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    serde_json::from_slice(&body_bytes(response).await).expect("detail")
}

pub async fn show(harness: &Harness, owner: &str, id: &str) -> ImprovementRunDetail {
    let response = send(
        harness.state.clone(),
        owner,
        Method::GET,
        &format!("/research/runs/{id}"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_slice(&body_bytes(response).await).expect("detail")
}

fn new_run(harness: &Harness, seed: &[u8]) -> NewRun {
    let data_version = harness.data_version.clone();
    let config_hash = harness.config_hash.clone();
    let image_digest = harness.image_digest.clone();
    let run_id = derive(
        &data_version,
        &config_hash,
        "model:price-core@2026-12-12",
        &image_digest,
    );
    let _ = seed;
    NewRun {
        run_id,
        lineage: Vec::new(),
        config_id: "cfg_full".to_owned(),
        data_version,
        config_hash,
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest,
        model_artifact_id: None,
        owner: "default".to_owned(),
        submitted_at: "2026-11-17T00:00:00Z".to_owned(),
    }
}

pub async fn artifact(harness: &Harness, name: &str, value: serde_json::Value) -> ArtifactRef {
    let bytes = serde_json::to_vec(&value).expect("json");
    let sha256 = Digest::sha256(&bytes);
    harness
        .objects
        .put(&RunManifest::blob_key(&sha256), bytes.clone())
        .await
        .expect("object");
    ArtifactRef {
        name: name.to_owned(),
        bytes: bytes.len() as u64,
        sha256,
    }
}

pub async fn succeed_run(
    harness: &Harness,
    artifacts: Vec<ArtifactRef>,
    digest: Digest,
) -> quantrule_api::RunId {
    succeed_run_with_model(harness, artifacts, digest, "model:price-core@2026-12-12").await
}

pub async fn succeed_run_with_model(
    harness: &Harness,
    artifacts: Vec<ArtifactRef>,
    digest: Digest,
    model_version: &str,
) -> quantrule_api::RunId {
    let owner = profile("default");
    let data_version = harness.data_version.clone();
    let config_hash = harness.config_hash.clone();
    let image_digest = harness.image_digest.clone();
    let run_id = derive(&data_version, &config_hash, model_version, &image_digest);
    let run = NewRun {
        run_id,
        lineage: Vec::new(),
        config_id: "cfg_full".to_owned(),
        data_version,
        config_hash,
        model_version: model_version.to_owned(),
        image_digest,
        model_artifact_id: None,
        owner: "default".to_owned(),
        submitted_at: "2026-11-17T00:00:00Z".to_owned(),
    };
    let outcome = harness.runs.submit(owner, run).await.expect("submit");
    let run_id = outcome.record().run_id.clone();
    let term = claim_term(harness, &run_id.to_string()).await;
    let leader_term = finalizer_term(harness).await;
    harness
        .runs
        .complete(
            run_id.to_string(),
            term,
            leader_term,
            digest,
            artifacts,
            Vec::new(),
        )
        .await
        .expect("complete");
    run_id
}

async fn finalizer_term(harness: &Harness) -> u64 {
    let lease = harness.runs.leader_lease();
    if let Some(status) = lease.current().await.expect("leader status")
        && status.live
    {
        return status.term;
    }
    lease
        .acquire("research-leader".to_owned())
        .await
        .expect("leader lease")
        .expect("this process is the leader")
}

async fn claim_term(harness: &Harness, run_id: &str) -> u64 {
    let outcome = harness
        .runs
        .claim(run_id.to_owned(), "research-worker".to_owned(), None)
        .await
        .expect("claim");
    match outcome {
        quantrule_evidence_service::runs::ClaimOutcome::Claimed(record)
        | quantrule_evidence_service::runs::ClaimOutcome::Running(record)
        | quantrule_evidence_service::runs::ClaimOutcome::Terminal(record)
        | quantrule_evidence_service::runs::ClaimOutcome::Exhausted(record) => record.lease_term,
        quantrule_evidence_service::runs::ClaimOutcome::Missing => {
            panic!("the run is missing")
        }
    }
}

pub async fn succeed_seeded(
    harness: &Harness,
    seed: &[u8],
    artifacts: Vec<ArtifactRef>,
    digest: Digest,
) -> quantrule_api::RunId {
    let owner = profile("default");
    let data_version = Digest::sha256(seed);
    let config_hash = Digest::sha256(seed);
    let run_id = derive(
        &data_version,
        &config_hash,
        "model:price-core@2026-12-12",
        &harness.image_digest,
    );
    let run = NewRun {
        run_id,
        lineage: Vec::new(),
        config_id: "cfg_full".to_owned(),
        data_version,
        config_hash,
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: harness.image_digest.clone(),
        model_artifact_id: None,
        owner: "default".to_owned(),
        submitted_at: "2026-11-17T00:00:00Z".to_owned(),
    };
    let outcome = harness
        .runs
        .submit(owner.clone(), run)
        .await
        .expect("submit");
    let run_id = outcome.record().run_id.clone();
    let term = claim_term(harness, &run_id.to_string()).await;
    let leader_term = finalizer_term(harness).await;
    harness
        .runs
        .complete(
            run_id.to_string(),
            term,
            leader_term,
            digest,
            artifacts,
            Vec::new(),
        )
        .await
        .expect("complete");
    run_id
}

pub async fn fail_run(harness: &Harness) -> quantrule_api::RunId {
    let owner = profile("default");
    let run = new_run(harness, b"run");
    let outcome = harness
        .runs
        .submit(owner.clone(), run)
        .await
        .expect("submit");
    let run_id = outcome.record().run_id.clone();
    let term = claim_term(harness, &run_id.to_string()).await;
    harness
        .runs
        .fail(
            run_id.to_string(),
            term,
            "the run failed".to_owned(),
            Vec::new(),
        )
        .await
        .expect("fail");
    run_id
}

pub async fn link(
    harness: &Harness,
    id: &str,
    run_id: quantrule_api::RunId,
) -> ImprovementRunDetail {
    harness
        .improvements
        .link_run(
            profile("default"),
            id.to_owned(),
            run_id,
            "2026-11-17T00:05:00Z".to_owned(),
        )
        .await
        .expect("link")
}

pub async fn link_digest(harness: &Harness, id: &str, digest: Digest) {
    harness
        .improvements
        .link_digest(profile("default"), id.to_owned(), digest)
        .await
        .expect("digest");
}

pub async fn error_code(response: axum::response::Response) -> String {
    let value: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("error json");
    value["error"]["code"]
        .as_str()
        .unwrap_or("missing")
        .to_owned()
}
