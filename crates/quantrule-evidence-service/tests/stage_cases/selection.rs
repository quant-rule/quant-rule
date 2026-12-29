//! Multi-model strategy stage selection cases.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::http::StatusCode;
use quantrule_api::{
    BaselineRecord, Digest, ErrorCode, ErrorEnvelope, ImprovementTier, ProfileId, StageInput,
    StageProvenance, StageRunDetail, StageSubmitResponse,
};
use quantrule_evidence_service::research::ImprovementStore;
use quantrule_evidence_service::router;
use quantrule_service_api::ConfigBundle;
use tower::ServiceExt;

use crate::common::body_bytes;
use crate::stage_support::{Harness, completed_stage_with, digest, harness, json, submit};

fn add_config(
    harness: &Harness,
    config_id: &str,
    hash_seed: &[u8],
    files: BTreeMap<String, String>,
) {
    let profile = quantrule_api::ProfileId::parse("default").expect("profile");
    harness.data.add_config(
        &profile,
        ConfigBundle {
            config_id: config_id.to_owned(),
            references: Vec::new(),
            files,
            valid: true,
            message: None,
            config_hash: Some(digest(hash_seed)),
        },
    );
}

fn model_config(model_id: &str) -> BTreeMap<String, String> {
    BTreeMap::from([(
        "run.json".to_owned(),
        serde_json::json!({"model_id": model_id}).to_string(),
    )])
}

fn v12_strategy_config(models: &[&str], baselines: &[(&str, &str)]) -> BTreeMap<String, String> {
    let strategy = serde_json::json!({
        "schema": "quantrule.strategy/v12",
        "id": "strategy:multi-test@2026-12-17",
        "models": models,
        "model_baselines": baselines.iter().copied().collect::<BTreeMap<_, _>>(),
        "engine": "event_composite",
        "execution_timeframe": "1h",
        "context_timeframes": [],
        "entry": [],
        "exit": [],
        "risk": {"stop_atr_multiple": 2.0, "reward_to_risk": 1.5}
    });
    BTreeMap::from([
        (
            "run.json".to_owned(),
            serde_json::json!({"model_id": "model:trend@2026-12-17", "strategy": "strategy.json"})
                .to_string(),
        ),
        ("strategy.json".to_owned(), strategy.to_string()),
    ])
}

async fn error_envelope(response: axum::response::Response) -> ErrorEnvelope {
    serde_json::from_slice(&body_bytes(response).await).expect("error envelope")
}

async fn seed_baselines(harness: &Harness, baselines: &[&str]) {
    let profile = ProfileId::parse("default").expect("profile");
    for baseline in baselines {
        harness
            .improvements
            .add_baseline(
                profile.clone(),
                BaselineRecord {
                    model_version: Some(if baseline.starts_with("MODEL-TREND") {
                        "model:trend@2026-12-17".to_owned()
                    } else {
                        "model:volatility@2026-12-17".to_owned()
                    }),
                    baseline_id: (*baseline).to_owned(),
                    tier: ImprovementTier::Model,
                    run_id: None,
                    improvement_id: Some("MODEL-2026-12-17-01".to_owned()),
                    accepted_by: "Human".to_owned(),
                    accepted_on: "2026-12-17".to_owned(),
                    scope: "stage selection test baseline".to_owned(),
                    supersedes: None,
                    created_at: "2026-12-17T00:00:00Z".to_owned(),
                },
            )
            .await
            .expect("baseline");
    }
}

#[tokio::test]
async fn a_strategy_stage_accepts_two_succeeded_model_artifacts() {
    let harness = harness();
    seed_baselines(&harness, &["MODEL-TREND-TEST-01", "MODEL-VOL-TEST-01"]).await;
    add_config(
        &harness,
        "cfg_trend",
        b"trend",
        model_config("model:trend@2026-12-17"),
    );
    add_config(
        &harness,
        "cfg_vol",
        b"vol",
        model_config("model:volatility@2026-12-17"),
    );
    add_config(
        &harness,
        "cfg_strategy",
        b"strategy",
        v12_strategy_config(
            &["model:trend@2026-12-17", "model:volatility@2026-12-17"],
            &[
                ("model:trend@2026-12-17", "MODEL-TREND-TEST-01"),
                ("model:volatility@2026-12-17", "MODEL-VOL-TEST-01"),
            ],
        ),
    );
    let (_, trend) =
        completed_stage_with(&harness, "cfg_trend", &[("readings.csv", b"trend\n")]).await;
    let (_, volatility) =
        completed_stage_with(&harness, "cfg_vol", &[("readings.csv", b"vol\n")]).await;
    let input = StageInput::model_artifacts(vec![
        trend.artifact_id.clone(),
        volatility.artifact_id.clone(),
    ])
    .expect("canonical multi-model input");
    let selection = serde_json::to_value(&input).expect("selection json");
    let body = serde_json::json!({
        "kind": "strategy",
        "config_id": "cfg_strategy",
        "input": selection,
    });
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: StageSubmitResponse = json(response).await;
    assert!(created.created);
    assert_eq!(created.state, quantrule_api::StageState::Queued);

    let response = router(Arc::clone(&harness.state))
        .oneshot(
            axum::http::Request::get(format!("/stages/runs/{}", created.stage_run_id))
                .header(quantrule_api::PROFILE_HEADER, "default")
                .body(axum::body::Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let detail: StageRunDetail = json(response).await;
    assert_eq!(
        detail.provenance.model_version,
        "model:trend@2026-12-17,model:volatility@2026-12-17"
    );
    assert_eq!(
        detail.input.model_artifact_ids(),
        Some(input.model_artifact_ids().expect("model ids"))
    );
    assert!(detail.input.is_consistent());
    let provenance = StageProvenance {
        data_version: detail.provenance.data_version.clone(),
        config_hash: detail.provenance.config_hash.clone(),
        model_version: detail.provenance.model_version.clone(),
        image_digest: detail.provenance.image_digest.clone(),
    };
    assert_eq!(detail.provenance, provenance);
}

#[tokio::test]
async fn one_missing_required_model_artifact_blocks_the_strategy_stage() {
    let harness = harness();
    seed_baselines(&harness, &["MODEL-TREND-TEST-01", "MODEL-VOL-TEST-01"]).await;
    add_config(
        &harness,
        "cfg_trend",
        b"trend",
        model_config("model:trend@2026-12-17"),
    );
    add_config(
        &harness,
        "cfg_strategy",
        b"strategy",
        v12_strategy_config(
            &["model:trend@2026-12-17", "model:volatility@2026-12-17"],
            &[
                ("model:trend@2026-12-17", "MODEL-TREND-TEST-01"),
                ("model:volatility@2026-12-17", "MODEL-VOL-TEST-01"),
            ],
        ),
    );
    let (_, trend) =
        completed_stage_with(&harness, "cfg_trend", &[("readings.csv", b"trend\n")]).await;
    let missing = Digest::sha256(b"failed-volatility-artifact");
    let input = StageInput::model_artifacts(vec![trend.artifact_id.clone(), missing])
        .expect("canonical multi-model input");
    let before = harness.queue.messages().len();
    let body = serde_json::json!({
        "kind": "strategy",
        "config_id": "cfg_strategy",
        "input": serde_json::to_value(&input).expect("selection json"),
    });
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let envelope = error_envelope(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageNotFound);
    assert_eq!(harness.queue.messages().len(), before);
}

#[tokio::test]
async fn a_single_model_strategy_stage_requires_an_accepted_baseline() {
    let harness = harness();
    add_config(
        &harness,
        "cfg_trend",
        b"trend",
        model_config("model:trend@2026-12-17"),
    );
    add_config(
        &harness,
        "cfg_strategy_single_unknown",
        b"strategy-single-unknown",
        v12_strategy_config(
            &["model:trend@2026-12-17"],
            &[("model:trend@2026-12-17", "MODEL-TREND-UNKNOWN-99")],
        ),
    );
    let (_, trend) =
        completed_stage_with(&harness, "cfg_trend", &[("readings.csv", b"trend\n")]).await;
    let before = harness.queue.messages().len();
    let body = serde_json::json!({
        "kind": "strategy",
        "config_id": "cfg_strategy_single_unknown",
        "input": {
            "kind": "model_artifact",
            "model_artifact_id": trend.artifact_id,
        },
    });
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope = error_envelope(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageInvalid);
    assert!(
        envelope.error.message.contains("model-baseline-unknown"),
        "{}",
        envelope.error.message
    );
    assert_eq!(harness.queue.messages().len(), before);
}

#[tokio::test]
async fn a_single_model_strategy_stage_accepts_an_accepted_baseline() {
    let harness = harness();
    seed_baselines(&harness, &["MODEL-TREND-TEST-01"]).await;
    add_config(
        &harness,
        "cfg_trend",
        b"trend",
        model_config("model:trend@2026-12-17"),
    );
    add_config(
        &harness,
        "cfg_strategy_single",
        b"strategy-single",
        v12_strategy_config(
            &["model:trend@2026-12-17"],
            &[("model:trend@2026-12-17", "MODEL-TREND-TEST-01")],
        ),
    );
    let (_, trend) =
        completed_stage_with(&harness, "cfg_trend", &[("readings.csv", b"trend\n")]).await;
    let body = serde_json::json!({
        "kind": "strategy",
        "config_id": "cfg_strategy_single",
        "input": {
            "kind": "model_artifact",
            "model_artifact_id": trend.artifact_id,
        },
    });
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let created: StageSubmitResponse = json(response).await;
    assert!(created.created);
    assert_eq!(created.state, quantrule_api::StageState::Queued);
}

#[tokio::test]
async fn a_superseded_or_pre_reset_baseline_is_refused_for_a_strategy_stage() {
    for (case, accepted_on, superseded) in [
        ("pre-reset", "2026-12-11", false),
        ("superseded", "2026-12-17", true),
    ] {
        let harness = harness();
        let profile = ProfileId::parse("default").expect("profile");
        harness
            .improvements
            .add_baseline(
                profile.clone(),
                BaselineRecord {
                    model_version: Some("model:trend@2026-12-17".to_owned()),
                    baseline_id: "MODEL-TREND-OLD-01".to_owned(),
                    tier: ImprovementTier::Model,
                    run_id: None,
                    improvement_id: Some("MODEL-2026-12-17-01".to_owned()),
                    accepted_by: "Human".to_owned(),
                    accepted_on: accepted_on.to_owned(),
                    scope: format!("{case} stage selection baseline"),
                    supersedes: None,
                    created_at: format!("{accepted_on}T00:00:00Z"),
                },
            )
            .await
            .expect("old baseline");
        if superseded {
            harness
                .improvements
                .add_baseline(
                    profile,
                    BaselineRecord {
                        model_version: Some("model:trend@2026-12-17".to_owned()),
                        baseline_id: "MODEL-TREND-NEW-01".to_owned(),
                        tier: ImprovementTier::Model,
                        run_id: None,
                        improvement_id: Some("MODEL-2026-12-17-01".to_owned()),
                        accepted_by: "Human".to_owned(),
                        accepted_on: "2026-12-18".to_owned(),
                        scope: "the newer current baseline".to_owned(),
                        supersedes: Some("MODEL-TREND-OLD-01".to_owned()),
                        created_at: "2026-12-18T00:00:00Z".to_owned(),
                    },
                )
                .await
                .expect("new baseline");
        }
        add_config(
            &harness,
            "cfg_trend",
            b"trend",
            model_config("model:trend@2026-12-17"),
        );
        add_config(
            &harness,
            "cfg_strategy_old",
            case.as_bytes(),
            v12_strategy_config(
                &["model:trend@2026-12-17"],
                &[("model:trend@2026-12-17", "MODEL-TREND-OLD-01")],
            ),
        );
        let (_, trend) =
            completed_stage_with(&harness, "cfg_trend", &[("readings.csv", b"trend\n")]).await;
        let body = serde_json::json!({
            "kind": "strategy",
            "config_id": "cfg_strategy_old",
            "input": {
                "kind": "model_artifact",
                "model_artifact_id": trend.artifact_id,
            },
        });
        let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{case}");
        let envelope = error_envelope(response).await;
        assert_eq!(envelope.error.code, ErrorCode::StageInvalid, "{case}");
        assert!(
            envelope.error.message.contains("model-baseline-unknown"),
            "{case}: {}",
            envelope.error.message
        );
    }
}

#[tokio::test]
async fn selected_artifacts_must_match_the_strategy_models_list() {
    let harness = harness();
    seed_baselines(&harness, &["MODEL-TREND-TEST-01"]).await;
    add_config(
        &harness,
        "cfg_trend",
        b"trend",
        model_config("model:trend@2026-12-17"),
    );
    add_config(
        &harness,
        "cfg_vol",
        b"vol",
        model_config("model:volatility@2026-12-17"),
    );
    add_config(
        &harness,
        "cfg_strategy",
        b"strategy",
        v12_strategy_config(
            &["model:trend@2026-12-17"],
            &[("model:trend@2026-12-17", "MODEL-TREND-TEST-01")],
        ),
    );
    let (_, trend) =
        completed_stage_with(&harness, "cfg_trend", &[("readings.csv", b"trend\n")]).await;
    let (_, volatility) =
        completed_stage_with(&harness, "cfg_vol", &[("readings.csv", b"vol\n")]).await;
    let input = StageInput::model_artifacts(vec![trend.artifact_id, volatility.artifact_id])
        .expect("canonical multi-model input");
    let before = harness.queue.messages().len();
    let body = serde_json::json!({
        "kind": "strategy",
        "config_id": "cfg_strategy",
        "input": serde_json::to_value(&input).expect("selection json"),
    });
    let response = submit(Arc::clone(&harness.state), "default", "strategy", &body).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope = error_envelope(response).await;
    assert_eq!(envelope.error.code, ErrorCode::StageInvalid);
    assert_eq!(harness.queue.messages().len(), before);
}
