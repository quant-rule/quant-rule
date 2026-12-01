//! The trader overview read model.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{Digest, ImprovementPartition, ImprovementTier, Overview};
use research_routes_support::{artifact, create, harness, link, link_digest, send, succeed_seeded};

#[tokio::test]
async fn the_overview_composes_runs_research_baselines_and_datasets() {
    let harness = harness();

    let queued = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/runs",
        Some(serde_json::json!({
            "data_version": harness.data_version.to_string(),
            "config_id": "cfg_full"
        })),
    )
    .await;
    assert_eq!(queued.status(), StatusCode::ACCEPTED);

    let digest = Digest::sha256(b"overview digest");
    let completed = succeed_seeded(
        &harness,
        b"overview result",
        vec![
            artifact(
                &harness,
                "model/report.json",
                serde_json::json!({"flat_report": {"timeframes": []}}),
            )
            .await,
        ],
        digest.clone(),
    )
    .await;

    let pending = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;
    link(&harness, &pending.improvement_id, completed.clone()).await;

    let accepted = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;
    link(&harness, &accepted.improvement_id, completed).await;
    link_digest(&harness, &accepted.improvement_id, digest).await;
    let decision = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{}/decision", accepted.improvement_id),
        Some(serde_json::json!({
            "decision": "accepted",
            "note": "the overview fixture passed"
        })),
    )
    .await;
    assert_eq!(decision.status(), StatusCode::OK);

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/overview",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let overview: Overview = serde_json::from_slice(&body_bytes(response).await).expect("overview");
    assert_eq!(overview.counts.active_runs, 1);
    assert_eq!(overview.counts.recent_results, 1);
    assert_eq!(overview.counts.pending_decisions, 1);
    assert_eq!(overview.counts.baselines, 1);
    assert_eq!(overview.counts.datasets, 1);
    assert_eq!(overview.active_runs.len(), 1);
    assert_eq!(overview.active_runs[0].status.as_str(), "queued");
    assert_eq!(overview.recent_results.len(), 1);
    assert_eq!(overview.recent_results[0].status.as_str(), "succeeded");
    assert_eq!(
        overview.pending_decisions[0].improvement_id,
        pending.improvement_id
    );
    assert_eq!(overview.baselines[0].tier, ImprovementTier::Model);
    assert_eq!(overview.baselines[0].baseline_id, accepted.improvement_id);
    assert_eq!(overview.latest_datasets.len(), 1);
    assert_eq!(
        overview.latest_datasets[0].data_version,
        harness.data_version
    );
}

#[tokio::test]
async fn the_overview_is_profile_scoped_and_empty_for_a_new_profile() {
    let harness = harness();
    let response = send(
        harness.state.clone(),
        "empty",
        Method::GET,
        "/overview",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let overview: Overview = serde_json::from_slice(&body_bytes(response).await).expect("overview");
    assert_eq!(overview.counts.active_runs, 0);
    assert_eq!(overview.counts.recent_results, 0);
    assert_eq!(overview.counts.pending_decisions, 0);
    assert_eq!(overview.counts.baselines, 0);
    assert_eq!(overview.latest_datasets.len(), 0);
}
