//! Model roster, baseline/grade, and selection read routes.

mod common;
mod research_routes_support;

use std::collections::BTreeMap;

use axum::http::{Method, StatusCode};
use quantrule_api::{
    BaselineRecord, Digest, ImprovementTier, ModelPortfolioView, ModelSelectionView,
};
use quantrule_evidence_service::research::ImprovementStore;
use quantrule_service_api::ConfigBundle;

async fn body_bytes(response: axum::response::Response) -> Vec<u8> {
    axum::body::to_bytes(response.into_body(), 1_048_576)
        .await
        .expect("body")
        .to_vec()
}
use research_routes_support::{harness, profile, send};

#[tokio::test]
async fn roster_joins_models_claims_and_baselines() {
    let harness = harness();
    harness
        .improvements
        .add_baseline(
            profile("default"),
            BaselineRecord {
                model_version: Some("model:trend@2026-12-17".to_owned()),
                baseline_id: "MODEL-TREND-TEST-01".to_owned(),
                tier: ImprovementTier::Model,
                run_id: None,
                improvement_id: Some("MODEL-2026-12-17-01".to_owned()),
                accepted_by: "Human".to_owned(),
                accepted_on: "2026-12-17".to_owned(),
                scope: "trend synthetic fixture baseline".to_owned(),
                supersedes: None,
                created_at: "2026-12-17T00:00:00Z".to_owned(),
            },
        )
        .await
        .expect("baseline");
    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/models",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let view: ModelPortfolioView =
        serde_json::from_slice(&body_bytes(response).await).expect("portfolio");
    assert_eq!(view.schema, "quantrule.model-portfolio-view/v1");
    assert_eq!(view.models.len(), 15);
    assert_eq!(view.baselines.len(), 1);
    assert_eq!(view.baselines[0].baseline_id, "MODEL-TREND-TEST-01");
    let total_claims: u64 = view.models.iter().map(|model| model.total_claims).sum();
    assert_eq!(total_claims, 466);
    let trend = view
        .models
        .iter()
        .find(|model| model.line == "trend")
        .expect("trend");
    assert!(trend.indicators.contains(&"supertrend".to_owned()));
    assert!(
        trend
            .owned_events
            .iter()
            .any(|id| id == "signal.supertrend_flip")
    );
    let cross = view
        .models
        .iter()
        .find(|model| model.line == "cross-asset")
        .expect("cross-asset");
    assert!(cross.executable);
    assert!(
        cross
            .indicators
            .iter()
            .any(|indicator| indicator == "cross_asset_spread")
    );
    assert!(
        view.models
            .iter()
            .all(|model| model.line != "liquidation-pressure")
    );
    let liquidity = view
        .models
        .iter()
        .find(|model| model.line == "liquidity")
        .expect("liquidity");
    assert!(liquidity.executable);
    assert!(
        liquidity
            .indicators
            .contains(&"anchored_price_activity".to_owned())
    );
    assert!(
        liquidity
            .owned_events
            .contains(&"signal.liquidation_pressure_imbalance".to_owned())
    );
    assert_eq!(liquidity.eligible_claims, 0);
    for claim_id in ["CLM-0448", "CLM-0465", "CLM-0466"] {
        assert!(
            liquidity
                .claims
                .iter()
                .any(|claim| claim.claim_id == claim_id),
            "missing liquidity claim {claim_id}"
        );
    }
}

#[tokio::test]
async fn selection_joins_the_strategy_models_baselines_and_claim_grades() {
    let harness = harness();
    for (baseline_id, scope) in [
        ("MODEL-TREND-TEST-01", "trend synthetic fixture baseline"),
        ("MODEL-VOL-TEST-01", "volatility synthetic fixture baseline"),
    ] {
        harness
            .improvements
            .add_baseline(
                profile("default"),
                BaselineRecord {
                    model_version: Some(if baseline_id.starts_with("MODEL-TREND") {
                        "model:trend@2026-12-17".to_owned()
                    } else {
                        "model:volatility@2026-12-17".to_owned()
                    }),
                    baseline_id: baseline_id.to_owned(),
                    tier: ImprovementTier::Model,
                    run_id: None,
                    improvement_id: Some("MODEL-2026-12-17-01".to_owned()),
                    accepted_by: "Human".to_owned(),
                    accepted_on: "2026-12-17".to_owned(),
                    scope: scope.to_owned(),
                    supersedes: None,
                    created_at: "2026-12-17T00:00:00Z".to_owned(),
                },
            )
            .await
            .expect("baseline");
    }
    let strategy = serde_json::json!({
        "schema": "quantrule.strategy/v12",
        "id": "strategy:trend-test@2026-12-17",
        "models": ["model:trend@2026-12-17", "model:volatility@2026-12-17"],
        "model_baselines": {
            "model:trend@2026-12-17": "MODEL-TREND-TEST-01",
            "model:volatility@2026-12-17": "MODEL-VOL-TEST-01"
        },
        "engine": "event_composite",
        "execution_timeframe": "1h",
        "context_timeframes": [],
        "entry": [{"kind": "event", "claim_id": "CLM-0237"}],
        "exit": [],
        "risk": {"stop_atr_multiple": 2.0, "reward_to_risk": 1.5}
    });
    let run = serde_json::json!({
        "schema": "quantrule.run/v4",
        "model_id": "model:trend@2026-12-17",
        "strategy": "strategy.json"
    });
    let bundle = ConfigBundle {
        config_id: "cfg_v12".to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([
            ("run.json".to_owned(), run.to_string()),
            ("strategy.json".to_owned(), strategy.to_string()),
            ("data.json".to_owned(), "{}".to_owned()),
        ]),
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(b"v12 config")),
    };
    harness.data.add_config(&profile("default"), bundle);

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/models/selection/cfg_v12",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let selection: ModelSelectionView =
        serde_json::from_slice(&body_bytes(response).await).expect("selection");
    assert_eq!(
        selection.strategy_id.as_deref(),
        Some("strategy:trend-test@2026-12-17")
    );
    assert_eq!(selection.selected_models.len(), 2);
    let trend = &selection.selected_models[0];
    assert_eq!(trend.model_id, "model:trend@2026-12-17");
    assert_eq!(trend.owner_model.as_deref(), Some("trend"));
    assert_eq!(trend.baseline_ref, "MODEL-TREND-TEST-01");
    assert_eq!(trend.claim_ids, vec!["CLM-0237".to_owned()]);
    assert!(
        trend
            .claims
            .iter()
            .any(|claim| claim.claim_id == "CLM-0237")
    );
    assert!(!trend.claims.is_empty());

    let mut unknown_baseline = strategy.clone();
    unknown_baseline["model_baselines"]["model:volatility@2026-12-17"] =
        serde_json::json!("MODEL-VOL-UNKNOWN-99");
    let unknown_bundle = ConfigBundle {
        config_id: "cfg_unknown_baseline".to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([
            ("run.json".to_owned(), run.to_string()),
            ("strategy.json".to_owned(), unknown_baseline.to_string()),
        ]),
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(b"unknown baseline config")),
    };
    harness.data.add_config(&profile("default"), unknown_bundle);
    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/models/selection/cfg_unknown_baseline",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("error json");
    assert!(
        envelope["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("model-baseline-unknown")),
        "{envelope}"
    );

    let mut mismatched = strategy.clone();
    mismatched["model_baselines"]["model:trend@2026-12-17"] =
        serde_json::json!("MODEL-VOL-TEST-01");
    let mismatch_bundle = ConfigBundle {
        config_id: "cfg_mismatched_baseline".to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([
            ("run.json".to_owned(), run.to_string()),
            ("strategy.json".to_owned(), mismatched.to_string()),
        ]),
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(b"mismatched baseline config")),
    };
    harness
        .data
        .add_config(&profile("default"), mismatch_bundle);
    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/models/selection/cfg_mismatched_baseline",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let envelope: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("error json");
    assert!(
        envelope["error"]["message"]
            .as_str()
            .is_some_and(|message| message.contains("model-baseline-mismatch")),
        "{envelope}"
    );

    let mut invalid = serde_json::json!({
        "schema": "quantrule.strategy/v11",
        "id": "strategy:old@2026-12-17",
        "engine": "event_composite",
        "execution_timeframe": "1h",
        "context_timeframes": [],
        "entry": [],
        "risk": {"stop_atr_multiple": 2.0, "reward_to_risk": 1.5}
    });
    let old_bundle = ConfigBundle {
        config_id: "cfg_v11".to_owned(),
        references: Vec::new(),
        files: BTreeMap::from([
            (
                "run.json".to_owned(),
                serde_json::json!({"model_id": "model:price-core@2026-12-25", "strategy": "strategy.json"})
                    .to_string(),
            ),
            ("strategy.json".to_owned(), invalid.to_string()),
        ]),
        valid: true,
        message: None,
        config_hash: Some(Digest::sha256(b"v11 config")),
    };
    harness.data.add_config(&profile("default"), old_bundle);
    invalid["schema"] = serde_json::json!("quantrule.strategy/v11");
    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/models/selection/cfg_v11",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/models/selection/missing",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}
