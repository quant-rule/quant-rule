//! The one-shot partition access and dataset-coverage gates.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{Digest, ImprovementPartition, ImprovementRunDetail, ImprovementTier};
use research_routes_support::{
    config_with_window, create_body, error_code, harness, link, profile, send, succeed_run,
};

#[tokio::test]
async fn create_refuses_a_dataset_that_ends_before_the_declared_window() {
    let harness = harness();
    let dataset_version = Digest::sha256(b"2023 dataset");
    harness.data.add_dataset(
        &profile("default"),
        quantrule_service_api::DatasetObject {
            data_version: dataset_version.clone(),
            object_key: format!("datasets/{}", dataset_version.as_hex()),
            sha256: dataset_version.clone(),
            candles: 10,
            first_bar: quantrule_api::date_to_epoch("2023-01-01"),
            last_bar: quantrule_api::date_to_epoch("2023-12-31"),
            bytes: 100,
        },
    );
    harness.data.add_config(
        &profile("default"),
        config_with_window("cfg_2024", b"2024", "2024-01-01", "2024-12-31"),
    );
    let mut body = create_body(
        ImprovementTier::Strategy,
        ImprovementPartition::StrategyValidation,
    );
    body["config_id"] = serde_json::json!("cfg_2024");
    body["data_version"] = serde_json::json!(dataset_version.to_string());
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(body),
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(error_code(response).await, "research.invalid");
}

#[tokio::test]
async fn a_holdout_is_one_shot_until_a_human_reset() {
    let harness = harness();
    let dataset_version = Digest::sha256(b"2025 dataset");
    harness.data.add_dataset(
        &profile("default"),
        quantrule_service_api::DatasetObject {
            data_version: dataset_version.clone(),
            object_key: format!("datasets/{}", dataset_version.as_hex()),
            sha256: dataset_version.clone(),
            candles: 10,
            first_bar: quantrule_api::date_to_epoch("2025-01-01"),
            last_bar: quantrule_api::date_to_epoch("2025-12-31"),
            bytes: 100,
        },
    );
    harness.data.add_config(
        &profile("default"),
        config_with_window("cfg_2025", b"2025", "2025-01-01", "2025-12-31"),
    );
    let mut body = create_body(
        ImprovementTier::Portfolio,
        ImprovementPartition::PortfolioHoldout,
    );
    body["config_id"] = serde_json::json!("cfg_2025");
    body["data_version"] = serde_json::json!(dataset_version.to_string());

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(body.clone()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let first: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");

    // A byte-identical rerun returns the first record and spends no access.
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(body.clone()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let rerun: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(rerun.improvement_id, first.improvement_id);

    // A changed hypothesis is a new candidate, not another holdout access.
    let mut changed = body.clone();
    changed["hypothesis"] = serde_json::json!("a different portfolio hypothesis");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(changed.clone()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(error_code(response).await, "research.conflict");

    // A human NewHypothesis decision opens exactly one more access.
    let run_id = succeed_run(&harness, Vec::new(), Digest::sha256(b"holdout")).await;
    link(&harness, &first.improvement_id, run_id).await;
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{}/decision", first.improvement_id),
        Some(serde_json::json!({
            "decision": "new-hypothesis",
            "note": "the holdout failed; the human opens one more candidate"
        })),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(changed.clone()),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);

    let mut third = changed;
    third["hypothesis"] = serde_json::json!("a third portfolio hypothesis");
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(third),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(error_code(response).await, "research.conflict");
}
