//! Model roster and selection output tests.

use crate::cases::assertions::{assert_success, body};
use crate::support::Fixture;

#[test]
fn models_prints_roster_grades_and_baselines() {
    let fixture = Fixture::start();
    let output = fixture.run(&["models"]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains("registry_version: 2026-12-24.1"), "{text}");
    assert!(
        text.contains(
            "trend area=trend executable=true indicators=ema,supertrend owned_events=signal.ema_pair_cross,signal.supertrend_flip computation_inputs=close claims=1 eligible_claims=0"
        ),
        "{text}"
    );
    assert!(
        text.contains("claim CLM-0237 subject=signal.supertrend_flip type=direction grade=none acceptance=not_accepted predictive=pending eligible=false"),
        "{text}"
    );
    assert!(
        text.contains("baselines: 1\nMODEL-2026-12-24-01 tier=model accepted_on=2026-12-24 scope=magnitude claim set"),
        "{text}"
    );
    assert_eq!(fixture.last_request().path, "/models");
}

#[test]
fn model_selection_prints_the_declared_models_and_baselines() {
    let fixture = Fixture::start();
    let output = fixture.run(&["model", "selection", "cfg_12"]);
    assert_success(&output);
    let text = body(&output);
    assert!(text.contains("config_id: cfg_12"), "{text}");
    assert!(
        text.contains("strategy_id: strategy:trend-test@2026-12-17"),
        "{text}"
    );
    assert!(
        text.contains(
            "model:trend@2026-12-17 owner=trend executable=true baseline=MODEL-TREND-TEST-01 claims=1 eligible_claims=0 referenced=CLM-0237"
        ),
        "{text}"
    );
    assert_eq!(fixture.last_request().path, "/models/selection/cfg_12");
}

#[test]
fn models_json_round_trips_the_contract_view() {
    let fixture = Fixture::start();
    let output = fixture.run(&["--json", "models"]);
    assert_success(&output);
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("models json");
    assert_eq!(value["schema"], "quantrule.model-portfolio-view/v1");
    assert_eq!(value["models"][0]["line"], "trend");
    let output = fixture.run(&["--json", "model", "selection", "cfg_12"]);
    assert_success(&output);
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("selection json");
    assert_eq!(value["config_id"], "cfg_12");
    assert_eq!(
        value["selected_models"][0]["baseline_ref"],
        "MODEL-TREND-TEST-01"
    );
}

#[test]
fn model_elpm_prints_the_shared_report_and_partial_coverage() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "model",
        "elpm",
        "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        "cfg_elpm",
        "--timeframe",
        "5m",
    ]);
    assert_success(&output);
    let text = body(&output);
    assert!(
        text.contains("model_version: model:liquidation-pressure@2026-12-20"),
        "{text}"
    );
    assert!(text.contains("timeframe: 5m (300s)"), "{text}");
    assert!(text.contains("availability: available unavailable_reason=none coverage=partial reference_close=100 window=0..2 lookback=3"), "{text}");
    assert!(text.contains("grid: k_min=-10 k_max=10 anchor=100 multiplier=1.0025 price_scale=10000 mass_scale=100 boundaries=21 bins=20 hash=sha256:9999999999999999999999999999999999999999999999999999999999999999"), "{text}");
    assert!(text.contains("readings: 70"), "{text}");
    assert!(text.contains("reading_0=0"), "{text}");
    assert!(text.contains("out_of_range: 10"), "{text}");
    assert!(text.contains("out_of_range_9=25"), "{text}");
    assert!(text.contains("distribution: 1"), "{text}");
    assert!(
        text.contains("side=long leverage=5x price_bin_index=-3 pressure_mass_units=5"),
        "{text}"
    );
    let request = fixture.last_request();
    assert_eq!(request.path, "/model/elpm/report");
    assert_eq!(
        request.query.get("config_id").map(String::as_str),
        Some("cfg_elpm")
    );
    assert_eq!(
        request.query.get("timeframe").map(String::as_str),
        Some("5m")
    );
    assert!(!request.query.contains_key("bar"));
}

#[test]
fn model_elpm_prints_unavailable_bars_as_no_data_not_zero() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "model",
        "elpm",
        "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        "cfg_elpm",
        "--timeframe",
        "5m",
        "--bar",
        "0",
    ]);
    assert_success(&output);
    let text = body(&output);
    assert!(
        text.contains(
            "availability: unavailable unavailable_reason=window incomplete coverage=none reference_close=none"
        ),
        "{text}"
    );
    assert!(text.contains("reading_0=none"), "{text}");
    assert!(text.contains("out_of_range_9=none"), "{text}");
    assert!(text.contains("distribution: 0"), "{text}");
    assert_eq!(
        fixture.last_request().query.get("bar").map(String::as_str),
        Some("0")
    );
}

#[test]
fn model_elpm_json_round_trips_the_contract_view() {
    let fixture = Fixture::start();
    let output = fixture.run(&[
        "--json",
        "model",
        "elpm",
        "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        "cfg_elpm",
        "--timeframe",
        "1h",
    ]);
    assert_success(&output);
    let value: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("ELPM report JSON");
    assert_eq!(value["schema"], "quantrule.elpm-report/v1");
    assert_eq!(value["timeframe"], "1h");
    assert_eq!(value["distribution_coverage_code"], 2);
    assert_eq!(value["readings"].as_array().expect("readings").len(), 70);
    assert_eq!(value["distribution"][0]["pressure_mass_units"], "5");
}
