//! Research id allocation: archived and erased ids are never reissued.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{ImprovementPartition, ImprovementRunDetail, ImprovementTier};
use research_routes_support::{Harness, create_body, harness, profile, send};

fn body(hypothesis: &str) -> serde_json::Value {
    let mut body = create_body(ImprovementTier::Model, ImprovementPartition::ModelDev);
    body["hypothesis"] = serde_json::json!(hypothesis);
    body
}

async fn create_with(harness: &Harness, hypothesis: &str) -> ImprovementRunDetail {
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(body(hypothesis)),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    serde_json::from_slice(&body_bytes(response).await).expect("detail")
}

async fn archive(harness: &Harness, id: &str) {
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{id}/archive"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
}

async fn erase(harness: &Harness, id: &str) {
    let response = send(
        harness.state.clone(),
        "default",
        Method::DELETE,
        &format!("/research/runs/{id}?confirm={id}"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn an_erased_id_is_not_reissued() {
    let harness = harness();
    let first = create_with(&harness, "the first allocation").await;
    let first_id = first.improvement_id.clone();
    archive(&harness, &first_id).await;

    let second = create_with(&harness, "the second allocation").await;
    let second_id = second.improvement_id.clone();
    assert_ne!(second_id, first_id);
    assert!(second_id.ends_with("-02"));
    archive(&harness, &second_id).await;

    let data_version = first.manifest.data_version.to_string();
    let first_reference = format!("research:{first_id}");
    let second_reference = format!("research:{second_id}");
    assert_eq!(
        harness
            .data
            .reference_ids(&profile("default"), &data_version),
        vec![first_reference.clone(), second_reference]
    );

    erase(&harness, &second_id).await;
    assert_eq!(
        harness
            .data
            .reference_ids(&profile("default"), &data_version),
        vec![first_reference.clone()]
    );

    let third = create_with(&harness, "the third allocation").await;
    assert_ne!(third.improvement_id, first_id);
    assert_ne!(third.improvement_id, second_id);
    assert!(third.improvement_id.ends_with("-03"));
    assert_eq!(
        harness
            .data
            .reference_ids(&profile("default"), &data_version),
        vec![
            first_reference,
            format!("research:{}", third.improvement_id),
        ]
    );
}
