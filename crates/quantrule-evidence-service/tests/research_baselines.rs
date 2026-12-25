//! Current-baseline selection and supersession.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{
    BaselineRecord, Digest, ImprovementComparison, ImprovementPartition, ImprovementRunDetail,
    ImprovementTier,
};
use quantrule_evidence_service::research::{ImprovementStore, seeded_baselines};
use research_routes_support::{
    Harness, artifact, create, harness, link, link_digest, profile, send, succeed_run,
    succeed_seeded,
};

fn model_report() -> serde_json::Value {
    serde_json::json!({
        "flat_report": {"timeframes": [
            {"timeframe_secs": 60, "bars": 100, "expected_bars": 100, "missing_bars": 0,
             "coverage_share": 1.0, "session_expected_bars": 100, "session_missing_bars": 0,
             "session_coverage_share": 1.0}
        ]}
    })
}

async fn accept(harness: &Harness, id: &str) {
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{id}/decision"),
        Some(serde_json::json!({"decision": "accepted", "note": "the criteria passed"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let _: ImprovementRunDetail =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
}

async fn seeded(harness: &Harness) {
    for baseline in seeded_baselines() {
        harness
            .improvements
            .add_baseline(profile("default"), baseline)
            .await
            .expect("seeded baseline");
    }
}

#[tokio::test]
async fn the_seeded_model_chain_exposes_the_current_baseline_after_the_reset() {
    let harness = harness();
    seeded(&harness).await;

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/research/baselines/model",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let baseline: BaselineRecord =
        serde_json::from_slice(&body_bytes(response).await).expect("baseline");
    assert_eq!(baseline.baseline_id, "MODEL-2026-12-25-01");
    assert_eq!(baseline.accepted_on, "2026-12-25");
    assert_eq!(
        baseline.model_version.as_deref(),
        Some("model:price-core@2026-12-25")
    );
    assert_eq!(baseline.supersedes.as_deref(), Some("MODEL-2026-12-24-01"));
}

#[tokio::test]
async fn the_seeded_model_chain_remains_readable_as_history() {
    let harness = harness();
    seeded(&harness).await;

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/research/baselines",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let rows: Vec<BaselineRecord> =
        serde_json::from_slice(&body_bytes(response).await).expect("baselines");
    assert_eq!(rows.len(), 6);
    assert_eq!(rows[0].baseline_id, "MODEL-2026-12-25-01");
    assert_eq!(rows[1].baseline_id, "MODEL-2026-12-24-01");
    assert_eq!(rows[2].baseline_id, "MODEL-2026-12-15-01");
    assert_eq!(rows[3].baseline_id, "MODEL-2026-11-04-04..05");
    assert_eq!(rows[5].baseline_id, "MODEL-2026-11-04-10..11");
    assert_eq!(rows[0].accepted_on, "2026-12-25");
    assert_eq!(rows[1].accepted_on, "2026-12-24");
    assert_eq!(rows[2].accepted_on, "2026-12-15");
    assert!(
        rows.iter()
            .skip(3)
            .all(|row| row.accepted_on == "2026-11-04")
    );
}

#[tokio::test]
async fn a_second_acceptance_supersedes_the_first() {
    let harness = harness();
    let first = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;
    let first_run = succeed_run(&harness, Vec::new(), Digest::sha256(b"first baseline")).await;
    link(&harness, &first.improvement_id, first_run).await;
    link_digest(
        &harness,
        &first.improvement_id,
        Digest::sha256(b"first baseline"),
    )
    .await;
    accept(&harness, &first.improvement_id).await;

    let second = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;
    let second_run = succeed_seeded(
        &harness,
        b"second baseline run",
        vec![artifact(&harness, "model/report.json", model_report()).await],
        Digest::sha256(b"second baseline digest"),
    )
    .await;
    link(&harness, &second.improvement_id, second_run).await;
    link_digest(
        &harness,
        &second.improvement_id,
        Digest::sha256(b"second baseline digest"),
    )
    .await;
    accept(&harness, &second.improvement_id).await;

    let rows = harness
        .improvements
        .baselines(profile("default"))
        .await
        .expect("baselines");
    assert_eq!(rows.len(), 2);
    let first_row = rows
        .iter()
        .find(|row| row.baseline_id == first.improvement_id)
        .expect("the first baseline");
    let second_row = rows
        .iter()
        .find(|row| row.baseline_id == second.improvement_id)
        .expect("the second baseline");
    assert_eq!(first_row.supersedes, None);
    assert_eq!(
        second_row.supersedes.as_deref(),
        Some(first.improvement_id.as_str())
    );

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/research/baselines/model",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let shown: BaselineRecord =
        serde_json::from_slice(&body_bytes(response).await).expect("baseline");
    assert_eq!(shown.baseline_id, second.improvement_id);

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("/research/runs/{}/compare", second.improvement_id),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let comparison: ImprovementComparison =
        serde_json::from_slice(&body_bytes(response).await).expect("comparison");
    assert_eq!(
        comparison.baseline_id.as_deref(),
        Some(second.improvement_id.as_str())
    );

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!(
            "/research/runs/{}/compare?baseline={}",
            second.improvement_id, first.improvement_id
        ),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let comparison: ImprovementComparison =
        serde_json::from_slice(&body_bytes(response).await).expect("comparison");
    assert_eq!(
        comparison.baseline_id.as_deref(),
        Some(first.improvement_id.as_str())
    );
}

#[tokio::test]
async fn compare_uses_the_seeded_current_baseline_without_a_pipeline_run() {
    let harness = harness();
    seeded(&harness).await;
    let detail = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;
    let run = succeed_run(
        &harness,
        vec![artifact(&harness, "model/report.json", model_report()).await],
        Digest::sha256(b"seeded candidate"),
    )
    .await;
    link(&harness, &detail.improvement_id, run).await;

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("/research/runs/{}/compare", detail.improvement_id),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let comparison: ImprovementComparison =
        serde_json::from_slice(&body_bytes(response).await).expect("comparison");
    assert_eq!(
        comparison.baseline_id.as_deref(),
        Some("MODEL-2026-12-25-01")
    );
    assert!(comparison.note.is_some());
}
