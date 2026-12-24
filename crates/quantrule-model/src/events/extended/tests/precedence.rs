//! VWAP overlap precedence tests.

use super::super::{ExtendedEventConfig, codes, vwap_events};

use super::{candle, series_at};

use crate::readings::ExtendedReadings;
use quantrule_data::Candle;

#[test]
fn vwap_precedence_suppresses_only_the_lower_priority_overlap() {
    let config = ExtendedEventConfig::from_secs(3600).expect("timeframe");

    // A reclaim is a cross with history: reclaim wins over level.vwap_cross.
    let mut candles: Vec<Candle> = (0..7)
        .map(|index| candle(index, 99.0, 99.5, 98.5, 99.0, 10.0))
        .collect();
    candles.push(candle(7, 99.0, 101.5, 98.5, 101.0, 10.0));
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.vwap = series_at(
        candles.len(),
        &(0..candles.len()).map(|i| (i, 100.0)).collect::<Vec<_>>(),
    );
    let mut events = Vec::new();
    vwap_events(
        &candles,
        &extended,
        &config,
        7,
        candles[7],
        Some(1.0),
        &mut events,
    );
    let emitted: Vec<u16> = events.iter().map(|event| event.event_code).collect();
    assert!(emitted.contains(&codes::SIGNAL_VWAP_RECLAIM), "{emitted:?}");
    assert!(!emitted.contains(&codes::LEVEL_VWAP_CROSS), "{emitted:?}");
    assert!(
        !emitted.contains(&codes::SIGNAL_VWAP_REJECTION),
        "{emitted:?}"
    );
    assert!(!emitted.contains(&codes::LEVEL_VWAP_BREAK), "{emitted:?}");

    // A crossed bar whose wick also pierces VWAP publishes cross, not rejection.
    let candles = vec![
        candle(0, 99.0, 99.5, 97.5, 98.0, 10.0),
        candle(1, 99.0, 101.0, 98.5, 100.5, 10.0),
    ];
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.vwap = series_at(candles.len(), &[(0, 100.0), (1, 100.0)]);
    let mut events = Vec::new();
    vwap_events(
        &candles,
        &extended,
        &config,
        1,
        candles[1],
        Some(1.0),
        &mut events,
    );
    let emitted: Vec<u16> = events.iter().map(|event| event.event_code).collect();
    assert!(emitted.contains(&codes::LEVEL_VWAP_CROSS), "{emitted:?}");
    assert!(
        !emitted.contains(&codes::SIGNAL_VWAP_REJECTION),
        "{emitted:?}"
    );

    // A rejection at a non-crossing bar suppresses the level break on that bar.
    let candles = vec![
        candle(0, 96.0, 97.0, 94.0, 95.0, 10.0),
        candle(1, 96.0, 101.0, 94.0, 95.0, 10.0),
    ];
    let mut extended = ExtendedReadings::empty(candles.len());
    extended.vwap = series_at(candles.len(), &[(0, 100.0), (1, 100.0)]);
    let mut events = Vec::new();
    vwap_events(
        &candles,
        &extended,
        &config,
        1,
        candles[1],
        Some(1.0),
        &mut events,
    );
    let emitted: Vec<u16> = events.iter().map(|event| event.event_code).collect();
    assert!(
        emitted.contains(&codes::SIGNAL_VWAP_REJECTION),
        "{emitted:?}"
    );
    assert!(!emitted.contains(&codes::LEVEL_VWAP_BREAK), "{emitted:?}");
    assert!(!emitted.contains(&codes::LEVEL_VWAP_CROSS), "{emitted:?}");
}
