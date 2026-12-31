//! Domain-model artifact tests for the trend/volatility vertical slice.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use quantrule_api::Digest;
use quantrule_model::portfolio;
use quantrule_model::run::ModelRun;
use quantrule_model::scope::ComputeScope;
use serde_json::Value;

use crate::artifact::model_bundle::artifacts::{
    domain_events_csv, domain_readings_csv, filter_csv_columns, filter_events_csv,
};
use crate::artifact::model_bundle::model_bundle_from;
use crate::config::RunConfig;
use crate::pipeline;
use crate::stages::strategy::ModelBundle;

static NEXT: AtomicU64 = AtomicU64::new(1);

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(label: &str, model_id: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "quantrule-domain-model-{}-{label}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).expect("the fixture directory is created");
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
            fs::copy(source.join(name), root.join(name)).expect("the fixture file is copied");
        }
        let run_path = root.join("run.json");
        let mut run: Value = serde_json::from_str(
            &fs::read_to_string(&run_path).expect("the run fixture is readable"),
        )
        .expect("the run fixture is JSON");
        run["model_id"] = serde_json::json!(model_id);
        run["output_root"] = serde_json::json!("out");
        fs::write(
            &run_path,
            serde_json::to_vec_pretty(&run).expect("the run fixture is JSON"),
        )
        .expect("the run fixture is written");

        let data_path = root.join("data.json");
        let mut data: Value = serde_json::from_str(
            &fs::read_to_string(&data_path).expect("the data fixture is readable"),
        )
        .expect("the data fixture is JSON");
        data["source"]["path"] = serde_json::json!("candles.csv");
        fs::write(
            data_path,
            serde_json::to_vec_pretty(&data).expect("the data fixture is JSON"),
        )
        .expect("the data fixture is written");

        let mut csv = String::from("Date,Open,High,Low,Close,Volume\n");
        for offset in 0..300_u32 {
            let hour = offset / 60;
            let minute = offset % 60;
            let open = 100.0 + f64::from(offset) * 0.01;
            csv.push_str(&format!(
                "2024-01-01 {hour:02}:{minute:02}:00+00:00,{open},{},{},{},10\n",
                open + 0.5,
                open - 0.5,
                open + 0.25
            ));
        }
        fs::write(root.join("candles.csv"), csv).expect("the candle fixture is written");
        Self { root }
    }

    fn load(&self) -> RunConfig {
        RunConfig::load(&self.root.join("run.json")).expect("the fixture run is valid")
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn bundle_files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(root)
        .expect("the bundle is readable")
        .filter_map(Result::ok)
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                fs::read(entry.path()).expect("the artifact is readable"),
            )
        })
        .collect()
}

fn build(fixture: &Fixture, label: &str, _line: &str) -> (ModelBundle, BTreeMap<String, Vec<u8>>) {
    let config = fixture.load();
    let model_run = pipeline::run_model(&config).expect("the model runs");
    let bundle = model_bundle_from(&config, &fixture.root.join(label), &model_run)
        .expect("the domain bundle is written");
    let files = bundle_files(&bundle.path);
    let loaded = ModelBundle::load(&bundle.path).expect("the strategy reader loads the artifact");
    (loaded, files)
}
#[test]
fn trend_artifact_contains_only_trend_outputs_and_owned_events() {
    let fixture = Fixture::new("trend", "model:trend@2026-12-17");
    let (loaded, files) = build(&fixture, "out-trend", "trend");
    assert_eq!(
        files.keys().cloned().collect::<Vec<_>>(),
        vec!["events.csv", "provenance.json", "readings.csv"]
    );
    let readings = std::str::from_utf8(&files["readings.csv"]).expect("utf8");
    let header = readings.lines().next().expect("header");
    let columns: Vec<&str> = header.split(',').collect();
    let expected = portfolio::artifact_reading_columns("trend").expect("trend columns");
    assert_eq!(columns.len(), expected.len());
    for column in expected {
        assert!(columns.contains(column), "missing bound column {column}");
    }
    assert!(columns.contains(&"ema_fast"));
    assert!(!columns.contains(&"atr"));
    assert!(!columns.contains(&"rsi"));
    assert!(!columns.contains(&"volatility_asymmetry"));

    let events = std::str::from_utf8(&files["events.csv"]).expect("utf8");
    let owned: Vec<u16> = portfolio::artifact_event_codes("trend").expect("trend events");
    for row in events.lines().skip(1) {
        let fields: Vec<&str> = row.split(',').collect();
        let code: u16 = fields[2].parse().expect("event code");
        assert!(owned.contains(&code), "foreign event {code}");
    }

    let provenance: Value =
        serde_json::from_slice(&files["provenance.json"]).expect("provenance JSON");
    assert_eq!(provenance["model_version"], "model:trend@2026-12-17");
    assert_eq!(
        provenance["config"]["model_portfolio"]["schema"],
        portfolio::MODEL_PORTFOLIO_SCHEMA
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["model_line"],
        "trend"
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["indicator_bindings"],
        serde_json::json!(portfolio::indicators_for_model("trend"))
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["computation_identity"]["schema"],
        "quantrule.computation-identity/v1"
    );
    assert!(
        provenance["config"]["model_portfolio"]["cache_key"]
            .as_str()
            .is_some_and(|value| value.starts_with("sha256:"))
    );
    assert!(provenance["config"]["model_portfolio"]["manifest_hash"].is_string());
    assert_eq!(
        provenance["config"]["model_portfolio"]["canonical_input"]["price_denomination"],
        "quote_currency"
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["canonical_input"]["bar_interval"],
        "per-row timeframe_secs"
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["canonical_input"]["bar_end"],
        "timestamp + timeframe_secs"
    );
    let active = provenance["active_events"]
        .as_array()
        .expect("active event list");
    assert_eq!(active.len(), owned.len());
    let text = String::from_utf8_lossy(&files["provenance.json"]);
    for forbidden in [
        "trust_grade",
        "acceptance_status",
        "predictive_status",
        "probability",
        "confidence",
    ] {
        assert!(
            !text.contains(forbidden),
            "runtime artifact contains {forbidden}"
        );
    }
    assert!(loaded.contains_timeframe(60));
    assert!(loaded.bars(60).is_some_and(|bars| !bars.is_empty()));
}

#[test]
fn volatility_artifact_contains_only_volatility_outputs() {
    let fixture = Fixture::new("volatility", "model:volatility@2026-12-17");
    let (_loaded, files) = build(&fixture, "out-volatility", "volatility");
    let readings = std::str::from_utf8(&files["readings.csv"]).expect("utf8");
    let header = readings.lines().next().expect("header");
    let columns: Vec<&str> = header.split(',').collect();
    assert!(columns.contains(&"atr"));
    assert!(columns.contains(&"volatility_asymmetry"));
    assert!(!columns.contains(&"ema_fast"));
    assert!(!columns.contains(&"rsi"));
    let events = std::str::from_utf8(&files["events.csv"]).expect("utf8");
    let owned: Vec<u16> = portfolio::artifact_event_codes("volatility").expect("events");
    for row in events.lines().skip(1) {
        let fields: Vec<&str> = row.split(',').collect();
        let code: u16 = fields[2].parse().expect("event code");
        assert!(owned.contains(&code), "foreign event {code}");
    }
}

#[test]
fn domain_artifact_bytes_are_deterministic() {
    let fixture = Fixture::new("deterministic", "model:volatility@2026-12-17");
    let first_config = fixture.load();
    let first_run = pipeline::run_model(&first_config).expect("model run");
    let first = model_bundle_from(&first_config, &fixture.root.join("out-first"), &first_run)
        .expect("first bundle");
    let second = model_bundle_from(&first_config, &fixture.root.join("out-second"), &first_run)
        .expect("second bundle");
    let first_files = bundle_files(&first.path);
    let second_files = bundle_files(&second.path);
    assert_eq!(first_files, second_files);
    let digest = |files: &BTreeMap<String, Vec<u8>>| {
        Digest::canonical(
            &files
                .iter()
                .map(|(name, bytes)| (name.clone(), Digest::sha256(bytes)))
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(digest(&first_files), digest(&second_files));
}

#[test]
fn every_executable_domain_artifact_publishes_its_closed_slice() {
    for line in [
        "trend",
        "momentum",
        "volatility",
        "risk",
        "volume",
        "participation",
        "flow",
        "liquidity",
        "price-action",
        "structure",
        "progression",
        "path",
        "session",
        "calendar",
    ] {
        let fixture = Fixture::new(line, &format!("model:{line}@2026-12-17"));
        let (loaded, files) = build(&fixture, "out-domain", line);
        let mut expected_files = vec!["events.csv", "provenance.json", "readings.csv"];
        if line == "liquidity" {
            expected_files.insert(0, "distribution.ndjson");
        }
        assert_eq!(
            files.keys().map(String::as_str).collect::<Vec<_>>(),
            expected_files,
            "{line}"
        );
        let readings = std::str::from_utf8(&files["readings.csv"]).expect("utf8");
        let header = readings.lines().next().expect("header");
        let columns: Vec<&str> = header.split(',').collect();
        let expected = portfolio::artifact_reading_columns(line).expect("columns");
        assert_eq!(columns.len(), expected.len(), "{line} column count");
        for column in expected {
            assert!(columns.contains(column), "{line} missing column {column}");
        }
        if line == "volume" {
            assert!(columns.contains(&"balance_price"));
        }
        let events = std::str::from_utf8(&files["events.csv"]).expect("utf8");
        let owned: Vec<u16> = portfolio::artifact_event_codes(line).expect("events");
        for row in events.lines().skip(1) {
            let fields: Vec<&str> = row.split(',').collect();
            let code: u16 = fields[2].parse().expect("event code");
            assert!(owned.contains(&code), "{line} leaked event {code}");
        }
        let provenance: Value =
            serde_json::from_slice(&files["provenance.json"]).expect("provenance JSON");
        assert_eq!(
            provenance["model_version"],
            format!("model:{line}@2026-12-17")
        );
        assert_eq!(provenance["config"]["model_portfolio"]["model_line"], line);
        let active = provenance["active_events"]
            .as_array()
            .expect("active events");
        assert_eq!(active.len(), owned.len(), "{line} active events");
        assert!(loaded.contains_timeframe(60), "{line} readable");
    }
}

#[test]
fn legacy_price_core_disables_wave_one_indicators_while_domain_models_enable_them() {
    let legacy_fixture = Fixture::new("gate-price-core", "model:price-core@2026-12-25");
    let legacy_config = legacy_fixture.load();
    let legacy_run = pipeline::run_model(&legacy_config).expect("legacy model run");
    let set = pipeline::load_set(
        &legacy_fixture.root.join("candles.csv"),
        pipeline::WindowMode::Full,
    )
    .expect("the fixture set loads");
    let ladder = legacy_config.data.available_timeframes.clone();
    let inputs = pipeline::ModelInputs::from_set_with_ladder(&set, &ladder);
    let mut full_model = legacy_config.model;
    let mut extended = full_model.extended();
    extended.premise_wave1 = false;
    full_model.set_extended(extended);
    let unfiltered = ModelRun::compute(&inputs.as_inputs(), &full_model);
    assert_eq!(
        legacy_run, unfiltered,
        "price-core must remain the full model computation"
    );
    let legacy = legacy_run.timeframe(60).expect("legacy timeframe");
    assert!(
        legacy
            .extended()
            .supertrend
            .values()
            .iter()
            .all(Option::is_none)
    );
    assert!(
        legacy
            .extended()
            .ichimoku_tenkan
            .values()
            .iter()
            .all(Option::is_none)
    );
    assert!(
        legacy
            .extended()
            .bollinger_middle
            .values()
            .iter()
            .all(Option::is_none)
    );

    let domain_fixture = Fixture::new("gate-trend", "model:trend@2026-12-17");
    let domain_config = domain_fixture.load();
    let domain_run = pipeline::run_model(&domain_config).expect("domain model run");
    let domain = domain_run.timeframe(60).expect("domain timeframe");
    assert!(
        domain
            .extended()
            .supertrend
            .values()
            .iter()
            .any(|v| v.is_some())
    );
    assert!(
        domain
            .extended()
            .ichimoku_tenkan
            .values()
            .iter()
            .any(|v| v.is_some())
    );
}

#[test]
fn cross_asset_panel_artifact_is_executable_from_a_v2_spec() {
    use crate::artifact::model_bundle::{SpecRunArtifacts, model_bundle_with_spec};
    use quantrule_model::panel::PanelInstrument;
    use quantrule_model::spec::v2::SPEC_V2_SCHEMA;
    use quantrule_model::spec::v2::{
        ModelSpecV2, PredictionKind, SpecEventCode, SpecEventRole, SpecPrediction, SpecRun,
    };

    let fixture = Fixture::new("cross-asset", "model:cross-asset@2026-12-17");
    let config = fixture.load();
    let model_run = pipeline::run_model(&config).expect("the model runs");
    let base = model_run.timeframe(300).expect("base timeframe");
    assert!(base.all_events().is_empty());
    assert!(base.readings().ema20.values().iter().all(Option::is_none));
    assert!(base.readings().atr14.values().iter().all(Option::is_none));
    assert!(base.extended().obv.values().iter().all(Option::is_none));
    assert!(
        base.progression()
            .bars()
            .iter()
            .all(|bar| bar.progress.is_none())
    );
    let btc = model_run
        .timeframe(300)
        .expect("5m timeframe")
        .candles()
        .to_vec();
    let eth: Vec<_> = btc
        .iter()
        .enumerate()
        .map(|(index, candle)| {
            let close = candle.close() * (1.0 + (index as f64 * 0.1).sin() * 0.01);
            quantrule_data::Candle::new(
                index as u64,
                candle.timestamp(),
                close,
                close + 0.5,
                close - 0.5,
                close,
                Some(10.0),
            )
            .expect("panel candle")
        })
        .collect();
    let event = SpecEventCode {
        id: "signal.leadership_rotation".to_owned(),
        code: 177,
        role: SpecEventRole::Signal,
        event_type: quantrule_model::events::EventType::Signal,
        subtype: 22,
        source: 88,
    };
    let spec = ModelSpecV2 {
        schema: SPEC_V2_SCHEMA.to_owned(),
        id: "model:cross-asset@2026-12-17".to_owned(),
        family: "cross-asset".to_owned(),
        instrument: "EURUSD".to_owned(),
        timeframes: vec![300],
        evaluation_timeframe_secs: 300,
        readings: config.model,
        active_events: vec![event.clone()],
        prediction: SpecPrediction {
            kind: PredictionKind::Direction,
            long: Vec::new(),
            short: Vec::new(),
            events: vec![event],
            min_votes: 1,
        },
        conditions: Vec::new(),
        session: None,
        panel_instruments: vec!["EURUSD".to_owned(), "ETHUSD".to_owned()],
        panel_max_staleness_secs: 0,
    };
    let panel = [
        PanelInstrument {
            name: "EURUSD",
            candles: &btc,
        },
        PanelInstrument {
            name: "ETHUSD",
            candles: &eth,
        },
    ];
    let spec_run = SpecRun::compute(&spec, model_run, &panel).expect("panel spec run");
    let output = model_bundle_with_spec(
        &config,
        &fixture.root.join("out-cross-asset"),
        spec_run.base(),
        &[300],
        &config.model,
        &SpecRunArtifacts::V2 {
            spec: &spec,
            run: &spec_run,
            file: "spec.json".to_owned(),
            hash: "test".to_owned(),
            panel_sources: Vec::new(),
        },
    )
    .expect("cross-asset artifact");
    let files = bundle_files(&output.path);
    assert!(files.contains_key("readings.csv"));
    assert!(files.contains_key("events.csv"));
    assert!(files.contains_key("panel.csv"));
    assert!(files.contains_key("provenance.json"));
    let readings = std::str::from_utf8(&files["readings.csv"]).expect("utf8");
    let header = readings.lines().next().expect("header");
    let columns: Vec<&str> = header.split(',').collect();
    assert_eq!(
        columns,
        portfolio::artifact_reading_columns("cross-asset").expect("cross-asset columns")
    );
    let provenance: Value =
        serde_json::from_slice(&files["provenance.json"]).expect("provenance JSON");
    assert_eq!(
        provenance["config"]["model_portfolio"]["model_line"],
        "cross-asset"
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["computation_identity"]["alignment_policy"],
        "point-in-time-common-timestamp/no-forward-fill"
    );
    assert!(
        provenance["active_events"]
            .as_array()
            .is_some_and(|active| active.iter().any(|id| id == "signal.leadership_rotation"))
    );
}

#[test]
fn price_core_bundle_remains_the_full_artifact_set() {
    let fixture = Fixture::new("price-core", "model:price-core@2026-12-25");
    let (_loaded, files) = build(&fixture, "out-price-core", "price-core");
    assert!(files.contains_key("report.json"));
    assert!(files.contains_key("result.json"));
    assert!(files.contains_key("summary.txt"));
    assert!(files.contains_key("levels.csv"));
    assert!(files.contains_key("legs.csv"));
    assert!(files.contains_key("readings.csv"));
    assert!(files.contains_key("events.csv"));
    let header = std::str::from_utf8(&files["readings.csv"]).expect("utf8");
    assert!(header.contains("balance_price"));
}

#[test]
fn supplied_data_and_build_identity_reach_artifact_provenance() {
    use crate::artifact::model_bundle::model_bundle_from_with_identity;
    let fixture = Fixture::new("build-identity", "model:trend@2026-12-17");
    let config = fixture.load();
    let model_run = pipeline::run_model(&config).expect("the model runs");
    let output = model_bundle_from_with_identity(
        &config,
        &fixture.root.join("out-identity"),
        &model_run,
        "sha256:catalog-digest",
        "quantrule-model-service@test#image:sha256:image-a",
        "quantrule-runtime#image:sha256:image-a",
    )
    .expect("the identity bundle is written");
    let provenance: Value = serde_json::from_slice(
        &fs::read(output.path.join("provenance.json")).expect("provenance readable"),
    )
    .expect("provenance JSON");
    let identity = &provenance["config"]["model_portfolio"]["computation_identity"];
    assert_eq!(identity["data_version"], "sha256:catalog-digest");
    assert_eq!(
        identity["code_identity"],
        "quantrule-model-service@test#image:sha256:image-a"
    );
    assert_eq!(
        identity["runtime_version"],
        "quantrule-runtime#image:sha256:image-a"
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["canonical_input"]["data_identity"],
        "sha256:catalog-digest"
    );
    assert_eq!(
        provenance["config"]["model_portfolio"]["canonical_input"]["session"],
        config.data.session.canonical_token()
    );
}

#[test]
fn close_convention_provenance_reports_close_bar_bounds_and_availability() {
    let fixture = Fixture::new("close-bounds", "model:trend@2026-12-17");
    let data_path = fixture.root.join("data.json");
    let mut data: Value =
        serde_json::from_str(&fs::read_to_string(&data_path).expect("data fixture readable"))
            .expect("data fixture JSON");
    data["timestamp_convention"] = serde_json::json!("close");
    fs::write(
        &data_path,
        serde_json::to_vec_pretty(&data).expect("data fixture JSON"),
    )
    .expect("data fixture written");
    let (_loaded, files) = build(&fixture, "out-close-bounds", "trend");
    let provenance: Value =
        serde_json::from_slice(&files["provenance.json"]).expect("provenance JSON");
    assert_eq!(provenance["timestamp_convention"], "close");
    assert_eq!(
        provenance["actual_period"]["first_open_time"],
        1_704_067_140_i64
    );
    assert_eq!(
        provenance["actual_period"]["last_open_time"],
        1_704_085_080_i64
    );
    let canonical = &provenance["config"]["model_portfolio"]["canonical_input"];
    assert_eq!(canonical["bar_start"], "timestamp - timeframe_secs");
    assert_eq!(canonical["bar_end"], "timestamp");
    assert_eq!(canonical["available_at"], "timestamp");
    let readings = std::str::from_utf8(&files["readings.csv"]).expect("utf8");
    let header: Vec<&str> = readings
        .lines()
        .next()
        .expect("header")
        .split(',')
        .collect();
    let timestamp_index = header
        .iter()
        .position(|c| *c == "timestamp")
        .expect("timestamp");
    let available_index = header
        .iter()
        .position(|c| *c == "available_at")
        .expect("available_at");
    let row: Vec<&str> = readings
        .lines()
        .nth(1)
        .expect("first row")
        .split(',')
        .collect();
    assert_eq!(row[timestamp_index], row[available_index]);
}

#[test]
fn every_single_series_domain_model_scoped_run_matches_the_filtered_full_run() {
    for line in [
        "trend",
        "momentum",
        "volatility",
        "risk",
        "volume",
        "participation",
        "flow",
        "liquidity",
        "price-action",
        "structure",
        "progression",
        "path",
        "session",
        "calendar",
    ] {
        let fixture = Fixture::new(line, &format!("model:{line}@2026-12-17"));
        let config = fixture.load();
        let set = pipeline::load_set(
            &fixture.root.join("candles.csv"),
            pipeline::WindowMode::Full,
        )
        .expect("the fixture set loads");
        let ladder = config.data.available_timeframes.clone();
        let inputs = pipeline::ModelInputs::from_set_with_ladder(&set, &ladder);
        let full = ModelRun::compute(&inputs.as_inputs(), &config.model);
        let scope = ComputeScope::for_model(line).expect("domain model scope");
        let scoped = ModelRun::compute_scoped(&inputs.as_inputs(), &config.model, &scope);
        let columns = portfolio::artifact_reading_columns(line).expect("columns");
        let codes = portfolio::artifact_event_codes(line).expect("codes");
        let full_readings = domain_readings_csv(
            &full,
            &config_ladder_secs(&config),
            &config.data.timestamp_convention,
        );
        let scoped_readings = domain_readings_csv(
            &scoped,
            &config_ladder_secs(&config),
            &config.data.timestamp_convention,
        );
        assert_eq!(
            filter_csv_columns(&scoped_readings, columns).expect("scoped columns"),
            filter_csv_columns(&full_readings, columns).expect("full columns"),
            "{line} readings differ"
        );
        let full_events = domain_events_csv(
            &full,
            &config_ladder_secs(&config),
            &config.data.timestamp_convention,
        );
        let scoped_events = domain_events_csv(
            &scoped,
            &config_ladder_secs(&config),
            &config.data.timestamp_convention,
        );
        assert_eq!(
            strip_event_index(&filter_events_csv(&scoped_events, &codes).expect("scoped events")),
            strip_event_index(&filter_events_csv(&full_events, &codes).expect("full events")),
            "{line} events differ"
        );
        for timeframe in scoped.timeframes() {
            for event in timeframe.all_events() {
                assert!(
                    codes.contains(&event.event_code),
                    "{line} computed unowned event {}",
                    event.event_code
                );
            }
        }
        let timeframe = scoped.timeframe(60).expect("M1 timeframe");
        match line {
            "trend" => {
                assert!(
                    timeframe
                        .readings()
                        .rsi14
                        .values()
                        .iter()
                        .all(Option::is_none)
                );
                assert!(
                    timeframe
                        .extended()
                        .obv
                        .values()
                        .iter()
                        .all(Option::is_none)
                );
                assert!(
                    timeframe
                        .extended()
                        .stochastic_k
                        .values()
                        .iter()
                        .all(Option::is_none)
                );
                assert!(
                    timeframe
                        .progression()
                        .bars()
                        .iter()
                        .all(|bar| bar.progress.is_none())
                );
                assert!(
                    timeframe
                        .context()
                        .bars()
                        .iter()
                        .all(|bar| bar.context_code.is_none())
                );
                assert!(
                    timeframe
                        .session_readings()
                        .session_age
                        .values()
                        .iter()
                        .all(Option::is_none)
                );
            }
            "flow" => {
                assert!(
                    timeframe
                        .readings()
                        .ema20
                        .values()
                        .iter()
                        .all(Option::is_none)
                );
                assert!(
                    timeframe
                        .extended()
                        .keltner_upper
                        .values()
                        .iter()
                        .all(Option::is_none)
                );
                assert!(
                    timeframe
                        .progression()
                        .bars()
                        .iter()
                        .all(|bar| bar.progress.is_none())
                );
            }
            "calendar" => {
                assert!(
                    timeframe
                        .readings()
                        .ema20
                        .values()
                        .iter()
                        .all(Option::is_none)
                );
                assert!(
                    timeframe
                        .extended()
                        .obv
                        .values()
                        .iter()
                        .all(Option::is_none)
                );
                assert!(timeframe.all_events().is_empty());
            }
            _ => {}
        }
    }
}

fn strip_event_index(csv: &str) -> String {
    let mut lines = csv.lines();
    let Some(header) = lines.next() else {
        return String::new();
    };
    let names: Vec<&str> = header.split(',').collect();
    let index = names
        .iter()
        .position(|name| *name == "event_index")
        .expect("event_index column");
    let mut out = String::from(header);
    out.push('\n');
    for line in lines {
        let fields: Vec<&str> = line.split(',').collect();
        let kept: Vec<&str> = fields
            .into_iter()
            .enumerate()
            .filter_map(|(position, field)| (position != index).then_some(field))
            .collect();
        out.push_str(&kept.join(","));
        out.push('\n');
    }
    out
}

fn config_ladder_secs(config: &RunConfig) -> Vec<u64> {
    pipeline::ladder_secs_for(&config.data.available_timeframes)
}

#[test]
fn scoped_domain_computation_is_deterministic_and_causal() {
    use quantrule_model::input::TimeframeInput;

    for line in [
        "trend",
        "momentum",
        "volatility",
        "risk",
        "volume",
        "participation",
        "flow",
        "liquidity",
        "price-action",
        "structure",
        "progression",
        "path",
        "session",
        "calendar",
    ] {
        let fixture = Fixture::new(line, &format!("model:{line}@2026-12-17"));
        let config = fixture.load();
        let set = pipeline::load_set(
            &fixture.root.join("candles.csv"),
            pipeline::WindowMode::Full,
        )
        .expect("the fixture set loads");
        let ladder = config.data.available_timeframes.clone();
        let ladder_secs = pipeline::ladder_secs_for(&ladder);
        let inputs = pipeline::ModelInputs::from_set_with_ladder(&set, &ladder);
        let scope = ComputeScope::for_model(line).expect("domain model scope");
        let scoped = ModelRun::compute_scoped(&inputs.as_inputs(), &config.model, &scope);
        let repeated = ModelRun::compute_scoped(&inputs.as_inputs(), &config.model, &scope);
        assert_eq!(scoped, repeated, "{line} is not deterministic");
        let mut reversed = inputs.as_inputs();
        reversed.reverse();
        let reordered = ModelRun::compute_scoped(&reversed, &config.model, &scope);
        assert_eq!(scoped, reordered, "{line} depends on input order");

        let owned_series: Vec<(u64, Vec<quantrule_data::Candle>)> = ladder
            .iter()
            .map(|timeframe| {
                let candles: Vec<quantrule_data::Candle> = set
                    .series(*timeframe)
                    .iter()
                    .take((set.series(*timeframe).len() / 2).max(1))
                    .copied()
                    .collect();
                (u64::from(timeframe.seconds()), candles)
            })
            .collect();
        let prefix_inputs: Vec<TimeframeInput<'_>> = owned_series
            .iter()
            .map(|(timeframe_secs, candles)| TimeframeInput {
                timeframe_secs: *timeframe_secs,
                candles,
            })
            .collect();
        let prefix = ModelRun::compute_scoped(&prefix_inputs, &config.model, &scope);
        let prefix_bars: BTreeMap<u64, usize> = owned_series
            .iter()
            .map(|(timeframe_secs, candles)| (*timeframe_secs, candles.len()))
            .collect();
        let columns = portfolio::artifact_reading_columns(line).expect("columns");
        let codes = portfolio::artifact_event_codes(line).expect("codes");
        let full_readings = filter_csv_columns(
            &domain_readings_csv(&scoped, &ladder_secs, &config.data.timestamp_convention),
            columns,
        )
        .expect("full readings");
        let prefix_readings = filter_csv_columns(
            &domain_readings_csv(&prefix, &ladder_secs, &config.data.timestamp_convention),
            columns,
        )
        .expect("prefix readings");
        assert_eq!(
            take_reading_rows(&full_readings, &prefix_bars),
            prefix_readings,
            "{line} readings are not causal"
        );
        let full_events = filter_events_csv(
            &domain_events_csv(&scoped, &ladder_secs, &config.data.timestamp_convention),
            &codes,
        )
        .expect("full events");
        let prefix_events = filter_events_csv(
            &domain_events_csv(&prefix, &ladder_secs, &config.data.timestamp_convention),
            &codes,
        )
        .expect("prefix events");
        assert_eq!(
            take_event_rows(&full_events, &prefix_bars),
            prefix_events,
            "{line} events are not causal"
        );
    }
}

#[test]
fn close_convention_model_run_uses_declared_convention() {
    use quantrule_data::TimestampConvention;

    let fixture = Fixture::new("convention", "model:price-core@2026-12-25");
    let mut config = fixture.load();
    let open_run = pipeline::run_model(&config).expect("open model run");
    let source = fs::read_to_string(fixture.root.join("candles.csv")).expect("candles");
    let mut shifted = source.lines().next().expect("header").to_owned();
    shifted.push('\n');
    for line in source.lines().skip(1) {
        let fields: Vec<&str> = line.split(',').collect();
        let date = &fields[0][..10];
        let hour: u32 = fields[0][11..13].parse().expect("hour");
        let minute: u32 = fields[0][14..16].parse().expect("minute");
        let total = hour * 60 + minute + 1;
        shifted.push_str(&format!(
            "{date} {:02}:{:02}:00+00:00,{}\n",
            total / 60,
            total % 60,
            fields[1..].join(",")
        ));
    }
    fs::write(fixture.root.join("candles.csv"), shifted).expect("shifted candles");
    config.data.timestamp_convention = "close".to_owned();
    let close_run = pipeline::run_model(&config).expect("close model run");
    let open = open_run.timeframe(60).expect("open timeframe");
    let close = close_run.timeframe(60).expect("close timeframe");
    assert_eq!(open.timestamp_convention(), TimestampConvention::Open);
    assert_eq!(close.timestamp_convention(), TimestampConvention::Close);
    assert_eq!(open.session_readings(), close.session_readings());
    assert_eq!(open.session_events(), close.session_events());
}

fn take_reading_rows(csv: &str, prefix_bars: &BTreeMap<u64, usize>) -> String {
    let mut lines = csv.lines();
    let header = lines.next().expect("header");
    let names: Vec<&str> = header.split(',').collect();
    let tf_index = names
        .iter()
        .position(|name| *name == "timeframe_secs")
        .expect("timeframe_secs column");
    let bar_index = names
        .iter()
        .position(|name| *name == "bar")
        .expect("bar column");
    let mut out = String::from(header);
    out.push('\n');
    for line in lines {
        let fields: Vec<&str> = line.split(',').collect();
        let timeframe: u64 = fields[tf_index].parse().expect("timeframe");
        let bar: usize = fields[bar_index].parse().expect("bar");
        if bar < *prefix_bars.get(&timeframe).unwrap_or(&0) {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn take_event_rows(csv: &str, prefix_bars: &BTreeMap<u64, usize>) -> String {
    let mut lines = csv.lines();
    let header = lines.next().expect("header");
    let names: Vec<&str> = header.split(',').collect();
    let tf_index = names
        .iter()
        .position(|name| *name == "timeframe_secs")
        .expect("timeframe_secs column");
    let available_index = names
        .iter()
        .position(|name| *name == "available_bar_index")
        .expect("available_bar_index column");
    let mut out = String::from(header);
    out.push('\n');
    for line in lines {
        let fields: Vec<&str> = line.split(',').collect();
        let timeframe: u64 = fields[tf_index].parse().expect("timeframe");
        let available: usize = fields[available_index].parse().expect("available");
        if available < *prefix_bars.get(&timeframe).unwrap_or(&0) {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}
