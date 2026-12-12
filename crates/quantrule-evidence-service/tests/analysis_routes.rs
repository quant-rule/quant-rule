//! The derived analysis and canonical chart routes.
//!
//! One succeeded run carries the published portfolio, execution, and model
//! artifacts. The test reads the analysis, every manifest chart, every SVG, and
//! the ZIP, so a route that silently stops publishing is caught here.

mod common;
mod runs_support;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use common::body_bytes;
use quantrule_api::{Digest, PROFILE_HEADER, RunAnalysis, RunChartManifest};
use quantrule_evidence_service::leader::LeaderLease;
use quantrule_evidence_service::router;
use quantrule_evidence_service::runs::{ClaimOutcome, MemoryRuns, NewRun, RunStore};
use quantrule_service_api::RunManifest;
use std::sync::Arc;
use tower::ServiceExt;

use runs_support::state_with;

const METRICS: &str = r#"{
  "schema": "quantrule.portfolio-metrics/v1",
  "initial_cash": 10000.0,
  "final_equity": 11240.0,
  "total_return": 0.124,
  "realized_pnl": 1240.0,
  "unrealized_pnl": 0.0,
  "gross_pnl": 1368.4,
  "net_pnl": 1240.0,
  "execution_fees": 50.0,
  "commission": 50.0,
  "funding_paid": 28.4,
  "funding_received": 0.0,
  "max_drawdown": 0.084,
  "max_drawdown_duration_bars": 22,
  "trades": 3,
  "wins": 2,
  "losses": 1,
  "win_rate": 0.6666666667,
  "profit_factor": 1.82,
  "average_trade": 413.3333333,
  "average_hold_bars": 4.0,
  "exposure": 0.37,
  "halted": false,
  "open_position": null,
  "monthly_returns": [
    {"year": 2025, "month": 1, "return_fraction": 0.02},
    {"year": 2025, "month": 2, "return_fraction": 0.03},
    {"year": 2025, "month": 3, "return_fraction": -0.01}
  ]
}"#;

const TRADES: &str = "trade_id,side,quantity,entry_bar,entry_time,entry_price,exit_bar,exit_time,exit_price,gross_pnl,execution_fees,commission,funding,net_pnl,return_fraction,hold_bars,exit_reason\n1,long,2,10,1735689600,100,20,1735776000,110,20,1,2,0.5,16.5,0.00165,10,target\n2,short,1,40,1738368000,110,45,1738454400,104,6,0.5,1,0.1,4.4,0.00044,5,strategy\n3,long,3,70,1740787200,105,80,1740873600,101,-12,1,2,0.2,-15.2,-0.00152,10,stop\n";

const PROVENANCE: &str = r#"{"portfolio":{"execution_timeframe":"1d"}}"#;

fn equity_csv() -> String {
    let mut text = String::from("date,cash,position_value,equity,peak_equity,drawdown\n");
    let mut peak = 10_000.0_f64;
    for day in 0..40 {
        let equity = 10_000.0 + f64::from(day) * 30.0 - if day == 20 { 900.0 } else { 0.0 };
        peak = peak.max(equity);
        let drawdown = (peak - equity) / peak;
        text.push_str(&format!(
            "{},{:.2},{:.2},{:.2},{:.2},{:.6}\n",
            1_735_689_600 + i64::from(day) * 2_592_000,
            equity,
            0.0,
            equity,
            peak,
            drawdown
        ));
    }
    text
}

fn readings_csv() -> String {
    let mut text = String::from("timeframe_secs,timestamp,close\n");
    for day in 0..40 {
        text.push_str(&format!(
            "86400,{},{:.2}\n",
            1_735_689_600 + i64::from(day) * 86_400,
            100.0 + f64::from(day) * 0.25
        ));
    }
    text
}

async fn finished_with(
    runs: &MemoryRuns,
    objects: &common::MemoryObjects,
    files: &[(&str, &[u8])],
) -> (String, Digest) {
    let submitted = runs
        .submit(
            common::profile("default"),
            NewRun {
                run_id: quantrule_evidence_service::runs::derive(
                    &Digest::sha256(b"analysis-data"),
                    &Digest::sha256(b"analysis-config"),
                    "model:price-core@2026-12-12",
                    &Digest::sha256(b"analysis-image"),
                ),
                config_id: "cfg_analysis".to_owned(),
                data_version: Digest::sha256(b"analysis-data"),
                config_hash: Digest::sha256(b"analysis-config"),
                model_version: "model:price-core@2026-12-12".to_owned(),
                image_digest: Digest::sha256(b"analysis-image"),
                model_artifact_id: None,
                lineage: Vec::new(),
                owner: "default".to_owned(),
                submitted_at: "2026-11-30T00:00:00Z".to_owned(),
            },
        )
        .await
        .expect("submit");
    let id = submitted.record().run_id.to_string();
    let claimed = runs
        .claim(id.clone(), "analysis-worker".to_owned(), None)
        .await
        .expect("claim");
    let ClaimOutcome::Claimed(record) = claimed else {
        panic!("the run was not claimable");
    };
    let term = record.lease_term;
    let mut artifacts = Vec::new();
    for (name, body) in files {
        let artifact = quantrule_api::ArtifactRef {
            name: (*name).to_owned(),
            bytes: body.len() as u64,
            sha256: Digest::sha256(body),
        };
        objects
            .store(&RunManifest::blob_key(&artifact.sha256), body.to_vec())
            .await
            .expect("store the artifact");
        artifacts.push(artifact);
    }
    let digest = Digest::sha256(b"analysis-canonical");
    let leader_term = runs
        .leader_lease()
        .acquire("analysis-leader".to_owned())
        .await
        .expect("leader lease")
        .expect("this process is the leader");
    runs.computed(
        id.clone(),
        term,
        digest.clone(),
        artifacts.clone(),
        Vec::new(),
    )
    .await
    .expect("computed");
    runs.complete(
        id.clone(),
        term,
        leader_term,
        digest.clone(),
        artifacts,
        Vec::new(),
    )
    .await
    .expect("complete");
    runs.leader_lease()
        .release("analysis-leader".to_owned(), leader_term)
        .await
        .expect("release the leader lease");
    (id, digest)
}

async fn get(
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
async fn the_analysis_route_publishes_the_derived_metrics() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let trades = TRADES.as_bytes().to_vec();
    let equity = equity_csv();
    let readings = readings_csv();
    let (id, digest) = finished_with(
        &runs,
        &objects,
        &[
            ("portfolio/metrics.json", METRICS.as_bytes()),
            ("portfolio/trades.csv", &trades),
            ("portfolio/equity.csv", equity.as_bytes()),
            ("portfolio/provenance.json", PROVENANCE.as_bytes()),
            ("model/readings.csv", readings.as_bytes()),
        ],
    )
    .await;
    let state = state_with(runs, objects);

    let response = get(state.clone(), &format!("/runs/{id}/analysis")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let analysis: RunAnalysis =
        serde_json::from_slice(&body_bytes(response).await).expect("analysis");
    assert!(analysis.available);
    assert_eq!(analysis.source_digest, Some(digest));
    assert!(!analysis.sources.is_empty());
    let metric = |name: &str| analysis.metrics.iter().find(|metric| metric.id == name);
    assert!(metric("total_return").is_some_and(|metric| metric.value.is_some()));
    assert!(metric("max_drawdown_duration_bars").is_some_and(|metric| metric.value == Some(22.0)));
    assert!(metric("weekly_return_mean").is_some());
    assert!(
        analysis
            .metrics
            .iter()
            .all(|metric| metric.value.is_none_or(f64::is_finite))
    );

    assert_eq!(analysis.metrics.len(), 131);
    for id in [
        "liquidity_regime",
        "timeframe_consistency",
        "asset_consistency",
        "trade_return_p05",
        "trade_return_p50",
        "trade_return_p95",
    ] {
        assert!(metric(id).is_some(), "the analysis is missing {id}");
    }

    // The read model is byte-deterministic: two reads of the same run return
    // the same JSON bytes, so a client can compare and cache it.
    let first = body_bytes(get(state.clone(), &format!("/runs/{id}/analysis")).await).await;
    let second = body_bytes(get(state, &format!("/runs/{id}/analysis")).await).await;
    assert_eq!(first, second, "the analysis JSON is not byte-identical");
}

#[tokio::test]
async fn every_manifest_chart_has_an_svg_and_the_zip_contains_it() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let trades = TRADES.as_bytes().to_vec();
    let equity = equity_csv();
    let readings = readings_csv();
    let (id, _) = finished_with(
        &runs,
        &objects,
        &[
            ("portfolio/metrics.json", METRICS.as_bytes()),
            ("portfolio/trades.csv", &trades),
            ("portfolio/equity.csv", equity.as_bytes()),
            ("portfolio/provenance.json", PROVENANCE.as_bytes()),
            ("model/readings.csv", readings.as_bytes()),
        ],
    )
    .await;
    let state = state_with(runs, objects);

    let response = get(state.clone(), &format!("/runs/{id}/charts")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let manifest: RunChartManifest =
        serde_json::from_slice(&body_bytes(response).await).expect("manifest");
    assert!(manifest.available);
    assert_eq!(manifest.charts.len(), 15);
    assert!(manifest.charts.iter().all(|chart| chart.available));

    for chart in &manifest.charts {
        let response = get(
            state.clone(),
            &format!("/runs/{id}/charts/{}.svg", chart.id),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK, "chart {}", chart.id);
        assert_eq!(
            response
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok()),
            Some("image/svg+xml; charset=utf-8")
        );
        let body = body_bytes(response).await;
        let text = String::from_utf8(body).expect("the SVG is UTF-8");
        assert!(text.starts_with("<svg"), "chart {} is not an SVG", chart.id);
        assert!(text.contains("</svg>"), "chart {} is not closed", chart.id);
    }

    let response = get(state.clone(), &format!("/runs/{id}/charts/not_a_chart")).await;
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body = String::from_utf8(body_bytes(response).await).expect("utf8");
    assert!(body.contains("chart.not_found"), "{body}");

    let equity =
        body_bytes(get(state.clone(), &format!("/runs/{id}/charts/equity.svg")).await).await;
    let equity_text = String::from_utf8(equity).expect("the equity SVG is UTF-8");
    assert!(equity_text.contains(">Equity<"), "{equity_text}");
    assert!(equity_text.contains(">Peak<"), "{equity_text}");
    assert!(equity_text.contains(">Benchmark<"), "{equity_text}");
    assert_eq!(
        equity_text.matches("<path").count(),
        3,
        "the equity chart has three series"
    );

    let benchmark =
        body_bytes(get(state.clone(), &format!("/runs/{id}/charts/benchmark.svg")).await).await;
    let benchmark_text = String::from_utf8(benchmark).expect("the benchmark SVG is UTF-8");
    assert!(benchmark_text.contains(">Strategy<"), "{benchmark_text}");
    assert!(
        benchmark_text.contains(">Buy and hold<"),
        "{benchmark_text}"
    );
    assert_eq!(
        benchmark_text.matches("<path").count(),
        2,
        "the benchmark chart compares two series"
    );

    let response = get(state.clone(), &format!("/runs/{id}/charts.zip")).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("application/zip")
    );
    let body = body_bytes(response).await;
    assert!(body.starts_with(b"PK\x03\x04"));
    let again = body_bytes(get(state.clone(), &format!("/runs/{id}/charts.zip")).await).await;
    assert_eq!(body, again, "the chart ZIP is not byte-identical");
    let readme = String::from_utf8_lossy(&body);
    assert!(readme.contains("- equity (returns)"), "{readme}");
    for name in ["manifest.json", "README.txt"] {
        assert!(
            body.windows(name.len())
                .any(|window| window == name.as_bytes()),
            "the ZIP is missing {name}"
        );
    }
    for chart in &manifest.charts {
        let name = format!("{}.svg", chart.id);
        assert!(
            body.windows(name.len())
                .any(|window| window == name.as_bytes()),
            "the ZIP is missing {name}"
        );
    }
}

#[tokio::test]
async fn the_analysis_and_canonical_charts_stay_within_the_release_budget() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let trades = TRADES.as_bytes().to_vec();
    let equity = equity_csv();
    let readings = readings_csv();
    let (id, _) = finished_with(
        &runs,
        &objects,
        &[
            ("portfolio/metrics.json", METRICS.as_bytes()),
            ("portfolio/trades.csv", &trades),
            ("portfolio/equity.csv", equity.as_bytes()),
            ("portfolio/provenance.json", PROVENANCE.as_bytes()),
            ("model/readings.csv", readings.as_bytes()),
        ],
    )
    .await;
    let state = state_with(runs, objects);

    let started = std::time::Instant::now();
    let response = get(state.clone(), &format!("/runs/{id}/analysis")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let _ = body_bytes(response).await;
    let analysis_ms = started.elapsed().as_millis();
    assert!(analysis_ms < 2_000, "the analysis took {analysis_ms} ms");
    eprintln!("analysis: {analysis_ms} ms");

    let started = std::time::Instant::now();
    let response = get(state.clone(), &format!("/runs/{id}/charts/equity.svg")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let _ = body_bytes(response).await;
    let svg_ms = started.elapsed().as_millis();
    assert!(svg_ms < 1_000, "the SVG took {svg_ms} ms");
    eprintln!("svg: {svg_ms} ms");

    let started = std::time::Instant::now();
    let response = get(state, &format!("/runs/{id}/charts.zip")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let _ = body_bytes(response).await;
    let zip_ms = started.elapsed().as_millis();
    assert!(zip_ms < 5_000, "the ZIP took {zip_ms} ms");
    eprintln!("zip: {zip_ms} ms");
}

#[tokio::test]
async fn another_profile_cannot_read_the_analysis() {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _) = finished_with(
        &runs,
        &objects,
        &[("portfolio/metrics.json", METRICS.as_bytes())],
    )
    .await;
    let state = state_with(runs, objects);
    let response = router(state)
        .oneshot(
            Request::get(format!("/runs/{id}/analysis"))
                .header(PROFILE_HEADER, "other")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
