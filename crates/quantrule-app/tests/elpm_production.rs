//! Production ELPM integration: v5 config, scoped run, artifact, provenance,
//! cache key, flat report variant, and strategy exclusion.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use quantrule_api::Digest;
use quantrule_app::artifact::model_bundle::model_bundle_from;
use quantrule_app::artifact::render_report;
use quantrule_app::config::RunConfig;
use quantrule_app::pipeline;
use quantrule_data::Timeframe;
use quantrule_model::input::{ElpmSettings, MarketStateConfig};
use quantrule_model::report::FlatReport;
use quantrule_model::run::ModelRun;
use quantrule_model::scope::ComputeScope;
use serde_json::{Value, json};

static NEXT: AtomicU64 = AtomicU64::new(1);

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(label: &str, model_id: &str, version: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "quantrule-elpm-production-{}-{label}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).expect("fixture directory");
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../quantrule-data-service/tests/fixtures/config/valid-v4");
        for name in [
            "run.json",
            "data.json",
            "model.json",
            "execution.json",
            "portfolio.json",
            "strategy.json",
        ] {
            fs::copy(source.join(name), root.join(name)).expect("copy fixture");
        }
        let run_path = root.join("run.json");
        let mut run: Value =
            serde_json::from_str(&fs::read_to_string(&run_path).expect("run fixture"))
                .expect("run JSON");
        run["model_id"] = json!(model_id);
        run["output_root"] = json!("out");
        fs::write(
            &run_path,
            serde_json::to_vec_pretty(&run).expect("run JSON"),
        )
        .expect("write run");
        let data_path = root.join("data.json");
        let mut data: Value =
            serde_json::from_str(&fs::read_to_string(&data_path).expect("data fixture"))
                .expect("data JSON");
        data["source"]["path"] = json!("candles.csv");
        fs::write(
            &data_path,
            serde_json::to_vec_pretty(&data).expect("data JSON"),
        )
        .expect("write data");
        let model_path = root.join("model.json");
        let mut model: Value =
            serde_json::from_str(&fs::read_to_string(&model_path).expect("model fixture"))
                .expect("model JSON");
        model["schema"] = json!(format!("quantrule.model/{version}"));
        if version == "v5" {
            model["elpm"] = json!({
                "grid": {"k_min": -20, "k_max": 20, "anchor": 100.0, "multiplier": 1.0025},
                "price_scale": 10000,
                "mass_scale": 100,
                "lookback": {"1m": 3, "5m": 3, "15m": 3, "1h": 3, "4h": 3}
            });
        }
        fs::write(
            &model_path,
            serde_json::to_vec_pretty(&model).expect("model JSON"),
        )
        .expect("write model");
        let mut csv = String::from("Date,Open,High,Low,Close,Volume\n");
        for offset in 0..300_u32 {
            let hour = offset / 60;
            let minute = offset % 60;
            let open = 100.0 + (offset as f64 * 0.37).sin() * 0.75;
            csv.push_str(&format!(
                "2024-01-01 {hour:02}:{minute:02}:00+00:00,{open},{},{},{},5\n",
                open + 0.3,
                open - 0.3,
                open + 0.05
            ));
        }
        fs::write(root.join("candles.csv"), csv).expect("write candles");
        Self { root }
    }

    fn load(&self) -> Result<RunConfig, quantrule_app::config::ConfigError> {
        RunConfig::load(&self.root.join("run.json"))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn bundle_files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(root)
        .expect("bundle")
        .filter_map(Result::ok)
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                fs::read(entry.path()).expect("artifact"),
            )
        })
        .collect()
}

#[test]
fn selecting_liquidity_without_elpm_is_valid_and_publishes_null_elpm_outputs() {
    let fixture = Fixture::new("missing-elpm", "model:liquidity@2026-12-31", "v4");
    let config = fixture
        .load()
        .expect("liquidity without ELPM remains valid");
    assert!(config.model.elpm().is_none());
    let run = pipeline::run_model(&config).expect("liquidity model run");
    let timeframe = run.timeframe(300).expect("5m");
    assert!(timeframe.elpm_outputs().is_none());
    assert!(timeframe.anchored_price_activity().is_none());
    assert_eq!(
        timeframe.reading_column("liquidation_pressure_imbalance", 100),
        None
    );
    let out = fixture.root.join("out-no-elpm");
    let bundle = model_bundle_from(&config, &out, &run).expect("liquidity bundle");
    let files = bundle_files(&bundle.path);
    assert_eq!(files["distribution.ndjson"], b"");
    let readings = std::str::from_utf8(&files["readings.csv"]).expect("utf8");
    assert!(readings.contains("liquidation_pressure_imbalance"));
    let header: Vec<&str> = readings
        .lines()
        .next()
        .expect("header")
        .split(',')
        .collect();
    let index = header
        .iter()
        .position(|column| *column == "liquidation_pressure_imbalance")
        .expect("scalar column");
    assert!(
        readings
            .lines()
            .skip(1)
            .all(|line| line.split(',').nth(index).is_some_and(str::is_empty))
    );
}

#[test]
fn retired_liquidation_pressure_model_line_is_rejected() {
    let fixture = Fixture::new(
        "retired-line",
        "model:liquidation-pressure@2026-12-20",
        "v5",
    );
    let error = fixture.load().expect_err("retired line must fail");
    let text = error.to_string();
    assert!(text.contains("liquidation-pressure"), "{text}");
    assert!(text.contains("liquidity"), "{text}");
}

#[test]
fn v4_config_remains_readable_and_disables_elpm() {
    let fixture = Fixture::new("v4", "model:trend@2026-12-17", "v4");
    let config = fixture.load().expect("v4 config");
    assert!(config.model.elpm().is_none());
    let run = pipeline::run_model(&config).expect("v4 model run");
    let timeframe = run.timeframe(300).expect("5m");
    assert!(timeframe.elpm_outputs().is_none());
    assert!(timeframe.anchored_price_activity().is_none());
}

#[test]
fn liquidity_bundle_shape_provenance_determinism_and_cache_key() {
    let fixture = Fixture::new("v5", "model:liquidity@2026-12-31", "v5");
    let config = fixture.load().expect("v5 config");
    let elpm = config.model.elpm().expect("ELPM config");
    assert_eq!(elpm.lookback(60), Some(3));
    let model_run = pipeline::run_model(&config).expect("ELPM model run");
    let first = model_bundle_from(&config, &fixture.root.join("out-first"), &model_run)
        .expect("first bundle");
    let second = model_bundle_from(&config, &fixture.root.join("out-second"), &model_run)
        .expect("second bundle");
    let first_files = bundle_files(&first.path);
    let second_files = bundle_files(&second.path);
    assert_eq!(first_files, second_files);
    assert_eq!(
        first_files.keys().cloned().collect::<Vec<_>>(),
        vec![
            "distribution.ndjson".to_owned(),
            "events.csv".to_owned(),
            "provenance.json".to_owned(),
            "readings.csv".to_owned()
        ]
    );
    let readings = std::str::from_utf8(&first_files["readings.csv"]).expect("utf8");
    let header: Vec<&str> = readings
        .lines()
        .next()
        .expect("header")
        .split(',')
        .collect();
    assert_eq!(
        header.len(),
        quantrule_model::portfolio::artifact_reading_columns("liquidity")
            .expect("liquidity columns")
            .len()
    );
    assert_eq!(
        header
            .iter()
            .filter(|column| column.ends_with("_mass"))
            .count(),
        80
    );
    assert_eq!(header[0], "timeframe_secs");
    assert!(header.contains(&"long_5x_band_a_mass"));
    assert!(header.contains(&"short_100x_out_of_range_mass"));
    assert!(header.contains(&"liquidation_pressure_imbalance"));
    assert!(header.contains(&"liquidation_pressure_abs_imbalance"));
    assert!(header.contains(&"price_impact_proxy"));
    assert!(header.contains(&"available_at"));
    let distribution = std::str::from_utf8(&first_files["distribution.ndjson"]).expect("utf8");
    assert!(!distribution.is_empty());
    let mut keys = Vec::new();
    for line in distribution.lines() {
        let value: Value = serde_json::from_str(line).expect("NDJSON record");
        let timeframe_secs = value["timeframe_secs"].as_u64().expect("timeframe");
        assert!([60, 300, 900, 3600].contains(&timeframe_secs));
        assert!(
            value["pressure_mass_units"]
                .as_str()
                .and_then(|mass| mass.parse::<u128>().ok())
                .is_some_and(|mass| mass > 0)
        );
        let side = value["side"].as_str().expect("side").to_owned();
        let scenario = value["leverage_scenario_id"]
            .as_str()
            .expect("scenario")
            .to_owned();
        let scenario_index = match scenario.as_str() {
            "5x" => 0_u8,
            "10x" => 1,
            "20x" => 2,
            "50x" => 3,
            "100x" => 4,
            other => panic!("unknown scenario {other}"),
        };
        let side_index = match side.as_str() {
            "long" => 0_u8,
            "short" => 1,
            other => panic!("unknown side {other}"),
        };
        keys.push((
            timeframe_secs,
            value["bar_index"].as_u64().expect("bar"),
            side_index,
            scenario_index,
            value["price_bin_index"].as_i64().expect("bin"),
        ));
    }
    let mut sorted = keys.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted, keys, "distribution must be canonical and unique");

    let provenance: Value =
        serde_json::from_slice(&first_files["provenance.json"]).expect("provenance");
    assert_eq!(
        provenance["config"]["elpm"]["schema"],
        "quantrule.elpm-config/v1"
    );
    assert_eq!(
        provenance["config"]["elpm"]["artifact_schema"],
        "quantrule.elpm-artifact/v1"
    );
    assert_eq!(
        provenance["config"]["elpm"]["distribution_schema"],
        "quantrule.elpm-distribution/v1"
    );
    assert_eq!(provenance["config"]["elpm"]["price_scale"], 10_000);
    assert_eq!(provenance["config"]["elpm"]["mass_scale"], 100);
    assert_eq!(provenance["config"]["elpm"]["lookback"]["5m"], 3);
    assert!(
        provenance["config"]["elpm"]["grid"]["hash"]
            .as_str()
            .is_some_and(|hash| hash.starts_with("sha256:"))
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["computation_identity"]["output_schema"],
        "quantrule.elpm-artifact/v1"
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["model_line"],
        "liquidity"
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["indicator_bindings"],
        json!(quantrule_model::portfolio::indicators_for_model(
            "liquidity"
        ))
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["owned_events"],
        json!(quantrule_model::portfolio::artifact_event_codes("liquidity").expect("events"))
    );
    let cache_key = provenance["config"]["model_portfolio"]["cache_key"]
        .as_str()
        .expect("cache key")
        .to_owned();

    // Grid, mass-scale, and lookback changes move the cache key without
    // touching unrelated model lines.
    let mut changed = config.clone();
    changed.model.set_elpm(Some(
        ElpmSettings::new(
            -20,
            20,
            100.0,
            1.0025,
            10_000,
            200,
            [3; Timeframe::ALL.len()],
        )
        .expect("changed mass settings"),
    ));
    let changed_run = pipeline::run_model(&changed).expect("changed model run");
    let changed_bundle = model_bundle_from(&changed, &fixture.root.join("out-mass"), &changed_run)
        .expect("changed bundle");
    let changed_files = bundle_files(&changed_bundle.path);
    let changed_provenance: Value =
        serde_json::from_slice(&changed_files["provenance.json"]).expect("changed provenance");
    assert_ne!(
        changed_provenance["config"]["model_portfolio"]["cache_key"],
        cache_key
    );
    let mut changed_grid = config.clone();
    changed_grid.model.set_elpm(Some(
        ElpmSettings::new(
            -21,
            21,
            100.0,
            1.0025,
            10_000,
            100,
            [3; Timeframe::ALL.len()],
        )
        .expect("changed grid settings"),
    ));
    let changed_grid_run = pipeline::run_model(&changed_grid).expect("changed grid run");
    let changed_grid_bundle = model_bundle_from(
        &changed_grid,
        &fixture.root.join("out-grid"),
        &changed_grid_run,
    )
    .expect("changed grid bundle");
    let changed_grid_files = bundle_files(&changed_grid_bundle.path);
    let changed_grid_provenance: Value =
        serde_json::from_slice(&changed_grid_files["provenance.json"])
            .expect("changed grid provenance");
    assert_ne!(
        changed_grid_provenance["config"]["model_portfolio"]["cache_key"],
        cache_key
    );
}

#[test]
fn configured_elpm_without_output_leaves_no_partial_bundle() {
    let fixture = Fixture::new("missing-output", "model:liquidity@2026-12-31", "v5");
    let mut config = fixture.load().expect("v5 config");
    let configured = config.clone();
    config.model.set_elpm(None);
    let model_run = pipeline::run_model(&config).expect("model run without ELPM");
    let out = fixture.root.join("out-missing");
    let error = model_bundle_from(&configured, &out, &model_run)
        .err()
        .expect("configured ELPM with no output must fail");
    assert!(error.to_string().to_lowercase().contains("elpm"), "{error}");
    assert!(!out.join("model").exists());
    assert!(!out.join("model/distribution.ndjson").exists());
}

#[test]
fn elpm_flat_report_variant_carries_summary_and_distribution_reference() {
    let fixture = Fixture::new("flat", "model:liquidity@2026-12-31", "v5");
    let config = fixture.load().expect("v5 config");
    let model_run = pipeline::run_model(&config).expect("model run");
    let report = FlatReport::compute_with_session(&model_run, &[300], &config.data.session);
    let timeframe = &report.timeframes[0];
    let elpm = timeframe.elpm.as_ref().expect("ELPM report variant");
    assert_eq!(elpm.schema, "quantrule.elpm-flat-report/v1");
    assert_eq!(elpm.distribution_reference, "distribution.ndjson");
    assert!(elpm.available);
    assert_eq!(elpm.distribution_coverage_code, Some(2));
    let bytes = render_report::json_bytes(
        &report,
        config.model_id.as_deref(),
        &config.data.data_version,
        None,
        None,
    )
    .expect("report JSON");
    let value: Value = serde_json::from_slice(&bytes).expect("JSON");
    let elpm_json = &value["flat_report"]["timeframes"][0]["elpm"];
    assert_eq!(elpm_json["schema"], "quantrule.elpm-flat-report/v1");
    assert_eq!(elpm_json["distribution_reference"], "distribution.ndjson");
    assert!(elpm_json["readings"].is_array());
    assert!(elpm_json.get("distribution").is_none());

    // Non-ELPM reports keep their exact shape: no elpm key is added.
    let plain_fixture = Fixture::new("plain-flat", "model:trend@2026-12-17", "v4");
    let plain_config = plain_fixture.load().expect("plain config");
    let plain_run = pipeline::run_model(&plain_config).expect("plain run");
    let plain_report =
        FlatReport::compute_with_session(&plain_run, &[300], &plain_config.data.session);
    let plain_bytes = render_report::json_bytes(
        &plain_report,
        plain_config.model_id.as_deref(),
        &plain_config.data.data_version,
        None,
        None,
    )
    .expect("plain JSON");
    let plain_text = String::from_utf8(plain_bytes).expect("utf8");
    assert!(!plain_text.contains("\"elpm\""));
}

#[test]
fn retired_liquidation_pressure_line_is_not_selectable() {
    let strategy = json!({
        "schema": "quantrule.strategy/v12",
        "id": "strategy:elpm-test@2026-12-31",
        "models": ["model:liquidation-pressure@2026-12-20"],
        "model_baselines": {
            "model:liquidation-pressure@2026-12-20": "MODEL-ELPM-TEST-01"
        },
        "engine": "event_composite",
        "execution_timeframe": "1h",
        "context_timeframes": [],
        "entry": [],
        "exit": [],
        "risk": {"stop_atr_multiple": 2.0, "reward_to_risk": 1.5}
    });
    let error = quantrule_app::config::parse_strategy(&strategy, "strategy.json")
        .expect_err("retired line must not be selectable");
    let text = error.to_string();
    assert!(text.contains("$.models"), "{text}");
}

#[test]
fn liquidity_elpm_claims_remain_pending_and_ineligible_for_strategy() {
    let strategy = json!({
        "schema": "quantrule.strategy/v12",
        "id": "strategy:liquidity-pending-test@2026-12-31",
        "models": ["model:liquidity@2026-12-31"],
        "model_baselines": {
            "model:liquidity@2026-12-31": "MODEL-LIQUIDITY-PENDING-01"
        },
        "engine": "event_composite",
        "execution_timeframe": "1h",
        "context_timeframes": [],
        "entry": [{
            "kind": "event",
            "claim_id": "CLM-0466",
            "timeframe": "1h",
            "event_type": 3,
            "subtype": 1,
            "source": 95,
            "event_code": 192,
            "direction": 0
        }],
        "exit": [],
        "risk": {"stop_atr_multiple": 2.0, "reward_to_risk": 1.5}
    });
    let error = quantrule_app::config::parse_strategy(&strategy, "strategy.json")
        .expect_err("pending claim must stay ineligible");
    let text = error.to_string();
    assert!(
        text.contains("ineligible-claim") || text.contains("not_accepted"),
        "{text}"
    );
}

#[test]
fn existing_domain_model_scope_is_unchanged_by_elpm_settings() {
    let fixture = Fixture::new("unchanged", "model:trend@2026-12-17", "v5");
    let config = fixture.load().expect("v5 config with trend");
    let run_with_elpm = pipeline::run_model(&config).expect("trend run");
    let mut plain = config.clone();
    plain.model.set_elpm(None);
    let run_plain = pipeline::run_model(&plain).expect("plain trend run");
    assert_eq!(run_with_elpm, run_plain);
}

#[allow(dead_code)]
fn _scope_compiles(_: ComputeScope, _: MarketStateConfig, _: ModelRun, _: Digest) {}

#[test]
fn elpm_indicator_changes_invalidate_only_the_elpm_line() {
    let affected =
        quantrule_model::portfolio::affected_models_by_indicator_change("anchored_price_activity");
    assert_eq!(affected, vec!["liquidity"]);
    let lines =
        quantrule_app::artifact::model_bundle::invalidated_model_lines("anchored_price_activity");
    assert_eq!(lines, vec!["liquidity"]);
    assert!(!lines.contains(&"trend"));
    let elpm_fp =
        quantrule_model::model_dependency_fingerprint("liquidity").expect("liquidity fingerprint");
    let trend_fp =
        quantrule_model::model_dependency_fingerprint("trend").expect("trend fingerprint");
    assert_ne!(elpm_fp, trend_fp);
}
