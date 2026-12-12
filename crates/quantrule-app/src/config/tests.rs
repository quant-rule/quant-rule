//! Tests for the config loader.
//!
//! Each table row is one rule from the config contract. The row asserts the
//! error category and the JSON path, not only that the file was rejected, so a
//! rule cannot regress into a different rejection unnoticed. The example
//! configs are loaded from the repository; the invalid-JSON and missing-file
//! fixtures live under the shell crate at `tests/fixtures/config/`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use quantrule_data::Timeframe;
use quantrule_model::calendar::TradingCalendar;
use quantrule_model::readings::PivotScale;
use serde_json::{Value, json};

use super::error::ConfigErrorKind;
use super::error::ConfigErrorKind::{Inconsistent, MissingField, Range, Unsupported};
use super::{ConfigError, data, execution, model, portfolio, run};

fn set(mut value: Value, path: &[&str], replacement: Value) -> Value {
    let (last, parents) = path.split_last().expect("the path is not empty");
    let mut current = &mut value;
    for parent in parents {
        current = &mut current[*parent];
    }
    current[*last] = replacement;
    value
}

fn remove(mut value: Value, path: &[&str]) -> Value {
    let (last, parents) = path.split_last().expect("the path is not empty");
    let mut current = &mut value;
    for parent in parents {
        current = &mut current[*parent];
    }
    current
        .as_object_mut()
        .expect("the parent is an object")
        .remove(*last);
    value
}

fn assert_rejected<T: std::fmt::Debug>(
    result: Result<T, ConfigError>,
    kind: ConfigErrorKind,
    path: &str,
) {
    let error = result.expect_err("the config must be rejected");
    assert_eq!(error.kind(), kind, "unexpected category: {error}");
    assert_eq!(error.path(), path, "unexpected path: {error}");
}

fn data_object() -> Value {
    json!({
        "schema": "quantrule.data/v3",
        "source": {"kind": "csv", "path": "candles.csv"},
        "instrument": "EURUSD",
        "data_version": "version",
        "from": "2025-01-01",
        "to": "2025-12-31",
        "source_timeframe": "1m",
        "available_timeframes": ["1m", "5m", "15m", "1h", "4h"],
        "max_candles": 600000
    })
}

fn execution_object() -> Value {
    json!({
        "schema": "quantrule.execution/v2",
        "fill_timeframe": "15m",
        "order_type": "market_next_open",
        "tie_break": "stop_first",
        "fee_rate": 0.0,
        "slippage_bps": 2.0,
        "zero_volume": "reject",
        "end_of_data": "leave_open"
    })
}

fn portfolio_object() -> Value {
    json!({
        "schema": "quantrule.portfolio/v2",
        "initial_cash": 10000.0,
        "currency": "USD",
        "sizing": {
            "mode": "fixed_notional",
            "notional": 10000.0,
            "quantity_step": 0.0001
        },
        "leverage": 1.0,
        "max_open_positions": 1,
        "commission": {"rate": 0.001, "base": "equity", "per": "operation"},
        "funding": {"rate": 0.0001, "interval_hours": 8},
        "max_drawdown": {"limit": 0.2, "action": "halt"},
        "mark_to_market": "bar_close"
    })
}

fn model_v4_object() -> Value {
    json!({
        "schema": "quantrule.model/v4",
        "defaults": {
            "ema": {"periods": [20, 50, 200], "active": true},
            "rsi": {"period": 14, "active": true},
            "atr": {"period": 14, "active": true},
            "rvol": {"period": 20, "active": true},
            "macd": {"fast": 12, "slow": 26, "signal": 9, "active": true},
            "adx": {"period": 14, "threshold": 25.0, "slope_bars": 3, "active": true},
            "events": {
                "level": {"references": ["ema", "pivots"], "test_atr": 0.2, "break_atr": 0.2},
                "divergence": {"indicator": "rsi", "pivot_scale": "major", "window": 2},
                "signal": {
                    "rsi_levels": [30.0, 50.0, 70.0],
                    "ema_pairs": [[20, 50], [50, 200], [20, 200]],
                    "macd": ["line_signal_cross", "histogram_slope_flip", "zero_cross"],
                    "di_cross": true,
                    "trend_continuation": {"enabled": true, "adx_threshold": 25.0, "adx_slope_bars": 3},
                    "compression_breakout": {"enabled": true, "coiling_bars": 6, "break_atr": 0.3, "rvol_min": 1.4},
                    "compression_range": {"enabled": true, "coiling_bars": 6},
                    "compression_range_onset": {"enabled": true, "coiling_bars": 6}
                }
            },
            "progression": {
                "target_atr": 2.0,
                "stability_bars": 3,
                "invalidation_atr": 0.2,
                "min_target_atr": 0.2
            }
        },
        "timeframes": {
            "5m": {
                "ema": {"periods": [9, 21, 55]},
                "events": {
                    "level": {"test_atr": 0.3},
                    "signal": {
                        "di_cross": false,
                        "trend_continuation": {"adx_threshold": 30.0},
                        "compression_breakout": {"coiling_bars": 7},
                        "compression_range": {"coiling_bars": 7},
                        "compression_range_onset": {"coiling_bars": 7}
                    }
                },
                "progression": {"target_atr": 3.0}
            }
        }
    })
}

fn run_object() -> Value {
    json!({
        "schema": "quantrule.run/v3",
        "name": "run",
        "model_id": "model:price-core@2026-12-12",
        "execution_id": "execution:next-open@2026-12-12",
        "portfolio_id": "portfolio:fixed-risk@2026-12-12",
        "data": "data.json",
        "model": "model.json",
        "execution": "execution.json",
        "portfolio": "portfolio.json",
        "output_root": "out"
    })
}

#[test]
fn data_matches_the_contract() {
    let base = Path::new("config");
    let valid = data::parse(&data_object(), "data.json", base).expect("the valid config loads");
    assert_eq!(valid.instrument, "EURUSD");
    assert_eq!(valid.data_version, "version");
    assert_eq!(valid.source.path, Path::new("config/candles.csv"));
    assert_eq!(valid.source_timeframe, Timeframe::M1);
    assert_eq!(valid.available_timeframes, Timeframe::ALL);
    assert_eq!(valid.max_candles, 600_000);
    assert_eq!(valid.from.as_deref(), Some("2025-01-01"));
    assert_eq!(valid.to.as_deref(), Some("2025-12-31"));
}

#[test]
fn data_parses_the_declared_session() {
    let always = data::parse(&data_object(), "data.json", Path::new("config"))
        .expect("an absent session is 24x7");
    assert_eq!(always.session, TradingCalendar::always());

    let mut weekly_value = data_object();
    weekly_value["available_timeframes"] = json!(["1m", "5m", "15m", "1h"]);
    weekly_value["session"] = json!({
        "kind": "weekly",
        "open_weekday": "Sunday",
        "open_time": "22:00",
        "close_weekday": "Friday",
        "close_time": "21:00",
        "holidays": ["2025-01-01"]
    });
    let weekly = data::parse(&weekly_value, "data.json", Path::new("config"))
        .expect("a weekly session parses");
    assert!(matches!(weekly.session, TradingCalendar::Weekly { .. }));
    assert_ne!(weekly.session, TradingCalendar::always());
}

#[test]
fn a_weekly_session_rejects_the_four_hour_ladder() {
    let mut value = data_object();
    value["session"] = json!({
        "kind": "weekly",
        "open_weekday": "Sunday",
        "open_time": "22:00",
        "close_weekday": "Friday",
        "close_time": "21:00",
        "holidays": []
    });
    assert_rejected(
        data::parse(&value, "data.json", Path::new("config")),
        Range,
        "$.available_timeframes",
    );
}

#[test]
fn data_rejects_a_bad_session() {
    for session in [
        json!("always"),
        json!({"kind": "weekly", "open_weekday": "Funday", "open_time": "22:00", "close_weekday": "Friday", "close_time": "21:00", "holidays": []}),
        json!({"kind": "weekly", "open_weekday": "Sunday", "open_time": "25:00", "close_weekday": "Friday", "close_time": "21:00", "holidays": []}),
        json!({"kind": "weekly", "open_weekday": "Sunday", "open_time": "22:00", "close_weekday": "Friday", "close_time": "21:00", "holidays": ["2025-02-30"]}),
    ] {
        let mut value = data_object();
        value["session"] = session;
        assert!(
            data::parse(&value, "data.json", Path::new("config")).is_err(),
            "the bad session must be rejected"
        );
    }
}

#[test]
fn data_rejects_a_missing_source_and_an_inverted_range() {
    for value in [
        remove(data_object(), &["source"]),
        set(data_object(), &["from"], json!("2026-01-01")),
        set(data_object(), &["source_timeframe"], json!("5m")),
    ] {
        assert!(data::parse(&value, "data.json", Path::new("config")).is_err());
    }
    assert_rejected(
        data::parse(
            &remove(data_object(), &["source"]),
            "data.json",
            Path::new("config"),
        ),
        MissingField,
        "$.source",
    );
}

#[test]
fn execution_matches_the_contract() {
    let valid = execution::parse(&execution_object(), "execution.json").expect("valid execution");
    assert_eq!(valid.fill_timeframe, Timeframe::M15);
}

#[test]
fn execution_rejects_an_unknown_timeframe() {
    assert_rejected(
        execution::parse(
            &set(execution_object(), &["fill_timeframe"], json!("2m")),
            "execution.json",
        ),
        Range,
        "$.fill_timeframe",
    );
}

#[test]
fn portfolio_matches_the_contract() {
    let valid = portfolio::parse(&portfolio_object(), "portfolio.json").expect("valid portfolio");
    assert_eq!(valid.initial_cash, 10_000.0);
    assert_eq!(valid.max_open_positions, 1);
}

#[test]
fn portfolio_reads_the_optional_policy_fields() {
    let mut value = portfolio_object();
    value["max_exposure"] = json!(0.5);
    value["per_trade_risk"] = json!(0.01);
    value["min_holding_bars"] = json!(5);
    let config = portfolio::parse(&value, "portfolio.json").expect("the policy fields load");
    assert_eq!(config.max_exposure, 0.5);
    assert_eq!(config.per_trade_risk, 0.01);
    assert_eq!(config.min_holding_bars, 5);

    let default = portfolio::parse(&portfolio_object(), "portfolio.json").expect("defaults");
    assert_eq!(default.max_exposure, 1.0);
    assert_eq!(default.per_trade_risk, 1.0);
    assert_eq!(default.min_holding_bars, 0);
}

#[test]
fn portfolio_rejects_the_removed_allow_short_field() {
    let mut value = portfolio_object();
    value["allow_short"] = json!(true);
    assert_rejected(
        portfolio::parse(&value, "portfolio.json"),
        ConfigErrorKind::UnknownField,
        "$.allow_short",
    );
}

#[test]
fn portfolio_rejects_a_missing_drawdown_limit() {
    assert_rejected(
        portfolio::parse(
            &set(portfolio_object(), &["max_drawdown", "limit"], json!(null)),
            "portfolio.json",
        ),
        Inconsistent,
        "$.max_drawdown.action",
    );
}

#[test]
fn model_v4_reads_events_and_progression() {
    let config = model::parse(&model_v4_object(), "model.json").expect("the v4 config loads");
    assert_eq!(config.max_timeframe_secs(), 3_600);
    assert!(config.is_overridden(Timeframe::M5));
    assert_eq!(
        config.events_for(300).signal.ema_pairs,
        [(9, 21), (21, 55), (9, 55)]
    );

    assert_rejected(
        model::parse(
            &set(
                model_v4_object(),
                &["defaults", "ema", "periods"],
                json!([20, 50]),
            ),
            "model.json",
        ),
        Range,
        "$.defaults.ema.periods",
    );
}

#[test]
fn model_v4_reads_the_structure_scale() {
    let mut minor = model_v4_object();
    minor["structure"] = json!({"scale": "minor"});
    let config = model::parse(&minor, "model.json").expect("the minor scale loads");
    assert_eq!(config.structure_scale, PivotScale::Minor);

    let default = model::parse(&model_v4_object(), "model.json").expect("the default loads");
    assert_eq!(default.structure_scale, PivotScale::Major);
}

#[test]
fn model_v4_rejects_a_divergence_window_above_the_pivot_lookback() {
    let mut too_wide = model_v4_object();
    too_wide["defaults"]["events"]["divergence"]["window"] = json!(6);
    assert_rejected(
        model::parse(&too_wide, "model.json"),
        Range,
        "$.defaults.events.divergence.window",
    );

    let mut major_at_the_bound = model_v4_object();
    major_at_the_bound["defaults"]["events"]["divergence"]["window"] = json!(5);
    assert!(model::parse(&major_at_the_bound, "model.json").is_ok());

    let mut minor_too_wide = model_v4_object();
    minor_too_wide["defaults"]["events"]["divergence"]["pivot_scale"] = json!("minor");
    minor_too_wide["defaults"]["events"]["divergence"]["window"] = json!(3);
    assert_rejected(
        model::parse(&minor_too_wide, "model.json"),
        Range,
        "$.defaults.events.divergence.window",
    );
}

#[test]
fn model_v4_rejects_a_4h_override() {
    assert_rejected(
        model::parse(
            &set(
                model_v4_object(),
                &["timeframes"],
                json!({"4h": {"ema": {"periods": [9, 21, 55]}}}),
            ),
            "model.json",
        ),
        Range,
        "$.timeframes.4h",
    );
}

#[test]
fn model_v4_rejects_ema_pairs_outside_the_configured_triple() {
    assert_rejected(
        model::parse(
            &set(
                model_v4_object(),
                &["defaults", "events", "signal", "ema_pairs"],
                json!([[20, 50], [50, 200], [20, 300]]),
            ),
            "model.json",
        ),
        Range,
        "$.defaults.events.signal.ema_pairs[2]",
    );
}

#[test]
fn model_v4_rejects_duplicate_rsi_levels() {
    assert_rejected(
        model::parse(
            &set(
                model_v4_object(),
                &["defaults", "events", "signal", "rsi_levels"],
                json!([30.0, 30.0, 70.0]),
            ),
            "model.json",
        ),
        Range,
        "$.defaults.events.signal.rsi_levels",
    );
}

#[test]
fn model_v4_rejects_duplicate_ema_pairs() {
    assert_rejected(
        model::parse(
            &set(
                model_v4_object(),
                &["defaults", "events", "signal", "ema_pairs"],
                json!([[20, 50], [20, 50], [20, 200]]),
            ),
            "model.json",
        ),
        Range,
        "$.defaults.events.signal.ema_pairs",
    );
}

#[test]
fn retired_model_schemas_are_rejected() {
    for schema in [
        "quantrule.model/v1",
        "quantrule.model/v2",
        "quantrule.model/v3",
    ] {
        assert_rejected(
            model::parse(&json!({"schema": schema}), "model.json"),
            Unsupported,
            "$.schema",
        );
    }
}

#[test]
fn run_parses_the_current_shape() {
    let parsed = run::parse(&run_object(), "run.json").expect("the run parses");
    assert_eq!(parsed.name, "run");
}

#[test]
fn run_rejects_a_strategy_in_v3_and_an_analytics_file() {
    let value = set(run_object(), &["strategy"], json!("strategy.json"));
    assert_rejected(
        run::parse(&value, "run.json"),
        ConfigErrorKind::Schema,
        "$.strategy",
    );
    let value = set(run_object(), &["analytics"], json!("old.json"));
    assert_rejected(
        run::parse(&value, "run.json"),
        ConfigErrorKind::UnknownField,
        "$.analytics",
    );
}

#[test]
fn run_accepts_a_v4_strategy() {
    let mut value = run_object();
    value["schema"] = json!("quantrule.run/v4");
    value["strategy"] = json!("strategy.json");
    let parsed = run::parse(&value, "run.json").expect("v4 parses");
    assert_eq!(parsed.schema, "quantrule.run/v4");
    assert_eq!(parsed.strategy.as_deref(), Some("strategy.json"));
}

#[test]
fn run_rejects_the_removed_strategy_id() {
    let value = set(run_object(), &["strategy_id"], json!("S1.0"));
    assert_rejected(
        run::parse(&value, "run.json"),
        ConfigErrorKind::UnknownField,
        "$.strategy_id",
    );
}

#[test]
fn run_accepts_an_optional_model_ladder() {
    let value = set(run_object(), &["model_timeframes"], json!(["1m", "1h"]));
    let parsed = run::parse(&value, "run.json").expect("the ladder parses");
    assert_eq!(
        parsed.model_timeframes,
        Some(vec![Timeframe::M1, Timeframe::H1])
    );
}

#[test]
fn run_rejects_an_unsorted_model_ladder() {
    let value = set(run_object(), &["model_timeframes"], json!(["1h", "1m"]));
    assert_rejected(
        run::parse(&value, "run.json"),
        ConfigErrorKind::Range,
        "$.model_timeframes",
    );
}

#[test]
fn run_rejects_an_identity_in_the_wrong_namespace() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-shell/tests/fixtures/config-run/run.json");
    let mut config = run::RunConfig::load(&path).expect("the fixture config is valid");
    config.model_id = Some(String::from("strategy:compression-fade@2026-12-12"));
    assert_rejected(config.validate_identities(), Range, "$.model_id");
}

#[test]
fn run_rejects_a_legacy_or_malformed_identity() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-shell/tests/fixtures/config-run/run.json");
    for identity in [
        "M1.3",
        "E1.0",
        "P1.0",
        "model",
        "model:price",
        "model:price-core",
        "model:Price@2026-12-12",
        "model:price-core@2026-02-30",
        "model:price_core@2026-12-12",
        "model:price-core@2026-12-12-01",
    ] {
        let mut config = run::RunConfig::load(&path).expect("the fixture config is valid");
        config.model_id = Some(identity.to_string());
        assert_rejected(config.validate_identities(), Range, "$.model_id");
    }
}

#[test]
fn the_example_config_loads_and_resolves() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../config/examples/btcusd-2024/run.json");
    let config = run::RunConfig::load(&path).expect("the example config is valid");

    assert_eq!(config.name, "btcusd-2024");
    assert_eq!(
        config.model_id.as_deref(),
        Some("model:price-core@2026-12-12")
    );
    assert_eq!(
        config.execution_id.as_deref(),
        Some("execution:next-open@2026-12-12")
    );
    assert_eq!(
        config.portfolio_id.as_deref(),
        Some("portfolio:fixed-risk@2026-12-12")
    );
    assert_eq!(config.data.source_timeframe, Timeframe::M1);
    assert_eq!(config.data.available_timeframes, Timeframe::DEFAULT_LADDER);
}

#[test]
fn a_run_reference_cannot_escape_the_config_directory() {
    let mut object = run_object();
    object["data"] = json!("../outside.json");
    let directory = std::env::temp_dir().join(format!(
        "quantrule-config-escape-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock")
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).expect("the test directory");
    let path = directory.join("run.json");
    std::fs::write(&path, serde_json::to_vec(&object).expect("run JSON"))
        .expect("write the run config");
    let error = run::RunConfig::load(&path).expect_err("the escape is refused");
    assert_eq!(error.kind(), Range);
    assert_eq!(error.path(), "$.data");
    std::fs::remove_dir_all(&directory).expect("remove the test directory");
}

#[test]
fn the_config_run_fixture_loads() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-shell/tests/fixtures/config-run/run.json");
    let config = run::RunConfig::load(&path).expect("the fixture config is valid");
    assert_eq!(config.name, "fixture");
    assert_eq!(config.execution.fill_timeframe, Timeframe::M5);
}

#[test]
fn the_config_hash_is_a_sha256_identity() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-shell/tests/fixtures/config-run/run.json");
    let config = run::RunConfig::load(&path).expect("the fixture config is valid");
    assert!(config.config_hash.starts_with("sha256:"));
    assert_eq!(config.config_hash.len(), "sha256:".len() + 64);
}

#[test]
fn a_bundled_config_recomputes_the_loader_identity() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-shell/tests/fixtures/config-run");
    let config = run::RunConfig::load(&root.join("run.json")).expect("the fixture config");
    let files: BTreeMap<String, String> = [
        "run.json",
        "data.json",
        "model.json",
        "execution.json",
        "portfolio.json",
    ]
    .into_iter()
    .map(|name| {
        (
            name.to_owned(),
            std::fs::read_to_string(root.join(name)).expect("the fixture file"),
        )
    })
    .collect();
    let computed = run::fingerprint_bundle(&files, &[]).expect("the bundle identity");
    assert_eq!(computed.to_string(), config.config_hash);
}

#[test]
fn a_bundled_v5_config_recomputes_the_loader_identity() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-data-service/tests/fixtures/config/valid-v5");
    let (expected, references) =
        run::RunConfig::load_v5_references(&root.join("run.json")).expect("the v5 fixture");
    let files: BTreeMap<String, String> = ["run.json", "data.json", "model.json"]
        .into_iter()
        .map(|name| {
            (
                name.to_owned(),
                std::fs::read_to_string(root.join(name)).expect("the fixture file"),
            )
        })
        .collect();
    let computed = run::fingerprint_bundle(&files, &references).expect("the bundle identity");
    assert_eq!(computed.to_string(), expected);
}

#[test]
fn a_model_ladder_must_be_in_the_data_ladder_and_contain_execution() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-shell/tests/fixtures/config-run/run.json");
    let mut config = run::RunConfig::load(&path).expect("the fixture config is valid");
    config.model_ladder = Some(vec![Timeframe::H4]);
    assert_rejected(config.validate_cross(), Inconsistent, "$.model_timeframes");
    config.model_ladder = Some(vec![Timeframe::M15]);
    assert_rejected(config.validate_cross(), Inconsistent, "$.model_timeframes");
    config.model_ladder = Some(vec![Timeframe::M5, Timeframe::H1]);
    assert!(config.validate_cross().is_ok());
}

#[test]
fn a_strategy_context_timeframe_must_be_in_the_model_ladder() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-data-service/tests/fixtures/config/valid-v4/run.json");
    let mut config = run::RunConfig::load(&path).expect("the v4 fixture is valid");
    config.model_ladder = Some(vec![Timeframe::M1]);
    config
        .strategy
        .as_mut()
        .expect("the v4 fixture has a strategy")
        .context_timeframes = vec![Timeframe::M15];
    assert_rejected(config.validate_cross(), Inconsistent, "$.model_timeframes");
}

#[test]
fn a_strategy_condition_timeframe_must_be_in_the_model_ladder() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-data-service/tests/fixtures/config/valid-v4/run.json");
    let mut config = run::RunConfig::load(&path).expect("the v4 fixture is valid");
    config.model_ladder = Some(vec![Timeframe::M1]);
    let strategy = config
        .strategy
        .as_mut()
        .expect("the v4 fixture has a strategy");
    strategy.context_timeframes.clear();
    let mut condition = strategy.entry_conditions()[0];
    if let quantrule_backtest::strategy::Condition::Event { timeframe_secs, .. } = &mut condition {
        *timeframe_secs = 300;
    }
    strategy.replace_conditions_for_test(vec![condition], Vec::new());
    assert_rejected(config.validate_cross(), Inconsistent, "$.model_timeframes");
}

#[test]
fn a_strategy_execution_mismatch_is_rejected_at_load() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-data-service/tests/fixtures/config/valid-v4/run.json");
    let mut config = run::RunConfig::load(&path).expect("the v4 fixture is valid");
    config
        .strategy
        .as_mut()
        .expect("the v4 fixture has a strategy")
        .execution_timeframe = Timeframe::M5;
    assert_rejected(
        config.validate_cross(),
        Inconsistent,
        "$.execution_timeframe",
    );
}

#[test]
fn a_cross_config_mismatch_is_rejected() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../quantrule-shell/tests/fixtures/config-run/run.json");
    let mut config = run::RunConfig::load(&path).expect("the fixture config is valid");

    config.data.available_timeframes.push(Timeframe::H4);
    assert_rejected(config.validate_cross(), Range, "$.available_timeframes");
}

#[test]
fn run_rejects_the_removed_policy_field() {
    let mut value = run_object();
    value["policy"] = json!("policy.json");
    assert_rejected(
        run::parse(&value, "run.json"),
        ConfigErrorKind::UnknownField,
        "$.policy",
    );

    let mut value = run_object();
    value["policy_id"] = json!("POL1.0");
    assert_rejected(
        run::parse(&value, "run.json"),
        ConfigErrorKind::UnknownField,
        "$.policy_id",
    );
}

#[test]
fn the_btcusd_strategy_example_enables_its_entry_event() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let model_text =
        std::fs::read_to_string(root.join("config/examples/btcusd-2024-strategy/model.json"))
            .expect("the example model is checked in");
    let model: Value = serde_json::from_str(&model_text).expect("the example model is JSON");
    assert_eq!(
        model["defaults"]["events"]["signal"]["compression_breakout"]["enabled"],
        json!(true),
        "the example model must enable the strategy's entry event"
    );

    let strategy_text =
        std::fs::read_to_string(root.join("config/examples/btcusd-2024-strategy/strategy.json"))
            .expect("the example strategy is checked in");
    let strategy: Value =
        serde_json::from_str(&strategy_text).expect("the example strategy is JSON");
    let entry = strategy["entry"]
        .as_array()
        .and_then(|entries| entries.first())
        .expect("the example strategy has one entry");
    assert_eq!(entry["event_type"], json!(3));
    assert_eq!(entry["subtype"], json!(7));
    assert_eq!(entry["source"], json!(5));
}

#[test]
fn a_current_run_without_a_model_identity_is_rejected() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut config = run::RunConfig::load(&root.join("config/examples/btcusd-2024/run.json"))
        .expect("the example config is valid");
    config.model_id = None;
    assert_rejected(
        config.validate_identities(),
        ConfigErrorKind::MissingField,
        "$.model_id",
    );
}
