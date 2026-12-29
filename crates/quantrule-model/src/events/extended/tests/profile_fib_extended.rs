//! Row-level construct tests for the extended volume-profile and Fibonacci
//! events introduced by the range-aware profile and multi-leg Fibonacci change.

use super::*;
use crate::events::extended::{ExtendedEventConfig, ExtendedEventSeries};
use crate::readings::{ExtendedConfig, ExtendedReadings, ReadingSeries, Readings};
use quantrule_data::Candle;

fn flat(index: usize) -> Candle {
    candle(index as u64, 100.0, 101.0, 99.0, 100.0, 10.0)
}

fn flat_candles(len: usize) -> Vec<Candle> {
    (0..len).map(flat).collect()
}

fn computing(candles: &[Candle], edit: impl FnOnce(&mut ExtendedReadings)) -> Vec<EventRecord> {
    computing_with_readings(candles, |_| {}, edit)
}

fn computing_with_readings(
    candles: &[Candle],
    edit_readings: impl FnOnce(&mut Readings),
    edit: impl FnOnce(&mut ExtendedReadings),
) -> Vec<EventRecord> {
    let mut readings = Readings::compute(candles);
    let mut extended = ExtendedReadings::compute(candles, &readings, &ExtendedConfig::DEFAULT);
    edit_readings(&mut readings);
    edit(&mut extended);
    let config = ExtendedEventConfig::from_secs(300).expect("timeframe");
    ExtendedEventSeries::compute(candles, &readings, &extended, &config)
        .events()
        .to_vec()
}

fn set_fib_active(extended: &mut ExtendedReadings, first: usize, last: usize) {
    let len = extended.fib_leg_state.len();
    let mut state: Vec<Option<f64>> = vec![None; len];
    let mut direction: Vec<Option<f64>> = vec![None; len];
    let mut low: Vec<Option<f64>> = vec![None; len];
    let mut high: Vec<Option<f64>> = vec![None; len];
    let mut origin: Vec<Option<f64>> = vec![None; len];
    let mut l236: Vec<Option<f64>> = vec![None; len];
    let mut l382: Vec<Option<f64>> = vec![None; len];
    let mut l500: Vec<Option<f64>> = vec![None; len];
    let mut l618: Vec<Option<f64>> = vec![None; len];
    let mut l786: Vec<Option<f64>> = vec![None; len];
    let mut l1272: Vec<Option<f64>> = vec![None; len];
    let mut l1618: Vec<Option<f64>> = vec![None; len];
    let mut l2618: Vec<Option<f64>> = vec![None; len];
    for bar in first..=last {
        state[bar] = Some(1.0);
        direction[bar] = Some(1.0);
        low[bar] = Some(90.0);
        high[bar] = Some(110.0);
        origin[bar] = Some(90.0);
        l236[bar] = Some(105.28);
        l382[bar] = Some(102.36);
        l500[bar] = Some(100.0);
        l618[bar] = Some(97.64);
        l786[bar] = Some(94.28);
        l1272[bar] = Some(115.44);
        l1618[bar] = Some(122.36);
        l2618[bar] = Some(142.36);
    }
    extended.fib_leg_state = ReadingSeries::new(state);
    extended.fib_direction = ReadingSeries::new(direction);
    extended.fib_low = ReadingSeries::new(low);
    extended.fib_high = ReadingSeries::new(high);
    extended.fib_origin = ReadingSeries::new(origin);
    extended.fib_236 = ReadingSeries::new(l236);
    extended.fib_382 = ReadingSeries::new(l382);
    extended.fib_500 = ReadingSeries::new(l500);
    extended.fib_618 = ReadingSeries::new(l618);
    extended.fib_786 = ReadingSeries::new(l786);
    extended.fib_1272 = ReadingSeries::new(l1272);
    extended.fib_1618 = ReadingSeries::new(l1618);
    extended.fib_2618 = ReadingSeries::new(l2618);
    extended.fib_leg_ids = vec![None; len];
    extended.fib_leg_directions = vec![None; len];
    extended.fib_leg_origins = vec![None; len];
    for bar in first..=last {
        extended.fib_leg_ids[bar] = Some(1);
        extended.fib_leg_directions[bar] = Some(1);
        extended.fib_leg_origins[bar] = Some(90.0);
    }
}

fn series(len: usize, pairs: &[(usize, f64)]) -> ReadingSeries {
    let mut values = vec![None; len];
    for (bar, value) in pairs {
        values[*bar] = Some(*value);
    }
    ReadingSeries::new(values)
}

fn has(events: &[EventRecord], code: u16) -> bool {
    events.iter().any(|event| event.event_code == code)
}

fn acceptance_events() -> Vec<EventRecord> {
    let mut candles = flat_candles(20);
    candles[16] = candle(16, 95.0, 96.0, 94.0, 95.0, 10.0);
    candles[17] = candle(17, 101.0, 102.0, 100.0, 101.0, 10.0);
    candles[18] = candle(18, 102.0, 103.0, 101.0, 102.0, 10.0);
    computing(&candles, |extended| {
        extended.vah = series(20, &[(16, 100.0), (17, 100.0), (18, 100.0)]);
        extended.val = series(20, &[(16, 90.0), (17, 90.0), (18, 90.0)]);
        extended.session_profile_vah = series(20, &[(16, 95.0), (17, 95.0), (18, 95.0)]);
        extended.session_profile_val = series(20, &[(16, 85.0), (17, 85.0), (18, 85.0)]);
        extended.profile_session_ids = (0..20)
            .map(|bar| ((16..=18).contains(&bar)).then_some(1))
            .collect();
    })
}

fn node_events() -> Vec<EventRecord> {
    let mut candles = flat_candles(20);
    candles[16] = candle(16, 100.0, 101.0, 99.0, 100.0, 10.0);
    candles[17] = candle(17, 100.0, 100.5, 90.0, 98.0, 10.0);
    computing(&candles, |extended| {
        extended.profile_hvn_nearest = series(20, &[(17, 100.0)]);
        extended.profile_lvn_nearest = series(20, &[(17, 95.0)]);
        extended.session_profile_poc = series(20, &[(17, 98.0)]);
        extended.session_profile_vah = series(20, &[(16, 101.0), (17, 101.0)]);
        extended.session_profile_val = series(20, &[(16, 99.0), (17, 99.0)]);
        extended.naked_poc_tests = vec![(17, 97.0)];
        extended.profile_session_ids = (0..20)
            .map(|bar| ((16..=17).contains(&bar)).then_some(1))
            .collect();
    })
}

fn fib_edit(len: usize, extended: &mut ExtendedReadings) {
    extended.fib_leg_state = series(len, &[(14, 1.0), (15, 1.0), (16, 1.0), (17, 1.0)]);
    extended.fib_direction = series(len, &[(14, 1.0), (15, 1.0), (16, 1.0), (17, 1.0)]);
    extended.fib_low = series(len, &[(14, 10.0), (15, 10.0), (16, 10.0), (17, 10.0)]);
    extended.fib_high = series(len, &[(14, 20.0), (15, 20.0), (16, 20.0), (17, 20.0)]);
    extended.fib_origin = series(len, &[(14, 10.0), (15, 10.0), (16, 10.0), (17, 10.0)]);
    extended.fib_236 = series(len, &[(14, 17.64), (15, 17.64), (16, 17.64), (17, 17.64)]);
    extended.fib_382 = series(len, &[(14, 16.18), (15, 16.18), (16, 16.18), (17, 16.18)]);
    extended.fib_500 = series(len, &[(14, 15.0), (15, 15.0), (16, 15.0), (17, 15.0)]);
    extended.fib_618 = series(len, &[(14, 13.82), (15, 13.82), (16, 13.82), (17, 13.82)]);
    extended.fib_786 = series(len, &[(14, 12.14), (15, 12.14), (16, 12.14), (17, 12.14)]);
    extended.fib_1272 = series(len, &[(14, 22.72), (15, 22.72), (16, 22.72), (17, 22.72)]);
    extended.fib_1618 = series(len, &[(14, 26.18), (15, 26.18), (16, 26.18), (17, 26.18)]);
    extended.fib_2618 = series(len, &[(14, 36.18), (15, 36.18), (16, 36.18), (17, 36.18)]);
    extended.fib_leg_ids = (0..len)
        .map(|bar| ((14..=17).contains(&bar)).then_some(1))
        .collect();
    extended.fib_leg_directions = (0..len)
        .map(|bar| ((14..=17).contains(&bar)).then_some(1))
        .collect();
    extended.fib_leg_origins = (0..len)
        .map(|bar| ((14..=17).contains(&bar)).then_some(10.0))
        .collect();
}

fn fib_reaction_candles() -> Vec<Candle> {
    let mut candles = flat_candles(20);
    candles[15] = candle(15, 15.0, 16.0, 14.0, 15.0, 10.0);
    candles[16] = candle(16, 15.2, 16.0, 14.0, 15.5, 10.0);
    candles
}

fn reaction_events() -> Vec<EventRecord> {
    let candles = fib_reaction_candles();
    computing(&candles, |extended| fib_edit(20, extended))
}

fn break_events() -> Vec<EventRecord> {
    let mut candles = fib_reaction_candles();
    candles[16] = candle(16, 10.0, 11.0, 9.0, 10.0, 10.0);
    computing(&candles, |extended| fib_edit(20, extended))
}

fn fib_lifecycle_events() -> Vec<EventRecord> {
    let mut candles = fib_reaction_candles();
    candles[16] = candle(16, 10.0, 11.0, 9.0, 10.0, 10.0);
    candles[17] = candle(17, 10.0, 11.0, 9.0, 10.0, 10.0);
    computing(&candles, |extended| {
        fib_edit(20, extended);
        extended.fib_1272 = series(20, &[(14, 100.0), (15, 100.0), (16, 100.0), (17, 100.0)]);
        extended.fib_confluence_price = series(20, &[(15, 15.0), (16, 15.0)]);
        extended.fib_confluence_count = series(20, &[(15, 3.0), (16, 3.0)]);
        extended.fib_leg_state = series(20, &[(14, 1.0), (15, 1.0), (16, 2.0), (17, 2.0)]);
        extended.fib_direction = series(20, &[(14, 1.0), (15, 1.0)]);
    })
}

#[test]
fn profile_acceptance_events_require_two_consecutive_closes() {
    let events = acceptance_events();
    assert!(has(&events, codes::SIGNAL_PROFILE_VA_ACCEPTANCE));
    assert!(has(&events, codes::SIGNAL_PROFILE_SESSION_VA_ACCEPTANCE));
    let acceptance: Vec<_> = events
        .iter()
        .filter(|event| event.event_code == codes::SIGNAL_PROFILE_VA_ACCEPTANCE)
        .collect();
    assert_eq!(acceptance.len(), 1);
    assert_eq!(acceptance[0].available_bar_index, 18);
}

#[test]
fn profile_va_acceptance_row_contract() {
    assert!(has(
        &acceptance_events(),
        codes::SIGNAL_PROFILE_VA_ACCEPTANCE
    ));
}

#[test]
fn profile_session_va_acceptance_row_contract() {
    assert!(has(
        &acceptance_events(),
        codes::SIGNAL_PROFILE_SESSION_VA_ACCEPTANCE
    ));
}

#[test]
fn profile_node_session_and_naked_events_construct() {
    let events = node_events();
    assert!(has(&events, codes::LEVEL_PROFILE_HVN_TEST));
    assert!(has(&events, codes::LEVEL_PROFILE_LVN_TEST));
    assert!(has(&events, codes::LEVEL_PROFILE_SESSION_POC_TEST));
    assert!(has(&events, codes::LEVEL_PROFILE_SESSION_VA_BREAK));
    assert!(has(&events, codes::LEVEL_PROFILE_NAKED_POC_TEST));
}

#[test]
fn profile_hvn_test_row_contract() {
    assert!(has(&node_events(), codes::LEVEL_PROFILE_HVN_TEST));
}

#[test]
fn profile_lvn_test_row_contract() {
    assert!(has(&node_events(), codes::LEVEL_PROFILE_LVN_TEST));
}

#[test]
fn profile_session_poc_test_row_contract() {
    assert!(has(&node_events(), codes::LEVEL_PROFILE_SESSION_POC_TEST));
}

#[test]
fn profile_session_va_break_row_contract() {
    assert!(has(&node_events(), codes::LEVEL_PROFILE_SESSION_VA_BREAK));
}

#[test]
fn profile_naked_poc_test_row_contract() {
    assert!(has(&node_events(), codes::LEVEL_PROFILE_NAKED_POC_TEST));
}

#[test]
fn fib_reaction_and_break_events_construct_with_confirmation_bar() {
    let reaction = reaction_events();
    assert!(has(&reaction, codes::LEVEL_FIB_TEST));
    let reaction_event = reaction
        .iter()
        .find(|event| event.event_code == codes::SIGNAL_FIB_REACTION)
        .expect("reaction");
    assert_eq!(reaction_event.occurred_bar_index, 15);
    assert_eq!(reaction_event.available_bar_index, 16);
    assert!(has(&break_events(), codes::LEVEL_FIB_BREAK));
}

#[test]
fn fib_reaction_row_contract() {
    assert!(has(&reaction_events(), codes::SIGNAL_FIB_REACTION));
}

#[test]
fn fib_break_row_contract() {
    assert!(has(&break_events(), codes::LEVEL_FIB_BREAK));
}

#[test]
fn fib_extension_confluence_and_invalidation_events_construct() {
    let events = fib_lifecycle_events();
    assert!(has(&events, codes::LEVEL_FIB_EXTENSION_TEST));
    assert!(has(&events, codes::LEVEL_FIB_CONFLUENCE_TEST));
    assert!(has(&events, codes::LEVEL_FIB_INVALIDATION));
}

#[test]
fn fib_extension_test_row_contract() {
    assert!(has(
        &fib_lifecycle_events(),
        codes::LEVEL_FIB_EXTENSION_TEST
    ));
}

#[test]
fn fib_invalidation_row_contract() {
    assert!(has(&fib_lifecycle_events(), codes::LEVEL_FIB_INVALIDATION));
}

#[test]
fn fib_confluence_test_row_contract() {
    assert!(has(
        &fib_lifecycle_events(),
        codes::LEVEL_FIB_CONFLUENCE_TEST
    ));
}

#[test]
fn profile_acceptance_requires_an_available_inside_close() {
    let mut candles = flat_candles(20);
    candles[16] = candle(16, 85.0, 86.0, 84.0, 85.0, 10.0);
    candles[17] = candle(17, 101.0, 102.0, 100.0, 101.0, 10.0);
    candles[18] = candle(18, 102.0, 103.0, 101.0, 102.0, 10.0);
    let below_both = computing(&candles, |extended| {
        extended.vah = series(20, &[(16, 100.0), (17, 100.0), (18, 100.0)]);
        extended.val = series(20, &[(16, 90.0), (17, 90.0), (18, 90.0)]);
        extended.session_profile_vah = series(20, &[(16, 95.0), (17, 95.0), (18, 95.0)]);
        extended.session_profile_val = series(20, &[(16, 90.0), (17, 90.0), (18, 90.0)]);
    });
    assert!(!has(&below_both, codes::SIGNAL_PROFILE_VA_ACCEPTANCE));
    assert!(!has(
        &below_both,
        codes::SIGNAL_PROFILE_SESSION_VA_ACCEPTANCE
    ));

    let missing_prior = computing(&candles, |extended| {
        extended.vah = series(20, &[(17, 100.0), (18, 100.0)]);
        extended.val = series(20, &[(17, 90.0), (18, 90.0)]);
        extended.session_profile_vah = series(20, &[(17, 95.0), (18, 95.0)]);
        extended.session_profile_val = series(20, &[(17, 90.0), (18, 90.0)]);
    });
    assert!(!has(&missing_prior, codes::SIGNAL_PROFILE_VA_ACCEPTANCE));
    assert!(!has(
        &missing_prior,
        codes::SIGNAL_PROFILE_SESSION_VA_ACCEPTANCE
    ));
}

#[test]
fn profile_poc_test_rearms_only_after_leaving_the_band() {
    let mut candles = flat_candles(22);
    candles[16] = candle(16, 100.0, 101.0, 99.5, 100.0, 10.0);
    candles[17] = candle(17, 100.0, 101.0, 99.5, 100.0, 10.0);
    candles[18] = candle(18, 120.0, 121.0, 119.5, 120.0, 10.0);
    candles[19] = candle(19, 100.0, 101.0, 99.5, 100.0, 10.0);
    candles[20] = candle(20, 100.0, 101.0, 99.5, 100.0, 10.0);
    candles[21] = candle(21, 120.0, 121.0, 119.5, 120.0, 10.0);
    let events = computing(&candles, |extended| {
        extended.poc = series(
            22,
            &[
                (16, 100.0),
                (17, 100.0),
                (18, 100.0),
                (19, 100.0),
                (20, 100.0),
                (21, 100.0),
            ],
        );
    });
    let bars: Vec<usize> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_PROFILE_POC_TEST)
        .map(|event| event.available_bar_index)
        .collect();
    assert_eq!(bars, vec![16, 19]);
}

#[test]
fn profile_atr_dependent_tests_are_suppressed_when_atr_is_missing() {
    let mut candles = flat_candles(20);
    candles[17] = candle(17, 100.0, 101.0, 99.0, 100.0, 10.0);
    let events = computing_with_readings(
        &candles,
        |readings| {
            readings.atr14 = ReadingSeries::new(vec![None; 20]);
        },
        |extended| {
            extended.poc = series(20, &[(17, 100.0)]);
            extended.profile_hvn_nearest = series(20, &[(17, 100.0)]);
            extended.profile_lvn_nearest = series(20, &[(17, 100.0)]);
            extended.session_profile_poc = series(20, &[(17, 100.0)]);
        },
    );
    for code in [
        codes::LEVEL_PROFILE_POC_TEST,
        codes::LEVEL_PROFILE_HVN_TEST,
        codes::LEVEL_PROFILE_LVN_TEST,
        codes::LEVEL_PROFILE_SESSION_POC_TEST,
    ] {
        assert!(
            !events.iter().any(|event| event.event_code == code),
            "missing ATR emitted code {code}"
        );
    }
}

#[test]
fn profile_session_va_break_requires_inside_prior_close() {
    let mut candles = flat_candles(20);
    candles[16] = candle(16, 85.0, 86.0, 84.0, 85.0, 10.0);
    candles[17] = candle(17, 101.0, 102.0, 100.0, 101.0, 10.0);
    let events = computing(&candles, |extended| {
        extended.session_profile_vah = series(20, &[(16, 95.0), (17, 95.0)]);
        extended.session_profile_val = series(20, &[(16, 90.0), (17, 90.0)]);
    });
    assert!(!has(&events, codes::LEVEL_PROFILE_SESSION_VA_BREAK));
}

#[test]
fn fibonacci_invalidation_is_recorded_once_per_leg_identity() {
    let events = computing(&flat_candles(20), |extended| {
        extended.fib_leg_state = series(20, &[(14, 2.0), (15, 2.0), (16, 2.0)]);
        extended.fib_leg_ids = vec![None; 20];
        extended.fib_leg_directions = vec![None; 20];
        extended.fib_leg_origins = vec![None; 20];
        extended.fib_leg_ids[14] = Some(1);
        extended.fib_leg_ids[15] = Some(1);
        extended.fib_leg_ids[16] = Some(2);
        extended.fib_leg_directions[14] = Some(1);
        extended.fib_leg_directions[15] = Some(1);
        extended.fib_leg_directions[16] = Some(-1);
        extended.fib_leg_origins[14] = Some(90.0);
        extended.fib_leg_origins[15] = Some(90.0);
        extended.fib_leg_origins[16] = Some(110.0);
    });
    let invalidations: Vec<_> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_FIB_INVALIDATION)
        .collect();
    assert_eq!(invalidations.len(), 2);
    assert_eq!(invalidations[0].available_bar_index, 14);
    assert_eq!(invalidations[0].direction_code, -1);
    assert_eq!(invalidations[0].reference_value, Some(90.0));
    assert_eq!(invalidations[1].available_bar_index, 16);
    assert_eq!(invalidations[1].direction_code, 1);
    assert_eq!(invalidations[1].reference_value, Some(110.0));
}

#[test]
fn fibonacci_confluence_test_is_neutral_and_rearms_after_leaving() {
    let events = computing(&flat_candles(22), |extended| {
        set_fib_active(extended, 14, 21);
        extended.fib_confluence_price = series(
            22,
            &[
                (14, 100.0),
                (15, 100.0),
                (16, 100.0),
                (18, 100.0),
                (19, 100.0),
            ],
        );
        extended.fib_confluence_count =
            series(22, &[(14, 2.0), (15, 2.0), (16, 2.0), (18, 2.0), (19, 2.0)]);
    });
    let tests: Vec<_> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_FIB_CONFLUENCE_TEST)
        .collect();
    assert_eq!(tests.len(), 2);
    assert_eq!(tests[0].available_bar_index, 14);
    assert_eq!(tests[1].available_bar_index, 18);
    assert!(tests.iter().all(|event| event.direction_code == 0));
    assert!(tests.iter().all(|event| event.reference_code == Some(2)));
}

fn fib_reaction_fixture() -> Vec<Candle> {
    let mut candles = flat_candles(22);
    candles[14] = candle(14, 103.0, 104.0, 102.0, 103.0, 10.0);
    candles[15] = candle(15, 100.0, 101.0, 99.0, 100.0, 10.0);
    candles[16] = candle(16, 100.05, 101.0, 99.0, 100.05, 10.0);
    candles[17] = candle(17, 100.05, 101.0, 99.0, 100.05, 10.0);
    candles[18] = candle(18, 101.5, 102.0, 100.5, 101.5, 10.0);
    candles
}

#[test]
fn fibonacci_reaction_is_available_on_the_last_window_bar() {
    let events = computing(&fib_reaction_fixture(), |extended| {
        set_fib_active(extended, 14, 21);
    });
    let reaction = events
        .iter()
        .find(|event| event.event_code == codes::SIGNAL_FIB_REACTION)
        .expect("reaction");
    assert_eq!(reaction.occurred_bar_index, 15);
    assert_eq!(reaction.available_bar_index, 18);
    assert_eq!(reaction.reference_code, Some(500));
}

#[test]
fn fibonacci_invalidation_cancels_open_reaction_episodes() {
    let events = computing(&fib_reaction_fixture(), |extended| {
        set_fib_active(extended, 14, 21);
        extended.fib_leg_state = series(
            22,
            &[
                (14, 1.0),
                (15, 1.0),
                (16, 2.0),
                (17, 2.0),
                (18, 2.0),
                (19, 2.0),
                (20, 2.0),
                (21, 2.0),
            ],
        );
    });
    assert!(
        !events
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_FIB_REACTION)
    );
    assert!(has(&events, codes::LEVEL_FIB_INVALIDATION));
}

#[test]
fn fibonacci_atr_tests_are_suppressed_when_atr_is_missing_but_invalidation_still_emits() {
    let events = computing_with_readings(
        &fib_reaction_fixture(),
        |readings| {
            readings.atr14 = ReadingSeries::new(vec![None; 22]);
        },
        |extended| {
            set_fib_active(extended, 14, 21);
            extended.fib_confluence_price = series(22, &[(15, 100.0), (16, 100.0)]);
            extended.fib_confluence_count = series(22, &[(15, 2.0), (16, 2.0)]);
            extended.fib_leg_state = series(
                22,
                &[
                    (14, 1.0),
                    (15, 1.0),
                    (16, 2.0),
                    (17, 2.0),
                    (18, 2.0),
                    (19, 2.0),
                    (20, 2.0),
                    (21, 2.0),
                ],
            );
        },
    );
    for code in [
        codes::LEVEL_FIB_TEST,
        codes::LEVEL_FIB_EXTENSION_TEST,
        codes::LEVEL_FIB_CONFLUENCE_TEST,
        codes::SIGNAL_FIB_REACTION,
        codes::LEVEL_FIB_BREAK,
    ] {
        assert!(
            !events.iter().any(|event| event.event_code == code),
            "missing ATR emitted code {code}"
        );
    }
    assert!(has(&events, codes::LEVEL_FIB_INVALIDATION));
}

#[test]
fn profile_vah_test_rearms_after_the_previous_high_leaves_the_band() {
    let mut candles = flat_candles(22);
    candles[15] = candle(15, 100.0, 101.5, 99.5, 100.0, 10.0);
    candles[16] = candle(16, 100.0, 100.0, 99.5, 100.0, 10.0);
    candles[17] = candle(17, 100.0, 100.0, 99.5, 100.0, 10.0);
    candles[18] = candle(18, 100.0, 102.0, 99.5, 100.0, 10.0);
    candles[19] = candle(19, 100.0, 100.0, 99.5, 100.0, 10.0);
    let events = computing(&candles, |extended| {
        extended.vah = series(
            22,
            &[
                (14, 100.0),
                (15, 100.0),
                (16, 100.0),
                (17, 100.0),
                (18, 100.0),
                (19, 100.0),
            ],
        );
    });
    let bars: Vec<usize> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_PROFILE_VAH_TEST)
        .map(|event| event.available_bar_index)
        .collect();
    assert_eq!(bars, vec![16, 19]);
}

#[test]
fn profile_val_test_rearms_after_the_previous_low_leaves_the_band() {
    let mut candles = flat_candles(22);
    candles[15] = candle(15, 100.0, 100.5, 98.5, 100.0, 10.0);
    candles[16] = candle(16, 100.0, 100.5, 100.0, 100.0, 10.0);
    candles[17] = candle(17, 100.0, 100.5, 100.0, 100.0, 10.0);
    candles[18] = candle(18, 100.0, 100.5, 98.0, 100.0, 10.0);
    candles[19] = candle(19, 100.0, 100.5, 100.0, 100.0, 10.0);
    let events = computing(&candles, |extended| {
        extended.val = series(
            22,
            &[
                (14, 100.0),
                (15, 100.0),
                (16, 100.0),
                (17, 100.0),
                (18, 100.0),
                (19, 100.0),
            ],
        );
    });
    let bars: Vec<usize> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_PROFILE_VAL_TEST)
        .map(|event| event.available_bar_index)
        .collect();
    assert_eq!(bars, vec![16, 19]);
}

fn session_ids(len: usize, pairs: &[(usize, u64)]) -> Vec<Option<u64>> {
    let mut ids = vec![None; len];
    for (bar, id) in pairs {
        ids[*bar] = Some(*id);
    }
    ids
}

#[test]
fn profile_node_and_session_tests_rearm_only_after_leaving() {
    let mut candles = flat_candles(22);
    let touch = |index: usize| candle(index as u64, 100.0, 101.0, 99.5, 100.0, 10.0);
    let outside = |index: usize| candle(index as u64, 120.0, 121.0, 119.5, 120.0, 10.0);
    candles[16] = touch(16);
    candles[17] = touch(17);
    candles[18] = outside(18);
    candles[19] = touch(19);
    candles[20] = touch(20);
    candles[21] = outside(21);
    let events = computing(&candles, |extended| {
        extended.profile_hvn_nearest = series(
            22,
            &[
                (16, 100.2),
                (17, 100.2),
                (18, 100.2),
                (19, 100.2),
                (20, 100.2),
                (21, 100.2),
            ],
        );
        extended.profile_lvn_nearest = series(
            22,
            &[
                (16, 99.6),
                (17, 99.6),
                (18, 99.6),
                (19, 99.6),
                (20, 99.6),
                (21, 99.6),
            ],
        );
        extended.session_profile_poc = series(
            22,
            &[
                (16, 99.8),
                (17, 99.8),
                (18, 99.8),
                (19, 99.8),
                (20, 99.8),
                (21, 99.8),
            ],
        );
        extended.profile_session_ids = session_ids(
            22,
            &[
                (14, 1),
                (15, 1),
                (16, 1),
                (17, 1),
                (18, 1),
                (19, 1),
                (20, 1),
                (21, 1),
            ],
        );
    });
    for code in [
        codes::LEVEL_PROFILE_HVN_TEST,
        codes::LEVEL_PROFILE_LVN_TEST,
        codes::LEVEL_PROFILE_SESSION_POC_TEST,
    ] {
        let bars: Vec<usize> = events
            .iter()
            .filter(|event| event.event_code == code)
            .map(|event| event.available_bar_index)
            .collect();
        assert_eq!(bars, vec![16, 19], "code {code}");
    }
}

#[test]
fn profile_session_va_break_does_not_cross_session_boundary() {
    let mut candles = flat_candles(20);
    candles[14] = candle(14, 100.0, 101.0, 99.0, 100.0, 10.0);
    candles[15] = candle(15, 110.0, 111.0, 109.0, 110.0, 10.0);
    let events = computing(&candles, |extended| {
        extended.session_profile_vah = series(20, &[(14, 110.0), (15, 100.0)]);
        extended.session_profile_val = series(20, &[(14, 90.0), (15, 90.0)]);
        extended.profile_session_ids = session_ids(20, &[(14, 1), (15, 2)]);
    });
    assert!(!has(&events, codes::LEVEL_PROFILE_SESSION_VA_BREAK));
}

#[test]
fn profile_session_poc_test_rearms_at_new_session() {
    let candles = flat_candles(20);
    let events = computing(&candles, |extended| {
        extended.session_profile_poc = series(20, &[(14, 100.0), (15, 100.0)]);
        extended.profile_session_ids = session_ids(20, &[(14, 1), (15, 2)]);
    });
    let bars: Vec<usize> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_PROFILE_SESSION_POC_TEST)
        .map(|event| event.available_bar_index)
        .collect();
    assert!(bars.contains(&15));
}

#[test]
fn profile_session_va_acceptance_has_no_inside_close_requirement() {
    let mut candles = flat_candles(20);
    candles[14] = candle(14, 120.0, 121.0, 119.0, 120.0, 10.0);
    candles[15] = candle(15, 101.0, 102.0, 100.0, 101.0, 10.0);
    candles[16] = candle(16, 102.0, 103.0, 101.0, 102.0, 10.0);
    let events = computing(&candles, |extended| {
        extended.session_profile_vah = series(20, &[(14, 100.0), (15, 100.0), (16, 100.0)]);
        extended.session_profile_val = series(20, &[(14, 90.0), (15, 90.0), (16, 90.0)]);
        extended.profile_session_ids = session_ids(20, &[(14, 0), (15, 1), (16, 1)]);
    });
    let acceptance: Vec<_> = events
        .iter()
        .filter(|event| event.event_code == codes::SIGNAL_PROFILE_SESSION_VA_ACCEPTANCE)
        .collect();
    assert_eq!(acceptance.len(), 1);
    assert_eq!(acceptance[0].available_bar_index, 16);
}

#[test]
fn profile_session_va_acceptance_emits_once_per_streak_and_rearms() {
    let mut candles = flat_candles(22);
    for (bar, close) in [
        (14, 101.0),
        (15, 102.0),
        (16, 103.0),
        (17, 95.0),
        (18, 101.0),
        (19, 102.0),
        (20, 103.0),
        (21, 95.0),
    ] {
        candles[bar] = candle(bar as u64, close, close + 1.0, close - 1.0, close, 10.0);
    }
    let events = computing(&candles, |extended| {
        extended.session_profile_vah =
            series(22, &(14..=21).map(|bar| (bar, 100.0)).collect::<Vec<_>>());
        extended.session_profile_val =
            series(22, &(14..=21).map(|bar| (bar, 90.0)).collect::<Vec<_>>());
        extended.profile_session_ids =
            session_ids(22, &(14..=21).map(|bar| (bar, 1)).collect::<Vec<_>>());
    });
    let bars: Vec<usize> = events
        .iter()
        .filter(|event| event.event_code == codes::SIGNAL_PROFILE_SESSION_VA_ACCEPTANCE)
        .map(|event| event.available_bar_index)
        .collect();
    assert_eq!(bars, vec![15, 19]);
}

#[test]
fn profile_session_va_acceptance_does_not_span_sessions() {
    let mut candles = flat_candles(20);
    candles[15] = candle(15, 101.0, 102.0, 100.0, 101.0, 10.0);
    candles[16] = candle(16, 102.0, 103.0, 101.0, 102.0, 10.0);
    let events = computing(&candles, |extended| {
        extended.session_profile_vah = series(20, &[(15, 100.0), (16, 100.0)]);
        extended.session_profile_val = series(20, &[(15, 90.0), (16, 90.0)]);
        extended.profile_session_ids = session_ids(20, &[(15, 1), (16, 2)]);
    });
    assert!(!has(&events, codes::SIGNAL_PROFILE_SESSION_VA_ACCEPTANCE));
}

fn override_fib_legs(extended: &mut ExtendedReadings, len: usize, ids: &[(usize, u64)]) {
    extended.fib_leg_ids = (0..len)
        .map(|bar| {
            ids.iter()
                .find(|(index, _)| *index == bar)
                .map(|(_, id)| *id)
        })
        .collect();
    extended.fib_leg_directions = (0..len)
        .map(|bar| (14..=17).contains(&bar).then_some(1))
        .collect();
    extended.fib_leg_origins = (0..len)
        .map(|bar| (14..=17).contains(&bar).then_some(10.0))
        .collect();
}

#[test]
fn fibonacci_leg_supersession_resets_open_episodes_and_rearms() {
    let candles = fib_reaction_candles();
    let events = computing(&candles, |extended| {
        fib_edit(20, extended);
        override_fib_legs(extended, 20, &[(14, 1), (15, 1), (16, 2), (17, 2)]);
    });
    let reactions: Vec<_> = events
        .iter()
        .filter(|event| event.event_code == codes::SIGNAL_FIB_REACTION)
        .collect();
    assert!(!reactions.iter().any(|event| event.occurred_bar_index == 15));
    assert!(reactions.iter().any(|event| event.occurred_bar_index == 16));
    assert!(
        events
            .iter()
            .any(|event| event.event_code == codes::LEVEL_FIB_TEST
                && event.available_bar_index == 16)
    );
}

#[test]
fn fibonacci_supersession_is_not_an_invalidation_event() {
    let events = computing(&fib_reaction_candles(), |extended| {
        fib_edit(20, extended);
        override_fib_legs(extended, 20, &[(14, 1), (15, 1), (16, 2), (17, 2)]);
    });
    assert!(!has(&events, codes::LEVEL_FIB_INVALIDATION));
}

#[test]
fn fibonacci_invalidation_then_new_leg_emits_once_per_leg() {
    let mut candles = fib_reaction_candles();
    candles[16] = candle(16, 10.0, 11.0, 9.0, 10.0, 10.0);
    candles[17] = candle(17, 11.0, 12.0, 10.5, 11.0, 10.0);
    candles[18] = candle(18, 9.0, 10.0, 8.5, 9.0, 10.0);
    let events = computing(&candles, |extended| {
        fib_edit(20, extended);
        extended.fib_leg_state =
            series(20, &[(14, 1.0), (15, 1.0), (16, 2.0), (17, 1.0), (18, 2.0)]);
        override_fib_legs(extended, 20, &[(14, 1), (15, 1), (16, 1), (17, 2), (18, 2)]);
    });
    let invalidations: Vec<_> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_FIB_INVALIDATION)
        .collect();
    assert_eq!(invalidations.len(), 2);
    assert_eq!(invalidations[0].available_bar_index, 16);
    assert_eq!(invalidations[1].available_bar_index, 18);
}

#[test]
fn fibonacci_break_is_suppressed_after_invalidation() {
    let mut candles = fib_reaction_candles();
    candles[16] = candle(16, 10.0, 11.0, 9.0, 10.0, 10.0);
    let events = computing(&candles, |extended| {
        fib_edit(20, extended);
        extended.fib_leg_state = series(20, &[(14, 1.0), (15, 1.0), (16, 2.0), (17, 2.0)]);
    });
    assert!(has(&events, codes::LEVEL_FIB_INVALIDATION));
    assert!(!has(&events, codes::LEVEL_FIB_BREAK));
}

#[test]
fn fibonacci_reaction_is_not_emitted_after_the_window() {
    let mut candles = flat_candles(22);
    candles[14] = candle(14, 111.0, 112.0, 110.0, 111.0, 10.0);
    candles[15] = candle(15, 100.0, 100.5, 99.5, 100.0, 10.0);
    for (index, slot) in candles.iter_mut().enumerate().take(19).skip(16) {
        *slot = candle(index as u64, 100.0, 100.5, 99.5, 100.0, 10.0);
    }
    candles[19] = candle(19, 101.0, 101.5, 100.5, 101.0, 10.0);
    let events = computing(&candles, |extended| {
        set_fib_active(extended, 14, 21);
    });
    assert!(
        events
            .iter()
            .any(|event| event.event_code == codes::LEVEL_FIB_TEST
                && event.available_bar_index == 15)
    );
    assert!(!has(&events, codes::SIGNAL_FIB_REACTION));
}

#[test]
fn profile_band_rearm_uses_the_previous_bar_atr() {
    let mut candles = flat_candles(20);
    candles[16] = candle(16, 100.3, 100.6, 100.1, 100.3, 10.0);
    candles[17] = candle(17, 100.05, 100.2, 99.9, 100.05, 10.0);
    candles[18] = candle(18, 105.0, 105.2, 104.8, 105.0, 10.0);
    candles[19] = candle(19, 100.05, 100.2, 99.9, 100.05, 10.0);
    let mut atr = vec![Some(2.0); 20];
    atr[16] = Some(2.0);
    atr[17] = Some(0.5);
    atr[18] = Some(0.5);
    atr[19] = Some(0.5);
    let events = computing_with_readings(
        &candles,
        |readings| readings.atr14 = ReadingSeries::new(atr),
        |extended| {
            extended.poc = series(20, &[(16, 100.0), (17, 100.0), (18, 100.0), (19, 100.0)]);
        },
    );
    let bars: Vec<usize> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_PROFILE_POC_TEST)
        .map(|event| event.available_bar_index)
        .collect();
    assert_eq!(bars, vec![16, 19]);
}

#[test]
fn fibonacci_band_rearm_uses_the_previous_bar_atr() {
    let mut candles = flat_candles(20);
    candles[16] = candle(16, 100.3, 100.4, 100.2, 100.3, 10.0);
    candles[17] = candle(17, 100.0, 100.05, 99.95, 100.0, 10.0);
    candles[18] = candle(18, 108.0, 108.2, 107.8, 108.0, 10.0);
    candles[19] = candle(19, 100.0, 100.05, 99.95, 100.0, 10.0);
    let mut atr = vec![Some(2.0); 20];
    atr[16] = Some(2.0);
    atr[17] = Some(0.5);
    atr[18] = Some(0.5);
    atr[19] = Some(0.5);
    let events = computing_with_readings(
        &candles,
        |readings| readings.atr14 = ReadingSeries::new(atr),
        |extended| set_fib_active(extended, 16, 19),
    );
    let bars: Vec<usize> = events
        .iter()
        .filter(|event| event.event_code == codes::LEVEL_FIB_TEST)
        .map(|event| event.available_bar_index)
        .collect();
    assert_eq!(bars, vec![16, 19]);
}

#[test]
fn fibonacci_episode_window_expires_while_atr_is_missing() {
    for (open, high, low, close, blocked_code) in [
        (101.0, 101.8, 100.8, 101.5, codes::SIGNAL_FIB_REACTION),
        (98.0, 99.0, 97.5, 98.0, codes::LEVEL_FIB_BREAK),
    ] {
        let mut candles = fib_reaction_fixture();
        candles[19] = candle(19, open, high, low, close, 10.0);
        let mut atr = vec![Some(1.0); 22];
        for slot in atr.iter_mut().take(19).skip(16) {
            *slot = None;
        }
        let events = computing_with_readings(
            &candles,
            |readings| readings.atr14 = ReadingSeries::new(atr),
            |extended| set_fib_active(extended, 15, 21),
        );
        assert!(
            has(&events, codes::LEVEL_FIB_TEST),
            "the episode must begin on bar 15"
        );
        assert!(
            !has(&events, blocked_code),
            "missing-ATR bars must not extend the episode past its window"
        );
    }
}
