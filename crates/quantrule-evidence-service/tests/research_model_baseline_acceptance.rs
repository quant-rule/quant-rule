//! Model-tier research acceptance and the v12 baseline gate.

mod common;
mod research_routes_support;

use std::collections::BTreeMap;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{
    BaselineRecord, Digest, ImprovementPartition, ImprovementTier, SubmitRunResponse,
};
use quantrule_evidence_service::research::{ImprovementStore, seeded_baselines};
use quantrule_service_api::ConfigBundle;
use research_routes_support::{
    create, error_code, harness, link, link_digest, profile, send, succeed_run,
    succeed_run_with_model,
};

#[tokio::test]
async fn accepted_model_decision_refuses_a_run_without_one_model_identity() {
    let harness = harness();
    for (index, model_version) in [
        "unknown",
        "model:price-core@2026-12-12,model:trend@2026-12-17",
        "strategy:event@2026-12-12",
    ]
    .into_iter()
    .enumerate()
    {
        let detail = create(
            &harness,
            "default",
            ImprovementTier::Model,
            ImprovementPartition::ModelDev,
        )
        .await;
        let digest = Digest::sha256(format!("invalid model identity {index}").as_bytes());
        let run_id =
            succeed_run_with_model(&harness, Vec::new(), digest.clone(), model_version).await;
        link(&harness, &detail.improvement_id, run_id).await;
        link_digest(&harness, &detail.improvement_id, digest).await;
        let response = send(
            harness.state.clone(),
            "default",
            Method::POST,
            &format!("/research/runs/{}/decision", detail.improvement_id),
            Some(serde_json::json!({"decision": "accepted", "note": "the criteria passed"})),
        )
        .await;
        assert_eq!(response.status(), StatusCode::CONFLICT, "{model_version}");
        assert_eq!(error_code(response).await, "research.conflict");
    }
    assert!(
        harness
            .improvements
            .baselines(profile("default"))
            .await
            .expect("baselines")
            .is_empty()
    );
}

#[tokio::test]
async fn accepted_model_baseline_authorizes_a_v12_single_model_run() {
    let harness = harness();
    let detail = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;
    let digest = Digest::sha256(b"v12 baseline acceptance");
    let run_id = succeed_run(&harness, Vec::new(), digest.clone()).await;
    link(&harness, &detail.improvement_id, run_id).await;
    link_digest(&harness, &detail.improvement_id, digest).await;
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{}/decision", detail.improvement_id),
        Some(serde_json::json!({"decision": "accepted", "note": "the criteria passed"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);

    let strategy = serde_json::json!({
        "schema": "quantrule.strategy/v12",
        "models": ["model:price-core@2026-12-12"],
        "model_baselines": {
            "model:price-core@2026-12-12": detail.improvement_id
        }
    });
    let run = serde_json::json!({
        "schema": "quantrule.run/v4",
        "model_id": "model:price-core@2026-12-12",
        "strategy": "strategy.json"
    });
    harness.data.add_config(
        &profile("default"),
        ConfigBundle {
            config_id: "cfg_v12_accepted".to_owned(),
            references: Vec::new(),
            files: BTreeMap::from([
                ("run.json".to_owned(), run.to_string()),
                ("strategy.json".to_owned(), strategy.to_string()),
            ]),
            valid: true,
            message: None,
            config_hash: Some(Digest::sha256(b"v12 accepted baseline config")),
        },
    );
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/runs",
        Some(serde_json::json!({
            "data_version": harness.data_version,
            "config_id": "cfg_v12_accepted"
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::ACCEPTED);
    let _: SubmitRunResponse =
        serde_json::from_slice(&body_bytes(response).await).expect("submission");
}

#[tokio::test]
async fn only_the_current_post_reset_model_baseline_authorizes_a_v12_strategy() {
    let harness = harness();
    for baseline in seeded_baselines() {
        harness
            .improvements
            .add_baseline(profile("default"), baseline)
            .await
            .expect("seeded baseline");
    }
    harness
        .improvements
        .add_baseline(
            profile("default"),
            BaselineRecord {
                model_version: Some("model:price-core@2026-12-11".to_owned()),
                baseline_id: "MODEL-2026-12-11-01".to_owned(),
                tier: ImprovementTier::Model,
                run_id: Some("MODEL-2026-12-11-01".to_owned()),
                improvement_id: None,
                accepted_by: "Human".to_owned(),
                accepted_on: "2026-12-11".to_owned(),
                scope: "pre-reset historical baseline".to_owned(),
                supersedes: None,
                created_at: "2026-12-11T00:00:00Z".to_owned(),
            },
        )
        .await
        .expect("pre-reset baseline");

    for (baseline_id, model_version, expected) in [
        (
            "MODEL-2026-12-15-01",
            "model:price-core@2026-12-13",
            StatusCode::BAD_REQUEST,
        ),
        (
            "MODEL-2026-12-24-01",
            "model:price-core@2026-12-24",
            StatusCode::BAD_REQUEST,
        ),
        (
            "MODEL-2026-12-11-01",
            "model:price-core@2026-12-11",
            StatusCode::BAD_REQUEST,
        ),
        (
            "MODEL-2026-12-25-01",
            "model:price-core@2026-12-25",
            StatusCode::ACCEPTED,
        ),
    ] {
        let config_id = format!("cfg_{baseline_id}");
        let strategy = serde_json::json!({
            "schema": "quantrule.strategy/v12",
            "models": [model_version],
            "model_baselines": { model_version: baseline_id }
        });
        let run = serde_json::json!({
            "schema": "quantrule.run/v4",
            "model_id": model_version,
            "strategy": "strategy.json"
        });
        harness.data.add_config(
            &profile("default"),
            ConfigBundle {
                config_id: config_id.clone(),
                references: Vec::new(),
                files: BTreeMap::from([
                    ("run.json".to_owned(), run.to_string()),
                    ("strategy.json".to_owned(), strategy.to_string()),
                ]),
                valid: true,
                message: None,
                config_hash: Some(Digest::sha256(config_id.as_bytes())),
            },
        );
        let response = send(
            harness.state.clone(),
            "default",
            Method::GET,
            &format!("/models/selection/{config_id}"),
            None,
        )
        .await;
        let selection_expected = if expected == StatusCode::ACCEPTED {
            StatusCode::OK
        } else {
            expected
        };
        assert_eq!(
            response.status(),
            selection_expected,
            "selection for {baseline_id}"
        );
        if selection_expected != StatusCode::OK {
            let body = body_bytes(response).await;
            assert!(
                String::from_utf8_lossy(&body).contains("model-baseline-unknown"),
                "{baseline_id}: {}",
                String::from_utf8_lossy(&body)
            );
        }

        let response = send(
            harness.state.clone(),
            "default",
            Method::POST,
            "/runs",
            Some(serde_json::json!({
                "data_version": harness.data_version,
                "config_id": config_id
            })),
        )
        .await;
        assert_eq!(response.status(), expected, "submission for {baseline_id}");
        if expected != StatusCode::ACCEPTED {
            let body = body_bytes(response).await;
            assert!(
                String::from_utf8_lossy(&body).contains("model-baseline-unknown"),
                "{baseline_id}: {}",
                String::from_utf8_lossy(&body)
            );
        } else {
            let _: SubmitRunResponse =
                serde_json::from_slice(&body_bytes(response).await).expect("submission");
        }
    }
}
