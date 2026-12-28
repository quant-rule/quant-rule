//! Focused tests for the diagnostic `level.balance_price_test` event.

use super::*;

#[test]
fn balance_price_test_requires_an_approach_tolerance_and_close_back() {
    let len = 30;
    let mut candles = flat_candles();
    candles[28] = candle(28, 100.0, 101.0, 99.0, 100.5, 10.0);
    candles[29] = candle(29, 100.0, 101.0, 99.7, 100.4, 10.0);
    let mut readings = Readings::compute(&candles);
    readings.atr14 = ReadingSeries::new(vec![Some(2.0); len]);
    let mut extended = ExtendedReadings::empty(len);
    extended.poc = series_at(len, &[(29, 100.0)]);
    extended.balance_price = series_at(len, &[(28, 100.0), (29, 100.0)]);
    let mut events = Vec::new();
    profile_events(
        &candles,
        &readings,
        &extended,
        &event_config(),
        29,
        &mut events,
    );
    let event = events
        .iter()
        .find(|event| event.event_code == codes::LEVEL_BALANCE_PRICE_TEST)
        .expect("upper test event");
    assert_eq!(event.event_type, EventType::Level);
    assert_eq!(event.event_subtype_code, 1);
    assert_eq!(event.source_code, 20);
    assert_eq!(event.occurred_bar_index, 29);
    assert_eq!(event.available_bar_index, 29);
    assert_eq!(event.direction_code, 1);
    assert_eq!(event.primary_value, Some(100.4));
    assert_eq!(event.reference_value, Some(100.0));

    // Mirror: approach from below, high within tolerance, close below.
    candles[28] = candle(28, 100.0, 101.0, 99.0, 99.5, 10.0);
    candles[29] = candle(29, 100.0, 100.3, 99.0, 99.6, 10.0);
    let mut readings = Readings::compute(&candles);
    readings.atr14 = ReadingSeries::new(vec![Some(2.0); len]);
    let mut events = Vec::new();
    profile_events(
        &candles,
        &readings,
        &extended,
        &event_config(),
        29,
        &mut events,
    );
    let event = events
        .iter()
        .find(|event| event.event_code == codes::LEVEL_BALANCE_PRICE_TEST)
        .expect("lower test event");
    assert_eq!(event.direction_code, -1);
    assert_eq!(event.primary_value, Some(99.6));

    // Outside tolerance, no cross back, missing ATR, or equality emit nothing.
    let cases = [
        (candle(29, 100.0, 101.0, 99.4, 100.4, 10.0), Some(2.0)),
        (candle(29, 100.0, 101.0, 99.9, 100.0, 10.0), Some(2.0)),
        (candle(29, 100.0, 101.0, 99.9, 100.4, 10.0), None),
        (candle(29, 100.0, 101.0, 99.0, 99.0, 10.0), Some(2.0)),
    ];
    for (probe, atr) in cases {
        let mut candles = flat_candles();
        candles[28] = candle(28, 100.0, 101.0, 99.0, 100.0, 10.0);
        candles[29] = probe;
        let mut readings = Readings::compute(&candles);
        readings.atr14 = ReadingSeries::new(vec![atr; len]);
        let mut events = Vec::new();
        profile_events(
            &candles,
            &readings,
            &extended,
            &event_config(),
            29,
            &mut events,
        );
        assert!(
            events
                .iter()
                .all(|event| event.event_code != codes::LEVEL_BALANCE_PRICE_TEST),
            "non-test bar emitted: {events:?}"
        );
    }
}
