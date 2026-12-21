//! The run report read model over published portfolio metrics.

mod common;
mod runs_support;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use common::body_bytes;
use quantrule_api::{Digest, ErrorCode, ErrorEnvelope, PROFILE_HEADER, RunReport, RunState};
use quantrule_evidence_service::router;
use quantrule_evidence_service::runs::{MemoryRuns, RunStore};
use quantrule_service_api::RunManifest;
use std::sync::Arc;
use tower::ServiceExt;

use runs_support::{finished_run_named, new_run, state_with};

const METRICS: &str = r#"{
  "schema": "quantrule.portfolio-metrics/v1",
  "initial_cash": 10000.0,
  "final_equity": 10200.0,
  "total_return": 0.02,
  "realized_pnl": 200.0,
  "unrealized_pnl": 0.0,
  "gross_pnl": 210.0,
  "net_pnl": 200.0,
  "execution_fees": 5.0,
  "commission": 5.0,
  "funding_paid": 0.0,
  "funding_received": 0.0,
  "max_drawdown": 0.01,
  "max_drawdown_duration_bars": 3,
  "trades": 2,
  "wins": 1,
  "losses": 1,
  "win_rate": 0.5,
  "profit_factor": 2.0,
  "average_trade": 100.0,
  "average_hold_bars": 4.0,
  "exposure": null,
  "halted": false,
  "open_position": null,
  "monthly_returns": [
    {"year": 2026, "month": 11, "return_fraction": 0.01},
    {"year": 2026, "month": 12, "return_fraction": null}
  ]
}"#;

fn metrics_bytes() -> Vec<u8> {
    METRICS.as_bytes().to_vec()
}

async fn get_report(
    state: Arc<quantrule_evidence_service::EvidenceState>,
    id: &str,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::get(format!("/runs/{id}/report"))
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response")
}

#[tokio::test]
async fn a_finished_run_publishes_its_metrics_and_monthly_returns() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, digest, _) =
        finished_run_named(&runs, &objects, "portfolio/metrics.json", &metrics_bytes()).await;
    let state = state_with(runs, objects);

    let response = get_report(state, &id).await;
    assert_eq!(response.status(), StatusCode::OK);
    let report: RunReport = serde_json::from_slice(&body_bytes(response).await).expect("report");
    assert!(report.available);
    assert_eq!(report.status, RunState::Succeeded);
    assert_eq!(report.digest, Some(digest));
    let metrics = report.metrics.expect("metrics");
    assert_eq!(metrics.total_return, 0.02);
    assert_eq!(metrics.net_pnl, 200.0);
    assert_eq!(metrics.trades, 2);
    assert_eq!(metrics.monthly_returns.len(), 2);
    assert_eq!(metrics.monthly_returns[1].return_fraction, None);
}

#[tokio::test]
async fn a_run_without_metrics_is_unavailable_not_zero() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _, _) = finished_run_named(&runs, &objects, "results.json", b"{\"profit\":1}").await;
    let state = state_with(runs, objects);

    let response = get_report(state, &id).await;
    assert_eq!(response.status(), StatusCode::OK);
    let report: RunReport = serde_json::from_slice(&body_bytes(response).await).expect("report");
    assert!(!report.available);
    assert!(report.metrics.is_none());
    assert!(
        report
            .note
            .as_deref()
            .unwrap_or_default()
            .contains("no portfolio metrics")
    );
}

#[tokio::test]
async fn a_queued_run_is_unavailable_with_its_state() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let submitted = runs
        .submit(common::profile("default"), new_run(b"queued-report"))
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let state = state_with(runs, objects);

    let response = get_report(state, &id).await;
    assert_eq!(response.status(), StatusCode::OK);
    let report: RunReport = serde_json::from_slice(&body_bytes(response).await).expect("report");
    assert!(!report.available);
    assert_eq!(report.status, RunState::Queued);
    assert_eq!(report.note.as_deref(), Some("the run is queued"));
}

#[tokio::test]
async fn an_unknown_run_is_not_found() {
    let state = state_with(MemoryRuns::default(), common::MemoryObjects::default());
    let response = get_report(state, &Digest::sha256(b"missing").to_string()).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("run.not_found"), "{text}");
}

#[tokio::test]
async fn malformed_metrics_are_an_internal_defect() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _, _) = finished_run_named(&runs, &objects, "portfolio/metrics.json", b"{}").await;
    let state = state_with(runs, objects);

    let response = get_report(state, &id).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("portfolio metrics are invalid"), "{text}");
}

#[tokio::test]
async fn a_changed_metrics_blob_is_refused() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _, _) =
        finished_run_named(&runs, &objects, "portfolio/metrics.json", &metrics_bytes()).await;
    let key = RunManifest::blob_key(&Digest::sha256(&metrics_bytes()));
    objects
        .store(&key, b"{\"total_return\":0.5}".to_vec())
        .await
        .expect("overwrite");
    let state = state_with(runs, objects);

    let response = get_report(state, &id).await;
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("does not match the run record"), "{text}");
}

const TRADES: &str = "trade_id,side,quantity,entry_bar,entry_time,entry_price,exit_bar,exit_time,exit_price,gross_pnl,execution_fees,commission,funding,net_pnl,return_fraction,hold_bars,exit_reason\n1,long,2,10,1700000000,100,20,1700000900,110,20,1,2,0.5,16.5,0.00165,10,target\n";
const EQUITY: &str = "date,cash,position_value,equity,peak_equity,drawdown\n1700000000,9000,1000,10000,10000,0\n1700086400,9200,1100,10300,10300,0\n";

#[tokio::test]
async fn a_finished_run_publishes_its_trades_and_equity() {
    use quantrule_api::{RunEquity, RunTrades};
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (trade_run, _, _) =
        finished_run_named(&runs, &objects, "portfolio/trades.csv", TRADES.as_bytes()).await;
    let (equity_run, _, _) =
        finished_run_named(&runs, &objects, "portfolio/equity.csv", EQUITY.as_bytes()).await;
    let state = state_with(runs, objects);

    let response = get_json(state.clone(), &format!("/runs/{trade_run}/trades?limit=50")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let trades: RunTrades = serde_json::from_slice(&body_bytes(response).await).expect("trades");
    assert!(trades.available);
    assert_eq!(trades.total, 1);
    assert_eq!(trades.limit, 50);
    assert_eq!(trades.trades[0].side, "long");
    assert_eq!(trades.trades[0].exit_reason, "target");
    assert!(trades.trades[0].entry_time.contains('T'));

    let response = get_json(state, &format!("/runs/{equity_run}/equity")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let equity: RunEquity = serde_json::from_slice(&body_bytes(response).await).expect("equity");
    assert!(equity.available);
    assert_eq!(equity.points.len(), 2);
    assert_eq!(equity.points[1].equity, 10300.0);
}

#[tokio::test]
async fn trades_limit_and_missing_artifacts_are_explicit() {
    use quantrule_api::RunTrades;
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _, _) =
        finished_run_named(&runs, &objects, "portfolio/trades.csv", TRADES.as_bytes()).await;
    let (no_metrics, _, _) = finished_run_named(&runs, &objects, "results.json", b"{}").await;
    let state = state_with(runs, objects);

    let response = get_json(state.clone(), &format!("/runs/{id}/trades?limit=0")).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let text = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(text.contains("run.invalid"), "{text}");

    let response = get_json(state, &format!("/runs/{no_metrics}/trades")).await;
    let trades: RunTrades = serde_json::from_slice(&body_bytes(response).await).expect("trades");
    assert!(!trades.available);
    assert!(
        trades
            .note
            .as_deref()
            .unwrap_or_default()
            .contains("no trades")
    );
}

async fn get_json(
    state: Arc<quantrule_evidence_service::EvidenceState>,
    path: &str,
) -> axum::response::Response {
    router(state)
        .oneshot(
            Request::get(path)
                .header(PROFILE_HEADER, "default")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response")
}

#[tokio::test]
async fn malformed_compare_and_trades_queries_return_the_error_envelope() {
    let state = state_with(MemoryRuns::default(), common::MemoryObjects::default());
    let id = format!("sha256:{}", "0".repeat(64));
    for path in [
        format!("/runs/{id}/compare?baseline=%FF"),
        format!("/runs/{id}/trades?limit=not-a-number"),
    ] {
        let response = get_json(Arc::clone(&state), &path).await;
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
        let envelope: ErrorEnvelope = serde_json::from_slice(&body_bytes(response).await)
            .unwrap_or_else(|error| panic!("{path} did not return the JSON envelope: {error}"));
        assert_eq!(envelope.error.code, ErrorCode::RunInvalid, "{path}");
        assert!(!envelope.error.message.is_empty(), "{path}");
    }
}

#[tokio::test]
async fn two_finished_runs_compare_their_published_metrics() {
    use quantrule_api::RunComparison;
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let candidate = METRICS.replace("\"total_return\": 0.02", "\"total_return\": 0.03");
    let (candidate_run, _, _) = finished_run_named(
        &runs,
        &objects,
        "portfolio/metrics.json",
        candidate.as_bytes(),
    )
    .await;
    let (baseline_run, _, _) = finished_run_named(
        &runs,
        &objects,
        "portfolio/metrics.json",
        METRICS.as_bytes(),
    )
    .await;
    let state = state_with(runs, objects);

    let response = get_json(
        state,
        &format!("/runs/{candidate_run}/compare?baseline={baseline_run}"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let comparison: RunComparison =
        serde_json::from_slice(&body_bytes(response).await).expect("comparison");
    assert!(comparison.available);
    let row = comparison
        .rows
        .iter()
        .find(|row| row.metric == "total_return")
        .expect("total_return row");
    assert_eq!(row.candidate, Some(0.03));
    assert_eq!(row.baseline, Some(0.02));
    assert!((row.delta.unwrap_or_default() - 0.01).abs() < 1e-12);
    assert_eq!(row.direction, "higher");
}

#[tokio::test]
async fn a_comparison_without_baseline_metrics_is_unavailable() {
    use quantrule_api::RunComparison;
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (candidate_run, _, _) = finished_run_named(
        &runs,
        &objects,
        "portfolio/metrics.json",
        METRICS.as_bytes(),
    )
    .await;
    let (baseline_run, _, _) = finished_run_named(&runs, &objects, "results.json", b"{}").await;
    let state = state_with(runs, objects);

    let response = get_json(
        state,
        &format!("/runs/{candidate_run}/compare?baseline={baseline_run}"),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let comparison: RunComparison =
        serde_json::from_slice(&body_bytes(response).await).expect("comparison");
    assert!(!comparison.available);
    assert!(comparison.rows.is_empty());
    assert!(
        comparison
            .note
            .as_deref()
            .unwrap_or_default()
            .contains("baseline publishes no portfolio metrics")
    );
}
