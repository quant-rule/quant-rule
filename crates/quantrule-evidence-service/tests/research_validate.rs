//! The read-only research preflight route.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{
    ImprovementPartition, ImprovementRunSummary, ImprovementTier, ResearchValidation,
};
use research_routes_support::{
    config_with_custom_filenames, config_with_window, create_body, harness, profile, send,
};

#[tokio::test]
async fn validate_follows_run_json_data_and_execution_filenames() {
    let harness = harness();
    harness.data.add_config(
        &profile("default"),
        config_with_custom_filenames(
            "cfg_custom",
            b"custom filenames",
            "prices.json",
            "fills.json",
            "2018-01-01",
            "2020-12-31",
        ),
    );
    let mut body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    body["config_id"] = serde_json::json!("cfg_custom");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/validate",
        Some(body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let validation: ResearchValidation =
        serde_json::from_slice(&body_bytes(response).await).expect("validation");
    assert!(validation.valid);
    assert_eq!(validation.config_from.as_deref(), Some("2018-01-01"));
    assert_eq!(validation.config_to.as_deref(), Some("2020-12-31"));
    assert!((validation.fee_rate.expect("fee rate") - 0.001).abs() < 1e-12);
    assert!((validation.slippage_bps.expect("slippage") - 2.0).abs() < 1e-12);
}

#[tokio::test]
async fn validate_reports_every_check_without_creating_a_record() {
    let harness = harness();
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/validate",
        Some(create_body(
            ImprovementTier::Model,
            ImprovementPartition::ModelDev,
        )),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let validation: ResearchValidation =
        serde_json::from_slice(&body_bytes(response).await).expect("validation");
    assert!(validation.valid);
    assert_eq!(validation.tier, ImprovementTier::Model);
    assert_eq!(validation.partition, ImprovementPartition::ModelDev);
    assert_eq!(validation.holdout_access.as_str(), "none");
    assert_eq!(validation.config_from.as_deref(), Some("2018-01-01"));
    assert_eq!(validation.config_to.as_deref(), Some("2020-12-31"));
    assert_eq!(
        validation.dataset_first_bar,
        Some(quantrule_api::date_to_epoch("2018-01-01"))
    );
    assert_eq!(validation.checks.len(), 4);
    assert!(validation.checks.iter().all(|check| check.passed));

    let list = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/research/runs",
        None,
    )
    .await;
    let rows: Vec<ImprovementRunSummary> =
        serde_json::from_slice(&body_bytes(list).await).expect("rows");
    assert!(rows.is_empty(), "the dry-run must not create a record");
}

#[tokio::test]
async fn validate_reports_a_mismatched_partition_and_bad_criteria() {
    let harness = harness();
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/validate",
        Some(create_body(
            ImprovementTier::Model,
            ImprovementPartition::StrategyDev,
        )),
    )
    .await;
    let validation: ResearchValidation =
        serde_json::from_slice(&body_bytes(response).await).expect("validation");
    assert!(!validation.valid);
    let manifest = validation
        .checks
        .iter()
        .find(|check| check.id == "manifest")
        .expect("manifest check");
    assert!(!manifest.passed);
    assert!(
        manifest
            .message
            .as_deref()
            .is_some_and(|message| message.contains("partition strategy_dev")),
        "{manifest:?}"
    );

    let mut body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    body["green_criteria"] = serde_json::json!({"criteria": []});
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/validate",
        Some(body),
    )
    .await;
    let validation: ResearchValidation =
        serde_json::from_slice(&body_bytes(response).await).expect("validation");
    assert!(!validation.valid);
    assert!(
        validation
            .checks
            .iter()
            .any(|check| check.id == "manifest" && !check.passed)
    );
}

#[tokio::test]
async fn validate_reports_a_model_only_config_and_an_outside_window() {
    let harness = harness();
    let mut body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    body["config_id"] = serde_json::json!("cfg_model_only");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/validate",
        Some(body),
    )
    .await;
    let validation: ResearchValidation =
        serde_json::from_slice(&body_bytes(response).await).expect("validation");
    assert!(!validation.valid);
    assert!(
        validation
            .checks
            .iter()
            .any(|check| check.id == "coupled" && !check.passed)
    );

    harness.data.add_config(
        &profile("default"),
        config_with_window("cfg_outside", b"outside", "2024-01-01", "2024-12-31"),
    );
    let mut body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    body["config_id"] = serde_json::json!("cfg_outside");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/validate",
        Some(body),
    )
    .await;
    let validation: ResearchValidation =
        serde_json::from_slice(&body_bytes(response).await).expect("validation");
    assert!(!validation.valid);
    assert!(
        validation
            .checks
            .iter()
            .any(|check| check.id == "partition" && !check.passed)
    );
}
