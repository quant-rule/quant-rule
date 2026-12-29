//! The read-only programme read model.

mod common;
mod research_routes_support;

use std::path::Path;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{ImprovementPartition, ImprovementTier, Programme};
use research_routes_support::{create, harness, send};

#[test]
fn the_embedded_contract_matches_the_programme_registry_and_charter_path() {
    let contract: Programme =
        serde_json::from_str(include_str!("../../../contracts/programme.json"))
            .expect("the programme contract");
    contract.validate().expect("the contract validates");
    assert_eq!(contract.programme_id, "PROGRAM-2026-12-28-01");
    assert_eq!(contract.status, "closed");
    assert!(!contract.frozen.iter().any(|input| input == "analytics"));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    assert!(
        root.join(&contract.charter).is_file(),
        "the charter path does not exist: {}",
        contract.charter
    );
    assert!(
        root.join(&contract.adr).is_file(),
        "the ADR path does not exist: {}",
        contract.adr
    );
    let registry = std::fs::read_to_string(root.join("docs/improvement/programmes.md"))
        .expect("the programme registry");
    assert!(registry.contains(&contract.programme_id));
    assert!(registry.contains("no active programme"));
    assert!(registry.contains("closed `no_edge`"));
}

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
    assert_eq!(programme.programme_id, "PROGRAM-2026-12-28-01");
    assert_eq!(programme.title, "Balance-Price Ten-Premise Campaign");
    assert_eq!(programme.status, "closed");
    assert_eq!(programme.tier, ImprovementTier::Model);
    assert_eq!(programme.budget.holdout, "closed");
    assert_eq!(programme.cells.len(), 10);
    assert_eq!(
        programme.charter,
        "docs/governance/2026-12-28/balance-price-ten-premise-campaign.md"
    );
    assert!(!programme.frozen.iter().any(|input| input == "analytics"));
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
