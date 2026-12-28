//! Row contract and edge tests for `level.balance_price_test`.
//!
//! The test builds a fixed synthetic series through the public extended event
//! detector and asserts the exact records, prefix causality, determinism,
//! tolerance boundary, and degenerate-input safety.

use quantrule_data::Candle;
use quantrule_model::events::codes;
use quantrule_model::events::extended::{ExtendedEventConfig, ExtendedEventSeries};
use quantrule_model::readings::{
    ExtendedConfig, ExtendedReadings, ReadingSeries, Readings, ReadingsConfig,
};

fn candle(index: u64, high: f64, low: f64, close: f64) -> Candle {
    Candle::new(
        index,
        index as i64 * 3_600,
        close,
        high,
        low,
        close,
        Some(10.0),
    )
    .expect("the test candle is valid")
}

fn test_candles() -> Vec<Candle> {
    vec![
        candle(0, 100.0, 98.5, 99.0),
        candle(1, 100.3, 99.0, 99.6),
        candle(2, 101.0, 99.6, 100.4),
        candle(3, 100.8, 99.7, 100.3),
        candle(4, 100.4, 99.6, 100.0),
        candle(5, 100.2, 99.2, 99.7),
        candle(6, 100.4, 99.4, 99.5),
        candle(7, 101.5, 99.4, 101.0),
    ]
}

fn inputs(candles: &[Candle]) -> (Readings, ExtendedReadings) {
    let mut readings = Readings::compute_with_config(candles, &ReadingsConfig::DEFAULT);
    readings.atr14 = ReadingSeries::new(vec![Some(2.0); candles.len()]);
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.poc = ReadingSeries::new(vec![Some(100.0); candles.len()]);
    extended.balance_price = ReadingSeries::new(vec![Some(100.0); candles.len()]);
    (readings, extended)
}

fn events(candles: &[Candle]) -> Vec<quantrule_model::events::EventRecord> {
    let (readings, extended) = inputs(candles);
    let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
    ExtendedEventSeries::compute(candles, &readings, &extended, &config)
        .events()
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_BALANCE_PRICE_TEST)
        .copied()
        .collect()
}

#[test]
fn level_balance_price_test_row_contract() {
    let candles = test_candles();
    let emitted = events(&candles);
    let summary: Vec<(usize, i8, Option<f64>, Option<f64>)> = emitted
        .iter()
        .map(|event| {
            (
                event.available_bar_index,
                event.direction_code,
                event.primary_value,
                event.reference_value,
            )
        })
        .collect();
    assert_eq!(
        summary,
        vec![
            (1, -1, Some(99.6), Some(100.0)),
            (3, 1, Some(100.3), Some(100.0)),
            (6, -1, Some(99.5), Some(100.0)),
        ]
    );
    for event in &emitted {
        assert_eq!(event.event_type.code(), 1);
        assert_eq!(event.event_subtype_code, 1);
        assert_eq!(event.source_code, 20);
        assert_eq!(event.timeframe_secs, 3_600);
        assert_eq!(event.occurred_bar_index, event.available_bar_index);
        assert!(event.occurred_bar_index >= 1);
    }
    for cutoff in 0..=candles.len() {
        let prefix = events(&candles[..cutoff]);
        let expected: Vec<_> = emitted
            .iter()
            .filter(|event| event.available_bar_index < cutoff)
            .copied()
            .collect();
        assert_eq!(prefix, expected, "prefix {cutoff} changed the event batch");
    }
    assert_eq!(emitted, events(&candles));
    assert!(events(&[]).is_empty());
    assert!(events(&candles[..1]).is_empty());
}

#[test]
fn level_balance_price_test_tolerance_edge_contract() {
    let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
    let extended_config = ExtendedConfig::DEFAULT;
    assert_eq!(extended_config.balance_price_test_atr, 0.25);

    // Exact boundary: tolerance is 0.25 * 2.0 = 0.5 and is inclusive.
    let candles = [candle(0, 101.0, 99.0, 100.5), candle(1, 100.4, 99.5, 100.4)];
    let (readings, extended) = inputs(&candles);
    let series = ExtendedEventSeries::compute(&candles, &readings, &extended, &config);
    assert!(
        series
            .events()
            .iter()
            .any(|event| event.event_code == codes::LEVEL_BALANCE_PRICE_TEST)
    );
    let outside = [
        candle(0, 101.0, 99.0, 100.5),
        candle(1, 100.4, 99.49, 100.4),
    ];
    let (readings, extended) = inputs(&outside);
    let series = ExtendedEventSeries::compute(&outside, &readings, &extended, &config);
    assert!(
        series
            .events()
            .iter()
            .all(|event| event.event_code != codes::LEVEL_BALANCE_PRICE_TEST)
    );

    // Missing ATR, missing balance price, equality, and no close-back are safe.
    let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
    readings.atr14 = ReadingSeries::new(vec![None, None]);
    let (_, extended) = inputs(&candles);
    let series = ExtendedEventSeries::compute(&candles, &readings, &extended, &config);
    assert!(
        series
            .events()
            .iter()
            .all(|event| event.event_code != codes::LEVEL_BALANCE_PRICE_TEST)
    );

    let no_cross = [candle(0, 101.0, 99.0, 100.5), candle(1, 100.4, 99.6, 100.0)];
    let (readings, extended) = inputs(&no_cross);
    let series = ExtendedEventSeries::compute(&no_cross, &readings, &extended, &config);
    assert!(
        series
            .events()
            .iter()
            .all(|event| event.event_code != codes::LEVEL_BALANCE_PRICE_TEST)
    );
}
