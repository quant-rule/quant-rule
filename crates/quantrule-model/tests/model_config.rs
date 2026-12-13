//! Per-timeframe model configuration tests.

use quantrule_data::{Candle, Timeframe};
use quantrule_model::input::{MarketStateConfig, TimeframeInput};
use quantrule_model::readings::ReadingsConfig;
use quantrule_model::timeframe::TimeframeModel;

fn candles() -> Vec<Candle> {
    (0..30)
        .map(|index| {
            let close = 100.0 + index as f64;
            Candle::new(
                index as u64,
                index as i64 * 60,
                close,
                close + 1.0,
                close - 1.0,
                close,
                Some(10.0),
            )
            .expect("the test candle is valid")
        })
        .collect()
}

#[test]
fn a_timeframe_override_changes_only_that_timeframe() {
    let candles = candles();
    let default = MarketStateConfig::default();
    let mut configured = MarketStateConfig::default();
    configured.set_readings(Timeframe::M5, ReadingsConfig::new(3, 5, 8, 2, 3, 4));

    let input_m5 = TimeframeInput {
        timeframe_secs: u64::from(Timeframe::M5.seconds()),
        candles: &candles,
    };
    let input_m15 = TimeframeInput {
        timeframe_secs: u64::from(Timeframe::M15.seconds()),
        candles: &candles,
    };

    let default_m5 = TimeframeModel::compute(&input_m5, &default).expect("M5 computes");
    let configured_m5 = TimeframeModel::compute(&input_m5, &configured).expect("M5 computes");
    let default_m15 = TimeframeModel::compute(&input_m15, &default).expect("M15 computes");
    let configured_m15 = TimeframeModel::compute(&input_m15, &configured).expect("M15 computes");

    assert_eq!(default_m5.bar(2).expect("bar 2").readings.ema20, None);
    assert!(
        configured_m5
            .bar(2)
            .expect("bar 2")
            .readings
            .ema20
            .is_some()
    );
    assert!(
        configured_m5
            .bar(2)
            .expect("bar 2")
            .readings
            .rsi14
            .is_some()
    );
    assert_eq!(configured_m15, default_m15);
}

#[test]
fn an_unconfigured_timeframe_uses_the_default_readings() {
    let config = MarketStateConfig::default();
    let readings = config.readings_for(u64::from(Timeframe::H4.seconds()));
    assert_eq!(readings, ReadingsConfig::default());
    assert!(!config.is_overridden(Timeframe::H4));
}

#[test]
fn the_default_config_publishes_macd() {
    let candles = candles();
    let input = TimeframeInput {
        timeframe_secs: u64::from(Timeframe::M5.seconds()),
        candles: &candles,
    };
    let model = TimeframeModel::compute(&input, &MarketStateConfig::default()).expect("M5");
    assert!(
        model.macd().line.get(29).is_some(),
        "the default config disabled MACD"
    );
}

#[test]
fn a_reading_override_rebuilds_the_ema_pairs() {
    let mut config = MarketStateConfig::default();
    config.set_readings(Timeframe::M5, ReadingsConfig::new(3, 5, 8, 2, 3, 4));
    assert_eq!(
        config
            .events_for(u64::from(Timeframe::M5.seconds()))
            .signal
            .ema_pairs,
        [(3, 5), (5, 8), (3, 8)]
    );
}

#[test]
fn a_null_scalar_reading_carries_its_reason() {
    use quantrule_model::kernel::UnavailableReason;

    let candles = candles();
    let config = MarketStateConfig::default();
    let input = TimeframeInput {
        timeframe_secs: u64::from(Timeframe::M5.seconds()),
        candles: &candles,
    };
    let model = TimeframeModel::compute(&input, &config).expect("M5 computes");
    let bar = model.bar(2).expect("bar 2");
    assert_eq!(bar.readings.ema200, None);
    assert_eq!(
        bar.readings.unavailable_reasons.ema200,
        Some(UnavailableReason::InsufficientBars)
    );
    assert_eq!(bar.readings.rsi14, None);
    assert_eq!(
        bar.readings.unavailable_reasons.rsi14,
        Some(UnavailableReason::InsufficientBars)
    );
    assert_eq!(bar.readings.adx, None);
    assert_eq!(
        bar.readings.unavailable_reasons.adx,
        Some(UnavailableReason::InsufficientBars)
    );
    assert_eq!(bar.readings.di_plus, None);
    assert_eq!(
        bar.readings.unavailable_reasons.di_plus,
        Some(UnavailableReason::InsufficientBars)
    );
    assert_eq!(bar.readings.di_minus, None);
    assert_eq!(
        bar.readings.unavailable_reasons.di_minus,
        Some(UnavailableReason::InsufficientBars)
    );
    let present = model.bar(29).expect("bar 29");
    assert!(present.readings.rsi14.is_some());
    assert_eq!(present.readings.unavailable_reasons.rsi14, None);
}

#[test]
fn a_zero_volume_baseline_is_an_invalid_denominator() {
    use quantrule_model::kernel::UnavailableReason;

    let candles: Vec<Candle> = (0..30)
        .map(|index| {
            Candle::new(
                index as u64,
                index as i64 * 60,
                100.0,
                101.0,
                99.0,
                100.0,
                Some(0.0),
            )
            .expect("the test candle is valid")
        })
        .collect();
    let config = MarketStateConfig::default();
    let input = TimeframeInput {
        timeframe_secs: u64::from(Timeframe::M5.seconds()),
        candles: &candles,
    };
    let model = TimeframeModel::compute(&input, &config).expect("M5 computes");
    let bar = model.bar(29).expect("bar 29");
    assert_eq!(bar.readings.rvol20, None);
    assert_eq!(
        bar.readings.unavailable_reasons.rvol20,
        Some(UnavailableReason::InvalidDenominator)
    );
}

#[test]
fn a_flat_family_reports_an_invalid_denominator() {
    use quantrule_model::kernel::UnavailableReason;

    let candles: Vec<Candle> = (0..60)
        .map(|index| {
            Candle::new(
                index as u64,
                index as i64 * 60,
                100.0,
                100.0,
                100.0,
                100.0,
                Some(10.0),
            )
            .expect("the test candle is valid")
        })
        .collect();
    let config = MarketStateConfig::default();
    let input = TimeframeInput {
        timeframe_secs: u64::from(Timeframe::M5.seconds()),
        candles: &candles,
    };
    let model = TimeframeModel::compute(&input, &config).expect("M5 computes");
    let bar = model.bar(40).expect("bar 40");

    assert_eq!(bar.readings.rsi14, None);
    assert_eq!(
        bar.readings.unavailable_reasons.rsi14,
        Some(UnavailableReason::InvalidDenominator)
    );
    assert_eq!(bar.readings.adx, None);
    assert_eq!(
        bar.readings.unavailable_reasons.adx,
        Some(UnavailableReason::InvalidDenominator)
    );
    assert_eq!(bar.readings.di_plus, None);
    assert_eq!(
        bar.readings.unavailable_reasons.di_plus,
        Some(UnavailableReason::InvalidDenominator)
    );
    assert_eq!(bar.readings.di_minus, None);
    assert_eq!(
        bar.readings.unavailable_reasons.di_minus,
        Some(UnavailableReason::InvalidDenominator)
    );
}
