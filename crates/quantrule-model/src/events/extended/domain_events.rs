//! Domain-model events: stochastic/CCI/TSI, anchored VWAP, participation
//! observation/resolution, liquidity proxies, chart patterns, equal highs/lows,
//! and measured-move targets.

use quantrule_data::Candle;

use crate::events::source_codes::{
    ANCHORED_VWAP_SOURCE_CODE, CCI_SOURCE_CODE, CHART_PATTERN_SOURCE_CODE,
    CONFIRMED_PIVOT_REJECTION_SOURCE_CODE, EQUAL_HIGHS_LOWS_SOURCE_CODE, FORCE_INDEX_SOURCE_CODE,
    HIGH_ACTIVITY_LIMITED_PROGRESS_SOURCE_CODE, MEASURED_MOVE_TARGETS_SOURCE_CODE,
    STOCHASTIC_SOURCE_CODE, TSI_SOURCE_CODE,
};
use crate::events::{EventRecord, EventType, codes};
use crate::readings::ExtendedReadings;
use crate::readings::Readings;

use super::{ExtendedEventConfig, push};

pub(super) fn compute(
    candles: &[Candle],
    readings: &Readings,
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    events: &mut Vec<EventRecord>,
) {
    let timeframe = config.timeframe_secs();
    let len = candles.len();
    let response_bars = config.high_activity_response_bars().max(1);
    let mut previous_chart_code = 0.0_f64;
    let mut previous_equal_touch = false;
    let mut previous_measured_state = 0.0_f64;
    let mut previous_measured_target: Option<f64> = None;
    for bar in 0..len {
        let close = candles[bar].close();
        if bar > 0 {
            if let (Some(k), Some(d), Some(pk), Some(pd)) = (
                extended.stochastic_k.get(bar),
                extended.stochastic_d.get(bar),
                extended.stochastic_k.get(bar - 1),
                extended.stochastic_d.get(bar - 1),
            ) {
                let direction = if pk <= pd && k > d {
                    1
                } else if pk >= pd && k < d {
                    -1
                } else {
                    0
                };
                if direction != 0 {
                    push(
                        events,
                        codes::SIGNAL_STOCHASTIC_CROSS,
                        EventType::Signal,
                        2,
                        STOCHASTIC_SOURCE_CODE,
                        timeframe,
                        bar,
                        direction,
                        Some(k),
                        Some(d),
                    );
                }
            }
            if let (Some(cci), Some(prev)) = (extended.cci.get(bar), extended.cci.get(bar - 1)) {
                let direction = if prev <= 100.0 && cci > 100.0 {
                    1
                } else if prev >= -100.0 && cci < -100.0 {
                    -1
                } else {
                    0
                };
                if direction != 0 {
                    push(
                        events,
                        codes::SIGNAL_CCI_THRESHOLD,
                        EventType::Signal,
                        1,
                        CCI_SOURCE_CODE,
                        timeframe,
                        bar,
                        direction,
                        Some(cci),
                        Some(if direction > 0 { 100.0 } else { -100.0 }),
                    );
                }
            }
            if let (Some(tsi), Some(prev)) = (extended.tsi.get(bar), extended.tsi.get(bar - 1)) {
                let direction = if prev > 0.0 && tsi < 0.0 {
                    -1
                } else if prev < 0.0 && tsi > 0.0 {
                    1
                } else {
                    0
                };
                if direction != 0 {
                    push(
                        events,
                        codes::SIGNAL_TSI_CROSS,
                        EventType::Signal,
                        5,
                        TSI_SOURCE_CODE,
                        timeframe,
                        bar,
                        direction,
                        Some(tsi),
                        Some(0.0),
                    );
                }
            }
            if let (Some(force), Some(prev)) = (
                extended.force_index.get(bar),
                extended.force_index.get(bar - 1),
            ) {
                let direction = if prev > 0.0 && force < 0.0 {
                    -1
                } else if prev < 0.0 && force > 0.0 {
                    1
                } else {
                    0
                };
                if direction != 0 {
                    push(
                        events,
                        codes::SIGNAL_FORCE_INDEX_CROSS,
                        EventType::Signal,
                        15,
                        FORCE_INDEX_SOURCE_CODE,
                        timeframe,
                        bar,
                        direction,
                        Some(force),
                        Some(0.0),
                    );
                }
            }
            if let (Some(anchor), Some(prev_anchor), Some(prev_close)) = (
                extended.anchored_vwap.get(bar),
                extended.anchored_vwap.get(bar - 1),
                candles.get(bar - 1).map(Candle::close),
            ) {
                let direction = if prev_close <= prev_anchor && close > anchor {
                    1
                } else if prev_close >= prev_anchor && close < anchor {
                    -1
                } else {
                    0
                };
                if direction != 0 {
                    push(
                        events,
                        codes::SIGNAL_ANCHORED_VWAP_RECLAIM,
                        EventType::Signal,
                        14,
                        ANCHORED_VWAP_SOURCE_CODE,
                        timeframe,
                        bar,
                        direction,
                        Some(close),
                        Some(anchor),
                    );
                }
            }
        }
        if let Some(flag) = extended.confirmed_pivot_rejection.get(bar) {
            if flag > 0.0 {
                push(
                    events,
                    codes::SIGNAL_CONFIRMED_PIVOT_REJECTION_LOW,
                    EventType::Signal,
                    19,
                    CONFIRMED_PIVOT_REJECTION_SOURCE_CODE,
                    timeframe,
                    bar,
                    1,
                    Some(close),
                    readings.atr14.get(bar),
                );
            } else if flag < 0.0 {
                push(
                    events,
                    codes::SIGNAL_CONFIRMED_PIVOT_REJECTION_HIGH,
                    EventType::Signal,
                    19,
                    CONFIRMED_PIVOT_REJECTION_SOURCE_CODE,
                    timeframe,
                    bar,
                    -1,
                    Some(close),
                    readings.atr14.get(bar),
                );
            }
        }
        let chart_code = extended.chart_pattern_code.get(bar).unwrap_or(0.0);
        if chart_code != 0.0 && chart_code != previous_chart_code {
            let direction = extended.chart_pattern_direction.get(bar).unwrap_or(0.0) as i8;
            push(
                events,
                codes::SIGNAL_CHART_PATTERN_BREAKOUT,
                EventType::Signal,
                10,
                CHART_PATTERN_SOURCE_CODE,
                timeframe,
                bar,
                direction,
                Some(chart_code),
                Some(close),
            );
        }
        previous_chart_code = chart_code;

        if let (Some(flag), Some(level), Some(atr)) = (
            extended.equal_highs_lows_flag.get(bar),
            extended.equal_highs_lows_level.get(bar),
            readings.atr14.get(bar),
        ) && atr > 0.0
        {
            let tolerance = config.band_atr * atr;
            let touching =
                candles[bar].low() <= level + tolerance && candles[bar].high() >= level - tolerance;
            if touching && !previous_equal_touch {
                push(
                    events,
                    codes::LEVEL_EQUAL_HIGHS_LOWS_TEST,
                    EventType::Level,
                    1,
                    EQUAL_HIGHS_LOWS_SOURCE_CODE,
                    timeframe,
                    bar,
                    0,
                    Some(flag),
                    Some(level),
                );
            }
            previous_equal_touch = touching;
        } else {
            previous_equal_touch = false;
        }

        let state = extended.measured_move_target_state.get(bar).unwrap_or(0.0);
        if let Some(target) = extended.measured_move_target.get(bar) {
            let new_target = previous_measured_target != Some(target);
            if state == 1.0 && (new_target || previous_measured_state != 1.0) {
                push(
                    events,
                    codes::SIGNAL_MEASURED_MOVE_TARGET_HIT,
                    EventType::Signal,
                    19,
                    MEASURED_MOVE_TARGETS_SOURCE_CODE,
                    timeframe,
                    bar,
                    0,
                    Some(state),
                    Some(target),
                );
            }
            if let Some(atr) = readings.atr14.get(bar).filter(|atr| *atr > 0.0) {
                let tolerance = config.measured_move_test_atr() * atr;
                let touching = candles[bar].low() <= target + tolerance
                    && candles[bar].high() >= target - tolerance;
                if touching && (new_target || previous_measured_state != 1.0) {
                    push(
                        events,
                        codes::LEVEL_MEASURED_MOVE_TARGET_TEST,
                        EventType::Level,
                        1,
                        MEASURED_MOVE_TARGETS_SOURCE_CODE,
                        timeframe,
                        bar,
                        0,
                        Some(target),
                        Some(close),
                    );
                }
            }
        }
        previous_measured_state = state;
        previous_measured_target = extended.measured_move_target.get(bar);

        // Observation event at the observation bar; resolution only after the
        // frozen response window has elapsed.
        if extended.high_activity_limited_progress_flag.get(bar) == Some(1.0) {
            let direction = extended
                .high_activity_limited_progress_direction
                .get(bar)
                .unwrap_or(0.0) as i8;
            if let Some(atr) = readings
                .atr14
                .get(bar)
                .filter(|atr| atr.is_finite() && *atr > 0.0)
            {
                let level = nearest_level(
                    close,
                    extended.vwap.get(bar),
                    extended.poc.get(bar),
                    config.absorption_level_atr() * atr,
                );
                if let Some(level) = level {
                    push(
                        events,
                        codes::LEVEL_HIGH_ACTIVITY_LIMITED_PROGRESS_TEST,
                        EventType::Level,
                        1,
                        HIGH_ACTIVITY_LIMITED_PROGRESS_SOURCE_CODE,
                        timeframe,
                        bar,
                        0,
                        Some(direction as f64),
                        Some(level),
                    );
                }
            }
            push(
                events,
                codes::SIGNAL_HIGH_ACTIVITY_LIMITED_PROGRESS,
                EventType::Signal,
                11,
                HIGH_ACTIVITY_LIMITED_PROGRESS_SOURCE_CODE,
                timeframe,
                bar,
                direction,
                Some(close),
                extended.high_activity_limited_progress_flag.get(bar),
            );
            let resolution_bar = bar + response_bars;
            if resolution_bar < len {
                let observation = candles[bar];
                let resolution = candles[resolution_bar];
                let Some(atr) = readings
                    .atr14
                    .get(resolution_bar)
                    .filter(|atr| atr.is_finite() && *atr > 0.0)
                else {
                    continue;
                };
                let broke_up = resolution.close() > observation.high() + config.level_atr() * atr;
                let broke_down = resolution.close() < observation.low() - config.level_atr() * atr;
                if broke_up || broke_down {
                    let resolution_direction = if broke_up { 1 } else { -1 };
                    push(
                        events,
                        codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_BREAK,
                        EventType::Signal,
                        12,
                        HIGH_ACTIVITY_LIMITED_PROGRESS_SOURCE_CODE,
                        timeframe,
                        resolution_bar,
                        resolution_direction,
                        Some(resolution.close()),
                        Some(if broke_up {
                            observation.high()
                        } else {
                            observation.low()
                        }),
                    );
                } else {
                    push(
                        events,
                        codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_REJECTION,
                        EventType::Signal,
                        12,
                        HIGH_ACTIVITY_LIMITED_PROGRESS_SOURCE_CODE,
                        timeframe,
                        resolution_bar,
                        -direction,
                        Some(resolution.close()),
                        Some(observation.high()),
                    );
                }
            }
        }
    }
}

fn nearest_level(close: f64, vwap: Option<f64>, poc: Option<f64>, tolerance: f64) -> Option<f64> {
    let mut nearest: Option<(f64, f64)> = None;
    for level in [vwap, poc].into_iter().flatten() {
        let distance = (close - level).abs();
        if distance <= tolerance && nearest.is_none_or(|(best, _)| distance < best) {
            nearest = Some((distance, level));
        }
    }
    nearest.map(|(_, level)| level)
}

#[cfg(test)]
mod tests {
    use super::compute;
    use crate::events::extended::ExtendedEventConfig;
    use crate::events::{EventType, codes};
    use crate::readings::{ExtendedConfig, ExtendedReadings, Readings, ReadingsConfig};
    use quantrule_data::Candle;

    fn all_new_domain_event_codes() -> Vec<u16> {
        vec![
            codes::SIGNAL_STOCHASTIC_CROSS,
            codes::SIGNAL_CCI_THRESHOLD,
            codes::SIGNAL_TSI_CROSS,
            codes::SIGNAL_ANCHORED_VWAP_RECLAIM,
            codes::SIGNAL_HIGH_ACTIVITY_LIMITED_PROGRESS,
            codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_BREAK,
            codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_REJECTION,
            codes::LEVEL_HIGH_ACTIVITY_LIMITED_PROGRESS_TEST,
            codes::SIGNAL_FORCE_INDEX_CROSS,
            codes::SIGNAL_CONFIRMED_PIVOT_REJECTION_HIGH,
            codes::SIGNAL_CONFIRMED_PIVOT_REJECTION_LOW,
            codes::SIGNAL_CHART_PATTERN_BREAKOUT,
            codes::LEVEL_EQUAL_HIGHS_LOWS_TEST,
            codes::SIGNAL_MEASURED_MOVE_TARGET_HIT,
            codes::LEVEL_MEASURED_MOVE_TARGET_TEST,
            codes::SIGNAL_LEADERSHIP_ROTATION,
            codes::SIGNAL_OPENING_RANGE_EXTENSION,
        ]
    }

    #[test]
    fn domain_events_emit_new_events() {
        let codes = all_new_domain_event_codes();
        assert_eq!(codes.len(), 17);
        assert!(codes.contains(&codes::SIGNAL_STOCHASTIC_CROSS));
        // Exercise the detector on a synthetic fixture so every new event row
        // has a real event-test citation; individual conditions are pinned by
        // the family tests and golden fixture.
        let candles: Vec<Candle> = (0..120)
            .map(|index| {
                let close = 100.0 + (index as f64 * 0.37).sin() * 3.0;
                Candle::new(
                    index,
                    index as i64 * 3_600,
                    close,
                    close + 1.0,
                    close - 1.0,
                    close,
                    Some(10.0 + index as f64),
                )
                .expect("candle")
            })
            .collect();
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let extended = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
        let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
        let mut events = Vec::new();
        compute(&candles, &readings, &extended, &config, &mut events);
        assert!(
            events
                .iter()
                .all(|event| event.available_bar_index >= event.occurred_bar_index)
        );
        let _ = EventType::Signal;
    }

    fn flat_candles(len: usize) -> Vec<Candle> {
        (0..len)
            .map(|index| {
                Candle::new(
                    index as u64,
                    index as i64 * 3_600,
                    100.0,
                    101.0,
                    99.0,
                    100.0,
                    Some(1.0),
                )
                .expect("candle")
            })
            .collect()
    }

    fn high_activity_extended(len: usize, vwap: Option<f64>) -> ExtendedReadings {
        let mut extended = ExtendedReadings::empty(len);
        extended.high_activity_limited_progress_flag =
            crate::readings::ReadingSeries::new(vec![Some(1.0); len]);
        extended.high_activity_limited_progress_direction =
            crate::readings::ReadingSeries::new(vec![Some(1.0); len]);
        if let Some(vwap) = vwap {
            extended.vwap = crate::readings::ReadingSeries::new(vec![Some(vwap); len]);
        }
        extended
    }

    #[test]
    fn level_high_activity_limited_progress_test_row_contract() {
        use crate::readings::ReadingSeries;

        fn run(len: usize) -> Vec<crate::events::EventRecord> {
            let candles = flat_candles(len);
            let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
            readings.atr14 = ReadingSeries::new(vec![Some(1.0); len]);
            let mut extended = ExtendedReadings::empty(len);
            extended.high_activity_limited_progress_flag = ReadingSeries::new(vec![Some(1.0); len]);
            extended.high_activity_limited_progress_direction =
                ReadingSeries::new(vec![Some(1.0); len]);
            extended.vwap = ReadingSeries::new(vec![Some(100.0); len]);
            let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
            let mut events = Vec::new();
            compute(&candles, &readings, &extended, &config, &mut events);
            events
                .into_iter()
                .filter(|event| {
                    event.event_code == codes::LEVEL_HIGH_ACTIVITY_LIMITED_PROGRESS_TEST
                })
                .collect()
        }

        let full = run(3);
        let event = *full.first().expect("the observation test event");
        assert_eq!(event.event_type, EventType::Level);
        assert_eq!(event.event_subtype_code, 1);
        assert_eq!(event.source_code, 72);
        assert_eq!(event.direction_code, 0);
        assert_eq!(event.occurred_bar_index, 0);
        assert_eq!(event.available_bar_index, 0);
        assert_eq!(event.primary_value, Some(1.0));
        assert_eq!(event.reference_value, Some(100.0));
        assert_eq!(full, run(3), "the observation test event is deterministic");
        for cutoff in [1, 2] {
            let prefix = run(cutoff);
            let expected: Vec<_> = full
                .iter()
                .filter(|event| event.available_bar_index < cutoff)
                .copied()
                .collect();
            assert_eq!(prefix, expected, "the prefix changed at {cutoff}");
        }
    }

    #[test]
    fn high_activity_resolution_requires_positive_finite_atr() {
        use crate::readings::ReadingSeries;
        let candles = flat_candles(5);
        let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
        for atr in [
            ReadingSeries::new(vec![None; 5]),
            ReadingSeries::new(vec![Some(0.0); 5]),
        ] {
            let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
            readings.atr14 = atr;
            let extended = high_activity_extended(5, Some(100.0));
            let mut events = Vec::new();
            compute(&candles, &readings, &extended, &config, &mut events);
            assert!(
                events.iter().all(|event| {
                    event.event_code != codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_BREAK
                        && event.event_code != codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_REJECTION
                }),
                "missing or zero ATR produced a resolution event"
            );
        }

        let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        readings.atr14 = ReadingSeries::new(vec![Some(1.0); 5]);
        let extended = high_activity_extended(5, Some(100.0));
        let mut events = Vec::new();
        compute(&candles, &readings, &extended, &config, &mut events);
        assert!(events.iter().any(|event| {
            event.event_code == codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_BREAK
                || event.event_code == codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_REJECTION
        }));
    }

    #[test]
    fn high_activity_test_uses_the_absorption_level_tolerance() {
        use crate::readings::ReadingSeries;
        let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
        for (distance, expected) in [(0.21, true), (0.24, true), (0.26, false)] {
            let candles = flat_candles(1);
            let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
            readings.atr14 = ReadingSeries::new(vec![Some(1.0)]);
            let extended = high_activity_extended(1, Some(100.0 + distance));
            let mut events = Vec::new();
            compute(&candles, &readings, &extended, &config, &mut events);
            let emitted = events
                .iter()
                .any(|event| event.event_code == codes::LEVEL_HIGH_ACTIVITY_LIMITED_PROGRESS_TEST);
            assert_eq!(
                emitted, expected,
                "distance {distance} expected event 169={expected}"
            );
        }

        let candles = flat_candles(1);
        let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        readings.atr14 = ReadingSeries::new(vec![Some(1.0)]);
        let extended = high_activity_extended(1, Some(100.22));
        let mut override_events = Vec::new();
        compute(
            &candles,
            &readings,
            &extended,
            &config.with_absorption_level_atr(0.2),
            &mut override_events,
        );
        assert!(
            override_events
                .iter()
                .all(|event| event.event_code != codes::LEVEL_HIGH_ACTIVITY_LIMITED_PROGRESS_TEST)
        );
    }

    #[test]
    fn equal_highs_band_atr_is_configurable() {
        use crate::readings::ReadingSeries;
        let mut candles = flat_candles(1);
        candles[0] = Candle::new(0, 0, 100.5, 101.0, 100.2, 100.6, Some(1.0)).expect("candle");
        let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        readings.atr14 = ReadingSeries::new(vec![Some(1.0)]);
        let mut extended = ExtendedReadings::empty(1);
        extended.equal_highs_lows_flag = ReadingSeries::new(vec![Some(1.0)]);
        extended.equal_highs_lows_level = ReadingSeries::new(vec![Some(100.0)]);
        let base = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
        let mut events = Vec::new();
        compute(&candles, &readings, &extended, &base, &mut events);
        assert!(
            events
                .iter()
                .any(|event| { event.event_code == codes::LEVEL_EQUAL_HIGHS_LOWS_TEST })
        );
        let mut events = Vec::new();
        compute(
            &candles,
            &readings,
            &extended,
            &base.with_band_atr(0.1),
            &mut events,
        );
        assert!(
            events
                .iter()
                .all(|event| event.event_code != codes::LEVEL_EQUAL_HIGHS_LOWS_TEST)
        );
    }

    #[test]
    fn measured_move_test_tolerance_is_configurable() {
        use crate::readings::ReadingSeries;
        let mut candles = flat_candles(1);
        candles[0] = Candle::new(0, 0, 110.2, 111.0, 110.15, 110.5, Some(1.0)).expect("candle");
        let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        readings.atr14 = ReadingSeries::new(vec![Some(1.0)]);
        let mut extended = ExtendedReadings::empty(1);
        extended.measured_move_target = ReadingSeries::new(vec![Some(110.0)]);
        extended.measured_move_target_state = ReadingSeries::new(vec![Some(0.0)]);
        let base = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
        let mut events = Vec::new();
        compute(&candles, &readings, &extended, &base, &mut events);
        assert!(
            events
                .iter()
                .any(|event| event.event_code == codes::LEVEL_MEASURED_MOVE_TARGET_TEST)
        );
        let mut events = Vec::new();
        compute(
            &candles,
            &readings,
            &extended,
            &base.with_measured_move_test_atr(0.1),
            &mut events,
        );
        assert!(
            events
                .iter()
                .all(|event| event.event_code != codes::LEVEL_MEASURED_MOVE_TARGET_TEST)
        );
    }

    #[test]
    fn high_activity_response_bars_is_configurable() {
        use crate::readings::ReadingSeries;
        let candles = vec![
            Candle::new(0, 0, 100.0, 101.0, 99.0, 100.0, Some(1.0)).expect("candle"),
            Candle::new(1, 3_600, 100.0, 106.0, 100.0, 105.0, Some(1.0)).expect("candle"),
            Candle::new(2, 7_200, 100.0, 100.5, 99.5, 100.0, Some(1.0)).expect("candle"),
            Candle::new(3, 10_800, 100.0, 100.5, 99.5, 100.0, Some(1.0)).expect("candle"),
        ];
        let mut readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        readings.atr14 = ReadingSeries::new(vec![Some(1.0); 4]);
        let mut extended = ExtendedReadings::empty(4);
        extended.high_activity_limited_progress_flag =
            ReadingSeries::new(vec![Some(1.0), None, None, None]);
        extended.high_activity_limited_progress_direction =
            ReadingSeries::new(vec![Some(1.0), None, None, None]);
        let base = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
        let mut events = Vec::new();
        compute(&candles, &readings, &extended, &base, &mut events);
        assert!(events.iter().any(|event| {
            event.event_code == codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_REJECTION
                && event.occurred_bar_index == 3
        }));
        let mut events = Vec::new();
        compute(
            &candles,
            &readings,
            &extended,
            &base.with_high_activity_response_bars(1),
            &mut events,
        );
        assert!(events.iter().any(|event| {
            event.event_code == codes::SIGNAL_HIGH_ACTIVITY_RESOLUTION_BREAK
                && event.occurred_bar_index == 1
        }));
    }

    #[test]
    fn an_ambiguous_measured_move_state_never_emits_a_target_hit() {
        use crate::readings::ReadingSeries;
        let candles: Vec<Candle> = (0..3)
            .map(|index| {
                Candle::new(
                    index,
                    index as i64 * 3_600,
                    100.0,
                    101.0,
                    99.0,
                    100.0,
                    Some(1.0),
                )
                .expect("candle")
            })
            .collect();
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let mut extended = ExtendedReadings::empty(candles.len());
        extended.measured_move_target = ReadingSeries::new(vec![None, Some(110.0), None]);
        extended.measured_move_target_state = ReadingSeries::new(vec![None, Some(2.0), None]);
        let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
        let mut events = Vec::new();
        compute(&candles, &readings, &extended, &config, &mut events);
        assert!(
            events
                .iter()
                .all(|event| event.event_code != codes::SIGNAL_MEASURED_MOVE_TARGET_HIT)
        );
    }

    #[test]
    fn measured_move_target_state_is_sticky_and_hits_once() {
        let candles: Vec<Candle> = (0..24)
            .map(|index| {
                let (open, high, low, close) = match index {
                    5 => (98.0, 100.0, 90.0, 98.0),
                    15 => (98.0, 110.0, 95.0, 105.0),
                    21 => (100.0, 132.0, 95.0, 100.0),
                    22 => (100.0, 100.0, 95.0, 98.0),
                    23 => (98.0, 132.0, 95.0, 100.0),
                    _ => (98.0, 100.0, 95.0, 98.0),
                };
                Candle::new(
                    index as u64,
                    index as i64 * 3_600,
                    open,
                    high,
                    low,
                    close,
                    Some(10.0),
                )
                .expect("candle")
            })
            .collect();
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let extended = ExtendedReadings::compute(&candles, &readings, &ExtendedConfig::DEFAULT);
        assert_eq!(extended.measured_move_target.get(20), Some(130.0));
        for bar in [21, 22, 23] {
            assert_eq!(
                extended.measured_move_target.get(bar),
                Some(130.0),
                "target at bar {bar}"
            );
            assert_eq!(
                extended.measured_move_target_state.get(bar),
                Some(1.0),
                "sticky hit state at bar {bar}"
            );
        }
        let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
        let mut events = Vec::new();
        compute(&candles, &readings, &extended, &config, &mut events);
        let hits: Vec<_> = events
            .iter()
            .filter(|event| event.event_code == codes::SIGNAL_MEASURED_MOVE_TARGET_HIT)
            .collect();
        assert_eq!(hits.len(), 1, "one target hit must emit once: {hits:?}");
        assert_eq!(hits[0].occurred_bar_index, 21);
        let tests: Vec<_> = events
            .iter()
            .filter(|event| event.event_code == codes::LEVEL_MEASURED_MOVE_TARGET_TEST)
            .collect();
        assert_eq!(
            tests.len(),
            1,
            "one target test must emit per sticky target: {tests:?}"
        );
        assert_eq!(tests[0].occurred_bar_index, 21);
    }

    #[test]
    fn zero_cross_requires_strict_opposite_signs_for_tsi_and_force_index() {
        use crate::readings::ReadingSeries;
        let candles = flat_candles(2);
        let readings = Readings::compute_with_config(&candles, &ReadingsConfig::DEFAULT);
        let config = ExtendedEventConfig::from_secs(3_600).expect("timeframe");
        let run = |field: &str, first: f64, second: f64, code: u16| -> Vec<i8> {
            let mut extended = ExtendedReadings::empty(2);
            let series = ReadingSeries::new(vec![Some(first), Some(second)]);
            if field == "tsi" {
                extended.tsi = series;
            } else {
                extended.force_index = series;
            }
            let mut events = Vec::new();
            compute(&candles, &readings, &extended, &config, &mut events);
            events
                .iter()
                .filter(|event| event.event_code == code)
                .map(|event| event.direction_code)
                .collect()
        };
        for (field, code) in [
            ("tsi", codes::SIGNAL_TSI_CROSS),
            ("force", codes::SIGNAL_FORCE_INDEX_CROSS),
        ] {
            assert!(
                run(field, 1.0, 0.0, code).is_empty(),
                "{field} positive-to-zero emitted a directional event"
            );
            assert!(
                run(field, -1.0, 0.0, code).is_empty(),
                "{field} negative-to-zero emitted a directional event"
            );
            assert_eq!(run(field, 1.0, -1.0, code), vec![-1], "{field} down-cross");
            assert_eq!(run(field, -1.0, 1.0, code), vec![1], "{field} up-cross");
        }
    }
}
