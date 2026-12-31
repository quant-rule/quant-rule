//! Scoped ELPM compute isolation and legacy-path regression tests.

use quantrule_data::{Candle, Timeframe};
use quantrule_model::input::{ElpmSettings, MarketStateConfig, TimeframeInput};
use quantrule_model::run::ModelRun;
use quantrule_model::scope::ComputeScope;

fn candles(count: usize) -> Vec<Candle> {
    (0..count)
        .map(|index| {
            let close = 100.0 + (index as f64 * 0.37).sin() * 1.5;
            Candle::new(
                index as u64,
                index as i64 * 300,
                close,
                close + 0.4,
                close - 0.4,
                close,
                Some(1.0 + (index % 5) as f64),
            )
            .expect("candle")
        })
        .collect()
}

fn settings() -> ElpmSettings {
    let lookbacks = [3; Timeframe::ALL.len()];
    ElpmSettings::new(-20, 20, 100.0, 1.0025, 10_000, 100, lookbacks).expect("settings")
}

fn config_with_elpm() -> MarketStateConfig {
    let mut config = MarketStateConfig::default();
    config.set_elpm(Some(settings()));
    config
}

#[test]
fn elpm_computes_only_for_the_bound_elpm_scope() {
    let candles = candles(30);
    let inputs = [TimeframeInput::new(300, &candles)];
    let config = config_with_elpm();

    let elpm_scope = ComputeScope::for_model("liquidity").expect("liquidity scope");
    assert!(elpm_scope.needs_elpm());
    let elpm_run = ModelRun::compute_scoped(&inputs, &config, &elpm_scope);
    let elpm_model = elpm_run.timeframe(300).expect("ELPM timeframe");
    assert_eq!(
        elpm_model.anchored_price_activity().map(<[_]>::len),
        Some(candles.len())
    );
    assert_eq!(
        elpm_model.elpm_outputs().map(<[_]>::len),
        Some(candles.len())
    );
    assert!(
        quantrule_model::timeframe::TimeframeModel::supports_reading_column(
            "liquidation_pressure_imbalance"
        )
    );
    assert!(
        elpm_model
            .reading_column("liquidation_pressure_abs_imbalance", candles.len() - 1)
            .is_some()
    );

    // A non-ELPM bound scope never computes ELPM, even with v5 settings.
    let trend_scope = ComputeScope::for_model("trend").expect("trend scope");
    assert!(!trend_scope.needs_elpm());
    let trend_run = ModelRun::compute_scoped(&inputs, &config, &trend_scope);
    let trend_model = trend_run.timeframe(300).expect("trend timeframe");
    assert!(trend_model.anchored_price_activity().is_none());
    assert!(trend_model.elpm_outputs().is_none());

    // The legacy full computation stays unchanged and never computes ELPM.
    let full_run = ModelRun::compute(&inputs, &config);
    let full_model = full_run.timeframe(300).expect("full timeframe");
    assert!(full_model.anchored_price_activity().is_none());
    assert!(full_model.elpm_outputs().is_none());
}

#[test]
fn existing_line_outputs_are_identical_with_and_without_elpm_settings() {
    let candles = candles(40);
    let inputs = [TimeframeInput::new(300, &candles)];
    let scope = ComputeScope::for_model("trend").expect("trend scope");
    let plain = MarketStateConfig::default();
    let with_elpm = config_with_elpm();
    let baseline = ModelRun::compute_scoped(&inputs, &plain, &scope);
    let extended = ModelRun::compute_scoped(&inputs, &with_elpm, &scope);
    assert_eq!(baseline, extended);

    let full_plain = ModelRun::compute(&inputs, &plain);
    let full_with_elpm = ModelRun::compute(&inputs, &with_elpm);
    assert_eq!(full_plain, full_with_elpm);
}

#[test]
fn elpm_scope_without_config_is_unavailable_not_zero() {
    let candles = candles(10);
    let inputs = [TimeframeInput::new(300, &candles)];
    let scope = ComputeScope::for_model("liquidity").expect("liquidity scope");
    let run = ModelRun::compute_scoped(&inputs, &MarketStateConfig::default(), &scope);
    let model = run.timeframe(300).expect("timeframe");
    assert!(model.anchored_price_activity().is_none());
    assert!(model.elpm_outputs().is_none());
}
