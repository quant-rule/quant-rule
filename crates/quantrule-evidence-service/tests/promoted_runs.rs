//! Promoted run submission and model-artifact validation.

mod common;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::body_bytes;
use quantrule_api::{
    ArtifactKind, ArtifactRef, Digest, ErrorCode, ErrorEnvelope, PROFILE_HEADER, PackKind,
    PackProvenance, PackState, ReferenceKind, RunArtifactReference, RunDetail, RunLineage,
    RunSummary, StageArtifact, StageKind, StageProvenance, StageState, SubmitRunResponse,
};
use quantrule_evidence_service::runs::MemoryRuns;
use quantrule_evidence_service::stage::{MemoryStages, NewStageRun, StageClaimOutcome, StageStore};
use quantrule_evidence_service::{EvidenceServices, EvidenceState, router};
use quantrule_runtime::adapters::{Backend, BoxFuture, Queue, QueueError};
use quantrule_runtime::client::MemoryDataClient;
use quantrule_runtime::{Config, HealthRegistry};
use quantrule_service_api::{ConfigBundle, DatasetObject};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

type Messages = Arc<Mutex<Vec<(String, Vec<u8>)>>>;

#[derive(Clone, Default)]
struct MemoryQueue {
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

fn digest(seed: &[u8]) -> Digest {
    Digest::sha256(seed)
}

fn dataset(version: &Digest) -> DatasetObject {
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

fn bundle(config_id: &str, hash_seed: &[u8], model: &str) -> ConfigBundle {
    ConfigBundle {
        config_id: config_id.to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([(
            "run.json".to_owned(),
            format!(r#"{{"schema":"quantrule.run/v4","model_id":"{model}"}}"#),
        )]),
        valid: true,
        message: None,
        config_hash: Some(digest(hash_seed)),
    }
}

fn v3_bundle() -> ConfigBundle {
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

fn pack_reference(kind: ReferenceKind, pack_kind: PackKind, seed: &[u8]) -> RunArtifactReference {
    let id = digest(seed);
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

fn v5_bundle_without_model() -> ConfigBundle {
    let mut bundle = v5_bundle(digest(b"unused-model"));
    bundle.config_id = "cfg_v5_no_model".to_owned();
    bundle
        .references
        .retain(|reference| reference.kind != ReferenceKind::ModelArtifact);
    bundle.config_hash = Some(digest(b"v5-no-model"));
    bundle
}

fn v5_bundle_in_state(state: PackState) -> ConfigBundle {
    let mut bundle = v5_bundle_without_model();
    bundle.config_id = format!("cfg_v5_{}", state.code());
    bundle.config_hash = Some(digest(format!("v5-{}", state.code()).as_bytes()));
    for reference in &mut bundle.references {
        if let Some(pack) = &mut reference.pack {
            pack.state = state;
        }
    }
    bundle
}

fn v5_bundle(model: Digest) -> ConfigBundle {
    ConfigBundle {
        config_id: "cfg_v5".to_owned(),
        references: vec![
            pack_reference(ReferenceKind::StrategyPack, PackKind::Strategy, b"strategy"),
            pack_reference(
                ReferenceKind::PortfolioPolicy,
                PackKind::Portfolio,
                b"portfolio",
            ),
            pack_reference(
                ReferenceKind::ExecutionModel,
                PackKind::Execution,
                b"execution",
            ),
            RunArtifactReference {
                kind: ReferenceKind::ModelArtifact,
                id: model.clone(),
                hash: model,
                pack: None,
            },
        ],
        files: BTreeMap::from([(
            "run.json".to_owned(),
            r#"{"schema":"quantrule.run/v5","model_id":"model:price-core@2026-12-12"}"#.to_owned(),
        )]),
        valid: true,
        message: None,
        config_hash: Some(digest(b"v5")),
    }
}

fn v5_signal_bundle(model: Digest) -> ConfigBundle {
    let mut bundle = v5_bundle(model);
    bundle.config_id = "cfg_v5_signal".to_owned();
    bundle.config_hash = Some(digest(b"v5-signal"));
    let signal = Digest::sha256(b"signal");
    bundle.references.push(RunArtifactReference {
        kind: ReferenceKind::SignalArtifact,
        id: signal.clone(),
        hash: signal,
        pack: None,
    });
    bundle
}

async fn harness() -> Arc<EvidenceState> {
    harness_with_data().await.0
}

async fn harness_with_data() -> (Arc<EvidenceState>, MemoryDataClient, MemoryStages) {
    let queue = MemoryQueue::default();
    let data = MemoryDataClient::default();
    let stages = MemoryStages::default();
    let default = quantrule_api::ProfileId::parse("default").expect("default");
    let alpha = quantrule_api::ProfileId::parse("alpha").expect("alpha");
    let v5_model = model_artifact(b"model").artifact_id;
    for profile in [&default, &alpha] {
        for version in [digest(b"candles-a"), digest(b"candles-b")] {
            data.add_dataset(profile, dataset(&version));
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
        data.add_config(profile, v5_bundle(v5_model.clone()));
        data.add_config(profile, v5_signal_bundle(v5_model.clone()));
        data.add_config(profile, v5_bundle_without_model());
        for state in [PackState::Draft, PackState::Validated, PackState::Retired] {
            data.add_config(profile, v5_bundle_in_state(state));
        }
    }
    seed_stages(&stages).await;
    let config = Config {
        image_digest: Some(Digest::sha256(b"image")),
        ..Config::default()
    };
    let runs = Arc::new(MemoryRuns::default());
    let lineage = runs.lineage();
    let state = Arc::new(EvidenceState::with_services(
        &config,
        HealthRegistry::new(),
        EvidenceServices {
            data: Some(Arc::new(data.clone())),
            runs: Some(runs.clone()),
            outbox: Some(runs.clone()),
            releases: Some(runs),
            lineage: Some(Arc::new(lineage)),
            stages: Some(Arc::new(stages.clone())),
            queue: Some(Arc::new(queue)),
            ..EvidenceServices::default()
        },
    ));
    (state, data, stages)
}

async fn seed_stages(stages: &MemoryStages) {
    for (seed, data, config, model) in [
        (
            b"model".as_slice(),
            b"candles-a".as_slice(),
            b"valid".as_slice(),
            "model:price-core@2026-12-12",
        ),
        (
            b"model-data-b".as_slice(),
            b"candles-b".as_slice(),
            b"valid".as_slice(),
            "model:price-core@2026-12-12",
        ),
        (
            b"model-changed".as_slice(),
            b"candles-a".as_slice(),
            b"changed".as_slice(),
            "model:price-core@2026-12-12",
        ),
        (
            b"model-m99".as_slice(),
            b"candles-a".as_slice(),
            b"valid".as_slice(),
            "M9.9",
        ),
    ] {
        seed_model_stage(stages, seed, &digest(data), &digest(config), model).await;
    }
    seed_strategy_stage(stages).await;
}

fn model_artifact(seed: &[u8]) -> StageArtifact {
    StageArtifact::from_files(vec![ArtifactRef {
        name: "readings.csv".to_owned(),
        bytes: seed.len() as u64,
        sha256: digest(seed),
    }])
    .expect("the model artifact")
}

async fn seed_model_stage(
    stages: &MemoryStages,
    artifact_seed: &[u8],
    data_version: &Digest,
    config_hash: &Digest,
    model_version: &str,
) {
    let provenance = StageProvenance {
        data_version: data_version.clone(),
        config_hash: config_hash.clone(),
        model_version: model_version.to_owned(),
        image_digest: digest(b"image"),
    };
    let run = NewStageRun::new(
        StageKind::Model,
        "cfg_valid".to_owned(),
        quantrule_api::StageInput::DataVersion {
            data_version: data_version.clone(),
        },
        provenance,
        "default".to_owned(),
        "2026-11-17T00:00:00Z".to_owned(),
    );
    let run_id = run.stage_run_id.clone();
    stages
        .create(
            quantrule_api::ProfileId::parse("default").expect("default"),
            run,
        )
        .await
        .expect("the model stage");
    let StageClaimOutcome::Claimed(record) = stages
        .claim(run_id.to_string(), "promoted-test".to_owned(), None)
        .await
        .expect("the model claim")
    else {
        panic!("the model stage was not claimed");
    };
    assert_eq!(record.state, StageState::Running);
    stages
        .complete(
            run_id.to_string(),
            record.lease_term,
            model_artifact(artifact_seed),
        )
        .await
        .expect("the model stage completion");
}

async fn seed_strategy_stage(stages: &MemoryStages) {
    let provenance = StageProvenance {
        data_version: digest(b"candles-a"),
        config_hash: digest(b"valid"),
        model_version: "model:price-core@2026-12-12".to_owned(),
        image_digest: digest(b"image"),
    };
    let run = NewStageRun::new(
        StageKind::Strategy,
        "cfg_valid".to_owned(),
        quantrule_api::StageInput::ModelArtifact {
            model_artifact_id: digest(b"model"),
        },
        provenance,
        "default".to_owned(),
        "2026-11-17T00:00:01Z".to_owned(),
    );
    let run_id = run.stage_run_id.clone();
    stages
        .create(
            quantrule_api::ProfileId::parse("default").expect("default"),
            run,
        )
        .await
        .expect("the strategy stage");
    let StageClaimOutcome::Claimed(record) = stages
        .claim(run_id.to_string(), "promoted-test".to_owned(), None)
        .await
        .expect("the strategy claim")
    else {
        panic!("the strategy stage was not claimed");
    };
    stages
        .complete(
            run_id.to_string(),
            record.lease_term,
            model_artifact(b"strategy"),
        )
        .await
        .expect("the strategy stage completion");
}

async fn submit_promoted(
    state: Arc<EvidenceState>,
    profile: &str,
    data_version: &Digest,
    config_id: &str,
    model_artifact_id: &Digest,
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
                        "model_artifact_id": model_artifact_id,
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response")
}

async fn decode<T: serde::de::DeserializeOwned>(response: axum::response::Response) -> T {
    serde_json::from_slice(&body_bytes(response).await).expect("json")
}

#[tokio::test]
async fn a_promoted_run_reuses_a_succeeded_model_stage() {
    let state = harness().await;
    let artifact = model_artifact(b"model").artifact_id;
    let response = submit_promoted(
        Arc::clone(&state),
        "default",
        &digest(b"candles-a"),
        "cfg_valid",
        &artifact,
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: SubmitRunResponse = decode(response).await;
    let response = router(Arc::clone(&state))
        .oneshot(
            Request::get(format!("/runs/{}", created.run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let detail: RunDetail = decode(response).await;
    assert_eq!(detail.model_artifact_id, Some(artifact.clone()));

    let response = submit_promoted(
        Arc::clone(&state),
        "default",
        &digest(b"candles-a"),
        "cfg_valid",
        &artifact,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let again: SubmitRunResponse = decode(response).await;
    assert_eq!(again.run_id, created.run_id);
    assert!(!again.created);
}

#[tokio::test]
async fn a_v5_run_refuses_a_non_frozen_pack() {
    for (config_id, pack_state) in [
        ("cfg_v5_draft", PackState::Draft),
        ("cfg_v5_validated", PackState::Validated),
        ("cfg_v5_retired", PackState::Retired),
    ] {
        let state = harness().await;
        let response = router(Arc::clone(&state))
            .oneshot(
                Request::post("/runs")
                    .header(PROFILE_HEADER, "default")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "data_version": digest(b"candles-a"),
                            "config_id": config_id,
                        })
                        .to_string(),
                    ))
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{config_id}");
        let envelope: ErrorEnvelope = decode(response).await;
        assert_eq!(envelope.error.code, ErrorCode::PackInvalid, "{config_id}");
        assert!(
            envelope.error.message.contains(pack_state.code()),
            "{config_id}: {envelope:?}"
        );

        let response = router(state)
            .oneshot(
                Request::get("/runs")
                    .header(PROFILE_HEADER, "default")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::OK);
        let runs: Vec<RunSummary> =
            serde_json::from_slice(&body_bytes(response).await).expect("runs");
        assert!(
            runs.is_empty(),
            "{config_id}: a refused submission wrote a run row"
        );
    }
}

#[tokio::test]
async fn a_v5_bundle_accepts_the_matching_model_artifact() {
    let (state, _, stages) = harness_with_data().await;
    let artifact = model_artifact(b"model").artifact_id;
    let response = submit_promoted(
        Arc::clone(&state),
        "default",
        &digest(b"candles-a"),
        "cfg_v5",
        &artifact,
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: SubmitRunResponse = decode(response).await;
    assert!(created.created);
    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{}/lineage", created.run_id))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let lineage: RunLineage = decode(response).await;
    assert_eq!(lineage.references.len(), 4);
    let profile = quantrule_api::ProfileId::parse("default").expect("profile");
    let stage = stages
        .find_by_artifact(profile.clone(), StageKind::Model, artifact)
        .await
        .expect("the model stage")
        .expect("the published model stage");
    assert!(
        matches!(
            stages
                .delete(profile, stage.stage_run_id.to_string())
                .await
                .expect("the cited stage delete"),
            quantrule_evidence_service::stage::StageDeleteOutcome::Protected
        ),
        "the run did not protect its model stage"
    );
}

#[tokio::test]
async fn a_v5_run_registers_its_signal_consumer_reference() {
    let (state, data, _) = harness_with_data().await;
    let artifact = model_artifact(b"model").artifact_id;
    let response = submit_promoted(
        Arc::clone(&state),
        "default",
        &digest(b"candles-a"),
        "cfg_v5_signal",
        &artifact,
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: SubmitRunResponse = decode(response).await;
    let profile = quantrule_api::ProfileId::parse("default").expect("profile");
    assert_eq!(
        data.artifact_reference_ids(&profile, ArtifactKind::Signal, &Digest::sha256(b"signal")),
        vec![format!("run:{}", created.run_id)]
    );
}

#[tokio::test]
async fn a_v5_bundle_without_the_model_artifact_id_is_refused() {
    let state = harness().await;
    let response = router(state)
        .oneshot(
            Request::post("/runs")
                .header(PROFILE_HEADER, "default")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "data_version": digest(b"candles-a"),
                        "config_id": "cfg_v5",
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = decode(response).await;
    assert_eq!(envelope.error.code, ErrorCode::RunModelArtifactInvalid);
}

#[tokio::test]
async fn a_v5_bundle_without_a_model_reference_refuses_a_promoted_model() {
    let state = harness().await;
    let artifact = model_artifact(b"model").artifact_id;
    let response = submit_promoted(
        Arc::clone(&state),
        "default",
        &digest(b"candles-a"),
        "cfg_v5_no_model",
        &artifact,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = decode(response).await;
    assert_eq!(envelope.error.code, ErrorCode::RunModelArtifactInvalid);
}

#[tokio::test]

async fn a_v3_coupled_config_is_rejected_at_submission() {
    let state = harness().await;
    let response = router(state)
        .oneshot(
            Request::post("/runs")
                .header(PROFILE_HEADER, "default")
                .header("content-type", "application/json")
                .body(Body::from(
                    serde_json::json!({
                        "data_version": digest(b"candles-a"),
                        "config_id": "cfg_v3",
                    })
                    .to_string(),
                ))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = decode(response).await;
    assert_eq!(envelope.error.code, ErrorCode::ConfigInvalid);
}

#[tokio::test]
async fn a_strategy_cell_may_submit_a_model_stage_from_another_config_hash() {
    let state = harness().await;
    let response = submit_promoted(
        Arc::clone(&state),
        "default",
        &digest(b"candles-a"),
        "cfg_valid",
        &model_artifact(b"model-changed").artifact_id,
    )
    .await;
    // The worker verifies the frozen model-input identity before reuse; the
    // submission check deliberately does not reject a strategy-only config.
    assert_eq!(response.status(), StatusCode::ACCEPTED);
}

#[tokio::test]
async fn a_promoted_run_rejects_an_invalid_model_artifact() {
    let state = harness().await;
    for (artifact, message) in [
        (digest(b"missing"), "unknown"),
        (model_artifact(b"strategy").artifact_id, "another"),
        (model_artifact(b"model-data-b").artifact_id, "dataset"),
        (model_artifact(b"model-m99").artifact_id, "model"),
    ] {
        let response = submit_promoted(
            Arc::clone(&state),
            "default",
            &digest(b"candles-a"),
            "cfg_valid",
            &artifact,
        )
        .await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{message}");
        let envelope: ErrorEnvelope = decode(response).await;
        assert_eq!(envelope.error.code, ErrorCode::RunModelArtifactInvalid);
    }

    let response = submit_promoted(
        Arc::clone(&state),
        "alpha",
        &digest(b"candles-a"),
        "cfg_valid",
        &model_artifact(b"model").artifact_id,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: ErrorEnvelope = decode(response).await;
    assert_eq!(envelope.error.code, ErrorCode::RunModelArtifactInvalid);
}
