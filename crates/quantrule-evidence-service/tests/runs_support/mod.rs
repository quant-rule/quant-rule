//! Shared run route test helpers.
//!
//! The module is compiled into more than one test binary; each binary uses a
//! subset, so the unused-helper warning is not a defect here.
#![allow(dead_code)]

use crate::common::body_bytes;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use quantrule_api::{BaselineRecord, Digest, ImprovementTier, PROFILE_HEADER, RunSummary};
use quantrule_evidence_service::research::{ImprovementStore, MemoryImprovementStore};
use quantrule_evidence_service::runs::MemoryRuns;
use quantrule_evidence_service::{EvidenceServices, EvidenceState, router};
use quantrule_runtime::adapters::{Backend, BoxFuture, Queue, QueueError};
use quantrule_runtime::client::MemoryDataClient;
use quantrule_runtime::{Config, HealthRegistry};
use quantrule_service_api::{ConfigBundle, DatasetObject};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

pub type Messages = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

#[derive(Clone, Default)]
pub struct MemoryQueue {
    inner: Messages,
    failing: Arc<AtomicBool>,
}

impl Queue for MemoryQueue {
    fn backend(&self) -> Backend {
        Backend::InProcess
    }

    fn publish(&self, key: &str, payload: Vec<u8>) -> BoxFuture<Result<(), QueueError>> {
        if self.failing.load(Ordering::SeqCst) {
            return Box::pin(async { Err(QueueError("the broker is closed".to_owned())) });
        }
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

    pub fn set_failing(&self, failing: bool) {
        self.failing.store(failing, Ordering::SeqCst);
    }
}

pub fn digest(seed: &[u8]) -> Digest {
    Digest::sha256(seed)
}

pub fn dataset(version: &Digest) -> DatasetObject {
    DatasetObject {
        data_version: version.clone(),
        object_key: format!("datasets/{}", version.as_hex()),
        sha256: version.clone(),
        candles: 2,
        first_bar: 1_704_067_200,
        last_bar: 1_704_067_260,
        bytes: 100,
    }
}

pub fn bundle(config_id: &str, hash_seed: &[u8], model: &str) -> ConfigBundle {
    ConfigBundle {
        config_id: config_id.to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([(
            "run.json".to_owned(),
            format!(r#"{{"model_id":"{model}"}}"#),
        )]),
        valid: true,
        message: None,
        config_hash: Some(digest(hash_seed)),
    }
}

pub fn v3_bundle() -> ConfigBundle {
    ConfigBundle {
        config_id: "cfg_v3".to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([(
            "run.json".to_owned(),
            r#"{"schema":"quantrule.run/v3","model_id":"model:price-core@2026-12-12"}"#.to_owned(),
        )]),
        valid: true,
        message: None,
        config_hash: Some(digest(b"v3")),
    }
}

pub async fn harness() -> (Arc<EvidenceState>, MemoryQueue) {
    harness_with_image(Some(Digest::sha256(b"image"))).await
}

/// Build the same state without a queue, leaving the outbox populated.
pub async fn harness_without_queue() -> Arc<EvidenceState> {
    let (state, _queue) = harness().await;
    let config = Config {
        image_digest: Some(Digest::sha256(b"image")),
        ..Config::default()
    };
    let runs = state.runs.clone().expect("runs");
    let outbox = state.outbox.clone().expect("outbox");
    let releases = state.releases.clone().expect("releases");
    let data = state.data.clone().expect("data");
    Arc::new(EvidenceState::with_services(
        &config,
        HealthRegistry::new(),
        EvidenceServices {
            data: Some(data),
            runs: Some(runs),
            outbox: Some(outbox),
            releases: Some(releases),
            queue: None,
            ..EvidenceServices::default()
        },
    ))
}

fn strategy_bundle(
    config_id: &str,
    hash_seed: &[u8],
    run: &serde_json::Value,
    strategy: String,
) -> ConfigBundle {
    ConfigBundle {
        config_id: config_id.to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([
            ("run.json".to_owned(), run.to_string()),
            ("strategy.json".to_owned(), strategy),
        ]),
        valid: true,
        message: None,
        config_hash: Some(digest(hash_seed)),
    }
}

pub async fn harness_with_image(image_digest: Option<Digest>) -> (Arc<EvidenceState>, MemoryQueue) {
    let queue = MemoryQueue::default();
    let data = MemoryDataClient::default();
    let improvements = Arc::new(MemoryImprovementStore::default());
    let default = quantrule_api::ProfileId::parse("default").expect("default");
    let alpha = quantrule_api::ProfileId::parse("alpha").expect("alpha");
    for profile in [&default, &alpha] {
        for version in [digest(b"candles-a"), digest(b"candles-b")] {
            data.add_dataset(profile, dataset(&version));
        }
        for (baseline_id, model_version) in [
            ("MODEL-TREND-TEST-01", "model:trend@2026-12-17"),
            ("MODEL-VOL-TEST-01", "model:volatility@2026-12-17"),
        ] {
            improvements
                .add_baseline(
                    profile.clone(),
                    BaselineRecord {
                        model_version: Some(model_version.to_owned()),
                        baseline_id: baseline_id.to_owned(),
                        tier: ImprovementTier::Model,
                        run_id: None,
                        improvement_id: Some("MODEL-2026-12-17-01".to_owned()),
                        accepted_by: "Human".to_owned(),
                        accepted_on: "2026-12-17".to_owned(),
                        scope: "run submission test baseline".to_owned(),
                        supersedes: None,
                        created_at: "2026-12-17T00:00:00Z".to_owned(),
                    },
                )
                .await
                .expect("baseline");
        }
        data.add_config(
            profile,
            bundle("cfg_valid", b"valid", "model:price-core@2026-12-12"),
        );
        data.add_config(
            profile,
            bundle("cfg_changed", b"changed", "model:price-core@2026-12-12"),
        );
        data.add_config(profile, v3_bundle());
        let multi_strategy = serde_json::json!({
            "schema": "quantrule.strategy/v12",
            "models": ["model:trend@2026-12-17", "model:volatility@2026-12-17"],
            "model_baselines": {
                "model:trend@2026-12-17": "MODEL-TREND-TEST-01",
                "model:volatility@2026-12-17": "MODEL-VOL-TEST-01"
            }
        });
        let multi_run = serde_json::json!({
            "schema": "quantrule.run/v4",
            "model_id": "model:trend@2026-12-17",
            "models": ["model:volatility@2026-12-17", "model:trend@2026-12-17"],
            "strategy": "strategy.json",
        });
        data.add_config(
            profile,
            strategy_bundle(
                "cfg_multi",
                b"multi",
                &multi_run,
                multi_strategy.to_string(),
            ),
        );
        let bad_multi = serde_json::json!({
            "schema": "quantrule.run/v4",
            "model_id": "model:risk@2026-12-17",
            "models": ["model:volatility@2026-12-17", "model:trend@2026-12-17"],
            "strategy": "strategy.json",
        });
        data.add_config(
            profile,
            strategy_bundle(
                "cfg_multi_bad",
                b"multi-bad",
                &bad_multi,
                multi_strategy.to_string(),
            ),
        );
        let legacy_multi = serde_json::json!({
            "schema": "quantrule.run/v4",
            "model_id": "model:trend@2026-12-17",
            "models": ["model:volatility@2026-12-17", "model:trend@2026-12-17"],
            "strategy": "strategy.json",
        });
        data.add_config(
            profile,
            strategy_bundle(
                "cfg_multi_legacy",
                b"multi-legacy",
                &legacy_multi,
                r#"{"schema":"quantrule.strategy/v1"}"#.to_owned(),
            ),
        );
        let missing_strategy = serde_json::json!({
            "schema": "quantrule.run/v4",
            "model_id": "model:trend@2026-12-17",
            "models": ["model:volatility@2026-12-17", "model:trend@2026-12-17"],
            "strategy": "missing.json",
        });
        data.add_config(
            profile,
            ConfigBundle {
                config_id: "cfg_multi_missing_strategy".to_owned(),
                references: Vec::new(),
                files: BTreeMap::from([("run.json".to_owned(), missing_strategy.to_string())]),
                valid: true,
                message: None,
                config_hash: Some(digest(b"multi-missing-strategy")),
            },
        );
        let single_run = serde_json::json!({
            "schema": "quantrule.run/v4",
            "model_id": "model:trend@2026-12-17",
            "strategy": "strategy.json",
        });
        data.add_config(
            profile,
            strategy_bundle(
                "cfg_v12_single_valid",
                b"v12-single-valid",
                &single_run,
                serde_json::json!({
                    "schema": "quantrule.strategy/v12",
                    "models": ["model:trend@2026-12-17"],
                    "model_baselines": {"model:trend@2026-12-17": "MODEL-TREND-TEST-01"}
                })
                .to_string(),
            ),
        );
        data.add_config(
            profile,
            strategy_bundle(
                "cfg_v12_single_unknown",
                b"v12-single-unknown",
                &single_run,
                serde_json::json!({
                    "schema": "quantrule.strategy/v12",
                    "models": ["model:trend@2026-12-17"],
                    "model_baselines": {"model:trend@2026-12-17": "MODEL-TREND-UNKNOWN-99"}
                })
                .to_string(),
            ),
        );
        data.add_config(
            profile,
            strategy_bundle(
                "cfg_multi_missing_baseline",
                b"multi-missing-baseline",
                &multi_run,
                serde_json::json!({
                    "schema": "quantrule.strategy/v12",
                    "models": ["model:trend@2026-12-17", "model:volatility@2026-12-17"],
                    "model_baselines": {"model:trend@2026-12-17": "MODEL-TREND-TEST-01"}
                })
                .to_string(),
            ),
        );
        data.add_config(
            profile,
            strategy_bundle(
                "cfg_multi_unknown_baseline",
                b"multi-unknown-baseline",
                &multi_run,
                serde_json::json!({
                    "schema": "quantrule.strategy/v12",
                    "models": ["model:trend@2026-12-17", "model:volatility@2026-12-17"],
                    "model_baselines": {
                        "model:trend@2026-12-17": "MODEL-TREND-TEST-01",
                        "model:volatility@2026-12-17": "MODEL-VOL-UNKNOWN-99"
                    }
                })
                .to_string(),
            ),
        );
        data.add_config(
            profile,
            strategy_bundle(
                "cfg_multi_mismatched_baseline",
                b"multi-mismatched-baseline",
                &multi_run,
                serde_json::json!({
                    "schema": "quantrule.strategy/v12",
                    "models": ["model:trend@2026-12-17", "model:volatility@2026-12-17"],
                    "model_baselines": {
                        "model:trend@2026-12-17": "MODEL-TREND-TEST-01",
                        "model:volatility@2026-12-17": "MODEL-TREND-TEST-01"
                    }
                })
                .to_string(),
            ),
        );
        data.add_config(
            profile,
            ConfigBundle {
                config_id: "cfg_invalid".to_owned(),
                references: Vec::new(),
                files: BTreeMap::from([("run.json".to_owned(), "{}".to_owned())]),
                valid: false,
                message: Some("the bundle is invalid".to_owned()),
                config_hash: None,
            },
        );
    }
    let config = Config {
        image_digest,
        ..Config::default()
    };
    let runs = Arc::new(MemoryRuns::default());
    let state = Arc::new(EvidenceState::with_services(
        &config,
        HealthRegistry::new(),
        EvidenceServices {
            data: Some(Arc::new(data)),
            improvements: Some(improvements.clone() as Arc<dyn ImprovementStore>),
            runs: Some(runs.clone()),
            outbox: Some(runs.clone()),
            releases: Some(runs),
            queue: Some(Arc::new(queue.clone())),
            ..EvidenceServices::default()
        },
    ));
    (state, queue)
}

pub fn seed() -> (Digest, String, String) {
    (
        digest(b"candles-a"),
        "cfg_valid".to_owned(),
        "cfg_invalid".to_owned(),
    )
}

pub async fn submit(
    state: Arc<EvidenceState>,
    profile: &str,
    data_version: &Digest,
    config_id: &str,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::post("/runs")
                .header(PROFILE_HEADER, profile)
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "data_version": data_version,
                        "config_id": config_id,
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response")
}

pub async fn list(state: Arc<EvidenceState>, profile: &str) -> Vec<RunSummary> {
    let response = router(state)
        .oneshot(
            Request::get("/runs")
                .header(PROFILE_HEADER, profile)
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_slice(&body_bytes(response).await).expect("runs")
}

pub fn state_with(runs: MemoryRuns, objects: crate::common::MemoryObjects) -> Arc<EvidenceState> {
    state_with_objects(runs, Arc::new(objects))
}

pub fn state_with_objects(
    runs: MemoryRuns,
    objects: Arc<dyn quantrule_runtime::adapters::ObjectStore>,
) -> Arc<EvidenceState> {
    use quantrule_evidence_service::runs::RunStore;
    let config = Config {
        image_digest: Some(Digest::sha256(b"image")),
        ..Config::default()
    };
    Arc::new(EvidenceState::with_services(
        &config,
        HealthRegistry::new(),
        EvidenceServices {
            runs: Some(Arc::new(runs) as Arc<dyn RunStore>),
            objects: Some(objects),
            ..EvidenceServices::default()
        },
    ))
}

pub fn new_run(seed: &[u8]) -> quantrule_evidence_service::runs::NewRun {
    use quantrule_evidence_service::runs::derive;
    let data_version = Digest::sha256(seed);
    let config_hash = Digest::sha256(b"config");
    let image = Digest::sha256(b"image");
    quantrule_evidence_service::runs::NewRun {
        run_id: derive(
            &data_version,
            &config_hash,
            "model:price-core@2026-12-12",
            &image,
        ),
        lineage: Vec::new(),
        config_id: "cfg_abc".to_owned(),
        data_version,
        config_hash,
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: image,
        model_artifact_id: None,
        owner: "default".to_owned(),
        submitted_at: "2026-11-14T00:00:00Z".to_owned(),
    }
}

pub fn computed_stages() -> serde_json::Value {
    use quantrule_api::{StageName, StageStatus};
    serde_json::json!([
        {"name": StageName::Data, "state": StageStatus::Done, "elapsed_ms": null},
        {"name": StageName::Model, "state": StageStatus::Done, "elapsed_ms": null},
        {"name": StageName::Backtest, "state": StageStatus::Done, "elapsed_ms": null},
        {"name": StageName::Evidence, "state": StageStatus::Pending, "elapsed_ms": null}
    ])
}

pub async fn finished_run(
    runs: &MemoryRuns,
    objects: &crate::common::MemoryObjects,
) -> (String, Digest, Vec<u8>) {
    finished_run_named(runs, objects, "results.json", b"{\"profit\":1}").await
}

pub async fn finished_run_named(
    runs: &MemoryRuns,
    objects: &crate::common::MemoryObjects,
    name: &str,
    body: &[u8],
) -> (String, Digest, Vec<u8>) {
    use quantrule_api::ArtifactRef;
    use quantrule_evidence_service::leader::LeaderLease;
    use quantrule_evidence_service::runs::RunStore;
    use quantrule_service_api::RunManifest;

    let submitted = runs
        .submit(
            crate::common::profile("default"),
            new_run(&[name.as_bytes(), body].concat()),
        )
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let claimed = runs
        .claim(id.clone(), "artifact-worker".to_owned(), None)
        .await
        .expect("claim");
    let quantrule_evidence_service::runs::ClaimOutcome::Claimed(record) = claimed else {
        panic!("the run was not claimable");
    };
    let term = record.lease_term;
    let bytes = body.to_vec();
    let artifact = ArtifactRef {
        name: name.to_owned(),
        bytes: bytes.len() as u64,
        sha256: Digest::sha256(&bytes),
    };
    objects
        .store(&RunManifest::blob_key(&artifact.sha256), bytes.clone())
        .await
        .expect("store the artifact");
    let digest = Digest::sha256(b"canonical");
    let leader_term = runs
        .leader_lease()
        .acquire("artifact-leader".to_owned())
        .await
        .expect("leader lease")
        .expect("this process is the leader");
    runs.computed(
        id.clone(),
        term,
        digest.clone(),
        vec![artifact.clone()],
        Vec::new(),
    )
    .await
    .expect("computed");
    runs.complete(
        id.clone(),
        term,
        leader_term,
        digest.clone(),
        vec![artifact],
        Vec::new(),
    )
    .await
    .expect("complete");
    runs.leader_lease()
        .release("artifact-leader".to_owned(), leader_term)
        .await
        .expect("release the leader lease");
    (id, digest, bytes)
}
