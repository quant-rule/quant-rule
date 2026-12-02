//! The read-only programme read model.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{ImprovementPartition, ImprovementTier, Programme};
use research_routes_support::{create, harness, send};

#[tokio::test]
async fn the_programme_returns_the_record_and_profile_links() {
    let harness = harness();
    let run = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/programme",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let programme: Programme =
        serde_json::from_slice(&body_bytes(response).await).expect("programme");
    assert_eq!(programme.programme_id, "PROGRAM-2026-11-04-04");
    assert_eq!(programme.title, "V5 Model Program");
    assert_eq!(programme.tier, ImprovementTier::Model);
    assert_eq!(programme.budget.holdout, "closed");
    assert_eq!(programme.cells.len(), 3);
    assert_eq!(programme.links.runs.len(), 1);
    assert_eq!(programme.links.runs[0].improvement_id, run.improvement_id);

    let alpha = send(
        harness.state.clone(),
        "alpha",
        Method::GET,
        "/programme",
        None,
    )
    .await;
    let programme: Programme = serde_json::from_slice(&body_bytes(alpha).await).expect("programme");
    assert!(programme.links.runs.is_empty());
    assert!(programme.links.baselines.is_empty());
}
