//! The research record action lists.

mod common;
mod research_routes_support;

use axum::http::{Method, StatusCode};
use common::body_bytes;
use quantrule_api::{
    Digest, ImprovementPartition, ImprovementRunState, ImprovementRunSummary, ImprovementTier,
};
use research_routes_support::{
    artifact, create, create_body, error_code, harness, link, profile, send, show, succeed_run,
};

#[tokio::test]
async fn allowed_actions_follow_the_research_state() {
    let harness = harness();
    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(create_body(
            ImprovementTier::Model,
            ImprovementPartition::ModelDev,
        )),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let created: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    let id = created["improvement_id"]
        .as_str()
        .expect("the improvement id")
        .to_owned();
    assert_eq!(
        created["allowed_actions"],
        serde_json::json!(["submit", "compare"]),
        "a created detail offers submit and compare"
    );

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/research/runs",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let rows: Vec<serde_json::Value> =
        serde_json::from_slice(&body_bytes(response).await).expect("list");
    let row = rows
        .iter()
        .find(|row| row["improvement_id"] == serde_json::json!(id))
        .expect("the created row");
    assert_eq!(
        row["allowed_actions"],
        serde_json::json!(["submit", "compare", "archive"]),
        "a created history row adds archive"
    );

    let artifact = artifact(&harness, "model/report.json", serde_json::json!({})).await;
    let run_id = succeed_run(&harness, vec![artifact], Digest::sha256(b"canonical")).await;
    link(&harness, &id, run_id).await;

    let detail = show(&harness, "default", &id).await;
    assert_eq!(detail.state, ImprovementRunState::Submitted);
    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        &format!("/research/runs/{id}"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let shown: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(
        shown["allowed_actions"],
        serde_json::json!(["decide", "compare"]),
        "a submitted detail offers decide and compare"
    );

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{id}/decision"),
        Some(serde_json::json!({"decision": "no-edge", "note": "the window showed no edge"})),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let decided: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    assert_eq!(
        decided["allowed_actions"],
        serde_json::json!(["compare"]),
        "a decided detail is locked and offers compare only"
    );

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{id}/archive"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let archived: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("summary");
    assert_eq!(
        archived["allowed_actions"],
        serde_json::json!(["compare"]),
        "an archived decided record is evidence and offers no erase"
    );

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        "/research/runs",
        Some(create_body(
            ImprovementTier::Model,
            ImprovementPartition::ModelDev,
        )),
    )
    .await;
    assert_eq!(response.status(), StatusCode::CREATED);
    let second: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("detail");
    let second_id = second["improvement_id"]
        .as_str()
        .expect("the second improvement id")
        .to_owned();

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{second_id}/archive"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let archived: serde_json::Value =
        serde_json::from_slice(&body_bytes(response).await).expect("summary");
    assert_eq!(
        archived["allowed_actions"],
        serde_json::json!(["submit", "compare", "erase"]),
        "an archived created record is erasable"
    );

    let response = send(
        harness.state.clone(),
        "default",
        Method::DELETE,
        &format!("/research/runs/{second_id}?confirm={second_id}"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn archive_and_erase_manage_the_dataset_reference() {
    let harness = harness();
    let detail = create(
        &harness,
        "default",
        ImprovementTier::Model,
        ImprovementPartition::ModelDev,
    )
    .await;
    let id = detail.improvement_id.clone();
    let data_version = detail.manifest.data_version.to_string();
    let reference = format!("research:{id}");
    assert_eq!(
        harness
            .data
            .reference_ids(&profile("default"), &data_version),
        vec![reference.clone()]
    );

    let response = send(
        harness.state.clone(),
        "default",
        Method::POST,
        &format!("/research/runs/{id}/archive"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let summary: ImprovementRunSummary =
        serde_json::from_slice(&body_bytes(response).await).expect("summary");
    assert!(summary.archived_at.is_some());

    let response = send(
        harness.state.clone(),
        "default",
        Method::GET,
        "/research/runs?include_archived=true",
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let rows: Vec<ImprovementRunSummary> =
        serde_json::from_slice(&body_bytes(response).await).expect("research list");
    assert!(rows.iter().any(|row| row.improvement_id == id));

    let response = send(
        harness.state.clone(),
        "default",
        Method::DELETE,
        &format!("/research/runs/{id}?confirm=wrong"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::CONFLICT);
    assert_eq!(error_code(response).await, "history.state");

    let response = send(
        harness.state.clone(),
        "default",
        Method::DELETE,
        &format!("/research/runs/{id}?confirm={id}"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        harness
            .data
            .reference_ids(&profile("default"), &data_version)
            .is_empty(),
        "the dataset reference survived the research erase"
    );

    let response = send(
        harness.state,
        "default",
        Method::GET,
        &format!("/research/runs/{id}"),
        None,
    )
    .await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
