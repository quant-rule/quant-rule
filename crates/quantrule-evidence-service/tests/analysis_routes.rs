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
use quantrule_api::{
    Digest, ErrorCode, ErrorEnvelope, PROFILE_HEADER, RunAnalysis, RunChartManifest,
};
use quantrule_evidence_service::leader::LeaderLease;
use quantrule_evidence_service::router;
use quantrule_evidence_service::runs::{ClaimOutcome, MemoryRuns, NewRun, RunStore};
use quantrule_runtime::adapters::{Backend, BoxFuture, ObjectStore, StoreError};
use quantrule_service_api::RunManifest;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use tower::ServiceExt;

use runs_support::{state_with, state_with_objects};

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
const EXECUTION_PROVENANCE: &str = r#"{"execution":{"max_exposure":0.25,"per_trade_risk":0.01}}"#;
const TRADES_NO_RETURN: &str = "trade_id,side,quantity,entry_bar,entry_time,entry_price,exit_bar,exit_time,exit_price,gross_pnl,execution_fees,commission,funding,net_pnl,return_fraction,hold_bars,exit_reason\n1,long,1,1,1735689600,100,2,1735776000,101,1,0,0,0,1,,1,strategy\n";

fn daily_equity_csv(days: i64) -> String {
    let mut text = String::from("date,cash,position_value,equity,peak_equity,drawdown\n");
    for day in 0..days {
        let equity = 10_000.0 + day as f64 * 1_000.0;
        text.push_str(&format!(
            "{},{:.2},0.00,{:.2},{:.2},0.000000\n",
            1_735_689_600 + day * 86_400,
            equity,
            equity,
            equity
        ));
    }
    text
}

fn daily_readings_csv(timestamp_shift: i64) -> String {
    let mut text = String::from("timeframe_secs,timestamp,close\n");
    for day in 0..5 {
        text.push_str(&format!(
            "86400,{},{:.2}\n",
            1_735_689_600 + day * 86_400 + timestamp_shift,
            100.0 + day as f64 * 10.0
        ));
    }
    text
}

fn intraday_readings_csv() -> String {
    let mut text = String::from("timeframe_secs,timestamp,close\n");
    for hour in 0..72 {
        text.push_str(&format!(
            "3600,{},{:.2}\n",
            1_735_689_600 + hour * 3_600,
            100.0 + f64::from(hour) * 0.1
        ));
    }
    text
}

fn path_point_counts(svg: &str) -> Vec<usize> {
    svg.split("<path d=\"")
        .skip(1)
        .filter_map(|chunk| chunk.split('"').next())
        .map(|path| path.chars().filter(|c| *c == 'M' || *c == 'L').count())
        .collect()
}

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
    finished_with_artifacts(runs, artifacts).await
}

async fn finished_with_artifacts(
    runs: &MemoryRuns,
    artifacts: Vec<quantrule_api::ArtifactRef>,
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

async fn run_state(
    files: &[(&str, &[u8])],
) -> (Arc<quantrule_evidence_service::EvidenceState>, String) {
    let runs = MemoryRuns::default();
    let objects = common::MemoryObjects::default();
    let (id, _) = finished_with(&runs, &objects, files).await;
    (state_with(runs, objects), id)
}

async fn analysis_for(files: &[(&str, &[u8])]) -> RunAnalysis {
    let (state, id) = run_state(files).await;
    let response = get(state, &format!("/runs/{id}/analysis")).await;
    assert_eq!(response.status(), StatusCode::OK);
    serde_json::from_slice(&body_bytes(response).await).expect("analysis")
}

fn metric_value(analysis: &RunAnalysis, id: &str) -> Option<f64> {
    analysis
        .metrics
        .iter()
        .find(|metric| metric.id == id)
        .and_then(|metric| metric.value)
}

#[tokio::test]
async fn an_oversized_inline_artifact_is_refused_without_reading_the_blob() {
    let runs = MemoryRuns::default();
    let oversized = 128_u64 * 1024 * 1024 + 1;
    let (id, _) = finished_with_artifacts(
        &runs,
        vec![
            quantrule_api::ArtifactRef {
                name: "portfolio/metrics.json".to_owned(),
                bytes: oversized,
                sha256: Digest::sha256(b"unread-metrics"),
            },
            quantrule_api::ArtifactRef {
                name: "portfolio/trades.csv".to_owned(),
                bytes: oversized,
                sha256: Digest::sha256(b"unread-trades"),
            },
        ],
    )
    .await;
    let state = state_with(runs, common::MemoryObjects::default());
    let analysis_path = format!("/runs/{id}/analysis");
    let charts_path = format!("/runs/{id}/charts");
    let (analysis, charts) = tokio::join!(
        get(Arc::clone(&state), &analysis_path),
        get(Arc::clone(&state), &charts_path)
    );
    for (route, response) in [("analysis", analysis), ("charts", charts)] {
        assert_eq!(
            response.status(),
            StatusCode::BAD_REQUEST,
            "{route}: the oversized artifact is refused"
        );
        let envelope: ErrorEnvelope =
            serde_json::from_slice(&body_bytes(response).await).expect("error envelope");
        assert_eq!(envelope.error.code, ErrorCode::RunInvalid, "{route}");
        assert!(
            envelope
                .error
                .message
                .contains("exceeds the inline analysis limit"),
            "{route}: {}",
            envelope.error.message
        );
    }
}

fn generate_large_readings(path: Option<&Path>) -> std::io::Result<(u64, Digest)> {
    let mut file = match path {
        Some(path) => Some(std::fs::File::create(path)?),
        None => None,
    };
    let mut hasher = quantrule_api::Sha256::new();
    let mut length = 0_u64;
    let padding = "x".repeat(128 * 1024);
    let mut emit = |bytes: &[u8]| -> std::io::Result<()> {
        hasher.update(bytes);
        length = length.saturating_add(bytes.len() as u64);
        if let Some(file) = file.as_mut() {
            file.write_all(bytes)?;
        }
        Ok(())
    };
    emit(b"timeframe_secs,timestamp,close,padding\n")?;
    emit(b"86400,1735689600,100.00\n")?;
    for _ in 0..1030 {
        emit(b"60,0,0,")?;
        emit(padding.as_bytes())?;
        emit(b"\n")?;
    }
    drop(emit);
    Ok((length, Digest::from_sha256(hasher.finish())))
}

struct StreamingReadingsStore {
    inner: common::MemoryObjects,
    key: String,
    bytes: u64,
    digest: Digest,
}

impl ObjectStore for StreamingReadingsStore {
    fn backend(&self) -> Backend {
        Backend::Filesystem
    }

    fn put(&self, key: &str, bytes: Vec<u8>) -> BoxFuture<Result<(), StoreError>> {
        self.inner.put(key, bytes)
    }

    fn get(&self, key: &str) -> BoxFuture<Result<Vec<u8>, StoreError>> {
        if key == self.key {
            panic!("the streaming chart/analysis path must not buffer the readings artifact");
        }
        self.inner.get(key)
    }

    fn hash(&self, key: &str) -> BoxFuture<Result<(u64, Digest), StoreError>> {
        if key == self.key {
            let bytes = self.bytes;
            let digest = self.digest.clone();
            return Box::pin(async move { Ok((bytes, digest)) });
        }
        self.inner.hash(key)
    }

    fn get_file(&self, key: &str, path: &Path) -> BoxFuture<Result<(u64, Digest), StoreError>> {
        if key == self.key {
            let path = path.to_owned();
            return Box::pin(async move {
                generate_large_readings(Some(&path)).map_err(|error| StoreError(error.to_string()))
            });
        }
        self.inner.get_file(key, path)
    }

    fn exists(&self, key: &str) -> BoxFuture<Result<bool, StoreError>> {
        if key == self.key {
            return Box::pin(async { Ok(true) });
        }
        self.inner.exists(key)
    }

    fn delete(&self, key: &str) -> BoxFuture<Result<(), StoreError>> {
        self.inner.delete(key)
    }
}

#[tokio::test]
async fn a_readings_artifact_above_the_inline_cap_is_streamed_for_analysis_and_charts() {
    let runs = MemoryRuns::default();
    let small_objects = common::MemoryObjects::default();
    let equity = equity_csv();
    let mut artifacts = Vec::new();
    for (name, body) in [
        ("portfolio/metrics.json", METRICS.as_bytes().to_vec()),
        ("portfolio/trades.csv", TRADES.as_bytes().to_vec()),
        ("portfolio/equity.csv", equity.into_bytes()),
        ("portfolio/provenance.json", PROVENANCE.as_bytes().to_vec()),
    ] {
        let digest = Digest::sha256(&body);
        small_objects
            .store(&RunManifest::blob_key(&digest), body.clone())
            .await
            .expect("store the small artifact");
        artifacts.push(quantrule_api::ArtifactRef {
            name: name.to_owned(),
            bytes: body.len() as u64,
            sha256: digest,
        });
    }
    let (readings_bytes, readings_digest) =
        generate_large_readings(None).expect("the large fixture generation");
    assert!(
        readings_bytes > 128 * 1024 * 1024,
        "the fixture must exceed the inline cap"
    );
    let readings_key = RunManifest::blob_key(&readings_digest);
    artifacts.push(quantrule_api::ArtifactRef {
        name: "model/readings.csv".to_owned(),
        bytes: readings_bytes,
        sha256: readings_digest.clone(),
    });
    let (id, _) = finished_with_artifacts(&runs, artifacts).await;
    let objects = Arc::new(StreamingReadingsStore {
        inner: small_objects,
        key: readings_key,
        bytes: readings_bytes,
        digest: readings_digest,
    });
    let state = state_with_objects(runs, objects);

    let analysis = get(state.clone(), &format!("/runs/{id}/analysis")).await;
    assert_eq!(analysis.status(), StatusCode::OK);
    let body: RunAnalysis = serde_json::from_slice(&body_bytes(analysis).await).expect("analysis");
    assert!(body.available);
    assert_eq!(body.metrics.len(), 131);

    let charts = get(state, &format!("/runs/{id}/charts")).await;
    assert_eq!(charts.status(), StatusCode::OK);
    let manifest: RunChartManifest =
        serde_json::from_slice(&body_bytes(charts).await).expect("chart manifest");
    assert!(manifest.available);
}

#[tokio::test]
async fn close_convention_analysis_matches_open_convention() {
    let equity = daily_equity_csv(5);
    let open_readings = daily_readings_csv(0);
    let close_readings = daily_readings_csv(86_400);
    let open_provenance = br#"{"timestamp_convention":"open"}"#;
    let close_provenance = br#"{"timestamp_convention":"close"}"#;

    let open = analysis_for(&[
        ("portfolio/metrics.json", METRICS.as_bytes()),
        ("portfolio/equity.csv", equity.as_bytes()),
        ("portfolio/provenance.json", PROVENANCE.as_bytes()),
        ("model/readings.csv", open_readings.as_bytes()),
        ("model/provenance.json", open_provenance),
    ])
    .await;
    let close = analysis_for(&[
        ("portfolio/metrics.json", METRICS.as_bytes()),
        ("portfolio/equity.csv", equity.as_bytes()),
        ("portfolio/provenance.json", PROVENANCE.as_bytes()),
        ("model/readings.csv", close_readings.as_bytes()),
        ("model/provenance.json", close_provenance),
    ])
    .await;

    let benchmark = metric_value(&open, "benchmark_return").expect("open benchmark_return");
    assert!((benchmark - 0.4).abs() < 1e-12, "{benchmark}");
    let close_benchmark = metric_value(&close, "benchmark_return").expect("close benchmark_return");
    assert!((close_benchmark - 0.4).abs() < 1e-12, "{close_benchmark}");
    let correlation = metric_value(&open, "correlation").expect("open correlation");
    assert!((correlation - 1.0).abs() < 1e-9, "{correlation}");
    let close_correlation = metric_value(&close, "correlation").expect("close correlation");
    assert!(
        (close_correlation - 1.0).abs() < 1e-9,
        "{close_correlation}"
    );
    assert_eq!(open.metrics, close.metrics);
    assert_eq!(open.regimes, close.regimes);
}

#[tokio::test]
async fn execution_provenance_publishes_configured_risk_limits() {
    let equity = daily_equity_csv(5);
    let readings = daily_readings_csv(0);
    let without = analysis_for(&[
        ("portfolio/metrics.json", METRICS.as_bytes()),
        ("portfolio/equity.csv", equity.as_bytes()),
        ("portfolio/provenance.json", PROVENANCE.as_bytes()),
        ("model/readings.csv", readings.as_bytes()),
    ])
    .await;
    let with = analysis_for(&[
        ("portfolio/metrics.json", METRICS.as_bytes()),
        ("portfolio/equity.csv", equity.as_bytes()),
        ("portfolio/provenance.json", PROVENANCE.as_bytes()),
        ("execution/provenance.json", EXECUTION_PROVENANCE.as_bytes()),
        ("model/readings.csv", readings.as_bytes()),
    ])
    .await;

    for id in ["configured_risk_per_trade", "configured_max_exposure"] {
        let missing = without
            .metrics
            .iter()
            .find(|metric| metric.id == id)
            .expect("metric");
        assert_eq!(missing.status, "unavailable");
        assert_eq!(missing.reason.as_deref(), Some("not_published"));
    }
    let risk = with
        .metrics
        .iter()
        .find(|metric| metric.id == "configured_risk_per_trade")
        .expect("risk metric");
    assert_eq!(risk.status, "available");
    assert_eq!(risk.value, Some(0.01));
    let exposure = with
        .metrics
        .iter()
        .find(|metric| metric.id == "configured_max_exposure")
        .expect("exposure metric");
    assert_eq!(exposure.status, "available");
    assert_eq!(exposure.value, Some(0.25));
}

#[tokio::test]
async fn chart_manifest_matches_renderer_for_single_period_and_missing_returns() {
    let equity = format!(
        "date,cash,position_value,equity,peak_equity,drawdown\n{},{},{},{},{},{}\n",
        1_735_689_600_i64, 10_000.0, 0.0, 10_000.0, 10_000.0, 0.0
    );
    let readings = "timeframe_secs,timestamp,close\n";
    let (state, id) = run_state(&[
        ("portfolio/metrics.json", METRICS.as_bytes()),
        ("portfolio/trades.csv", TRADES_NO_RETURN.as_bytes()),
        ("portfolio/equity.csv", equity.as_bytes()),
        ("portfolio/provenance.json", PROVENANCE.as_bytes()),
        ("model/readings.csv", readings.as_bytes()),
    ])
    .await;

    let response = get(state.clone(), &format!("/runs/{id}/charts")).await;
    assert_eq!(response.status(), StatusCode::OK);
    let manifest: RunChartManifest =
        serde_json::from_slice(&body_bytes(response).await).expect("manifest");
    let chart = |id: &str| {
        manifest
            .charts
            .iter()
            .find(|chart| chart.id == id)
            .expect("chart")
    };
    assert!(!chart("monthly_returns").available);
    assert_eq!(
        chart("monthly_returns").reason.as_deref(),
        Some("no_monthly_returns")
    );
    assert!(!chart("yearly_returns").available);
    assert_eq!(
        chart("yearly_returns").reason.as_deref(),
        Some("no_yearly_returns")
    );
    assert!(!chart("benchmark").available);
    assert_eq!(
        chart("benchmark").reason.as_deref(),
        Some("benchmark_not_published")
    );
    assert!(!chart("regime_performance").available);
    assert_eq!(
        chart("regime_performance").reason.as_deref(),
        Some("benchmark_not_published")
    );
    assert!(!chart("trade_return").available);
    assert!(!chart("monte_carlo").available);
    assert!(chart("equity").available);
    assert!(chart("exposure").available);
    assert!(chart("trade_pnl").available);
    assert!(chart("cost_breakdown").available);

    for chart in &manifest.charts {
        let response = get(
            state.clone(),
            &format!("/runs/{id}/charts/{}.svg", chart.id),
        )
        .await;
        if chart.available {
            assert_eq!(
                response.status(),
                StatusCode::OK,
                "available chart {} failed",
                chart.id
            );
            let _ = body_bytes(response).await;
        } else {
            assert_ne!(
                response.status(),
                StatusCode::OK,
                "unavailable chart {} still rendered",
                chart.id
            );
        }
    }
}

#[tokio::test]
async fn monthly_and_yearly_chart_labels_match_their_periods() {
    let equity = "date,cash,position_value,equity,peak_equity,drawdown\n\
        1735603200,10000.00,0.00,10000.00,10000.00,0.000000\n\
        1738281600,11000.00,0.00,11000.00,11000.00,0.000000\n\
        1740700800,12100.00,0.00,12100.00,12100.00,0.000000\n";
    let readings = "timeframe_secs,timestamp,close\n";
    let (state, id) = run_state(&[
        ("portfolio/metrics.json", METRICS.as_bytes()),
        ("portfolio/equity.csv", equity.as_bytes()),
        ("portfolio/provenance.json", PROVENANCE.as_bytes()),
        ("model/readings.csv", readings.as_bytes()),
    ])
    .await;

    let monthly = body_bytes(
        get(
            state.clone(),
            &format!("/runs/{id}/charts/monthly_returns.svg"),
        )
        .await,
    )
    .await;
    let monthly = String::from_utf8(monthly).expect("monthly SVG");
    assert_eq!(monthly.matches("<svg").count(), 1);
    assert!(monthly.contains(">2025-01<"), "{monthly}");
    assert!(monthly.contains(">2025-02<"), "{monthly}");
    assert!(!monthly.contains(">2024-12<"), "{monthly}");

    let yearly =
        body_bytes(get(state, &format!("/runs/{id}/charts/yearly_returns.svg")).await).await;
    let yearly = String::from_utf8(yearly).expect("yearly SVG");
    assert_eq!(yearly.matches("<svg").count(), 1);
    assert!(yearly.contains(">2025<"), "{yearly}");
    assert!(!yearly.contains(">2024<"), "{yearly}");
}

#[tokio::test]
async fn intraday_candles_align_to_the_daily_equity_chart_grid() {
    let equity = daily_equity_csv(3);
    let readings = intraday_readings_csv();
    let provenance = r#"{"portfolio":{"execution_timeframe":"1h"}}"#;
    let (state, id) = run_state(&[
        ("portfolio/metrics.json", METRICS.as_bytes()),
        ("portfolio/equity.csv", equity.as_bytes()),
        ("portfolio/provenance.json", provenance.as_bytes()),
        ("model/readings.csv", readings.as_bytes()),
    ])
    .await;

    let benchmark =
        body_bytes(get(state.clone(), &format!("/runs/{id}/charts/benchmark.svg")).await).await;
    let benchmark = String::from_utf8(benchmark).expect("benchmark SVG");
    let counts = path_point_counts(&benchmark);
    assert_eq!(counts, vec![3, 3], "{benchmark}");

    let equity_chart = body_bytes(get(state, &format!("/runs/{id}/charts/equity.svg")).await).await;
    let equity_chart = String::from_utf8(equity_chart).expect("equity SVG");
    let counts = path_point_counts(&equity_chart);
    assert_eq!(counts, vec![3, 3, 3], "{equity_chart}");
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
