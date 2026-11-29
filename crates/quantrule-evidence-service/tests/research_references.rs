//! Research dataset-reference ownership across create conflicts.

mod common;
mod research_routes_support;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{ImprovementPartition, ImprovementRunDetail, ImprovementTier};
use quantrule_evidence_service::research::MemoryImprovementStore;
use research_routes_support::racing_store::RacingStore;
use research_routes_support::{create, create_body, harness, harness_with_store, profile, send};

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
async fn concurrent_creates_keep_both_dataset_references() {
    let inner = Arc::new(MemoryImprovementStore::default());
    let racing = Arc::new(RacingStore::new(inner.clone()));
    let harness = harness_with_store(inner, racing);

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
