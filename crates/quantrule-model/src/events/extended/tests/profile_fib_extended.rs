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
    let readings = Readings::compute(candles);
    let mut extended = ExtendedReadings::compute(candles, &readings, &ExtendedConfig::DEFAULT);
    edit(&mut extended);
    let config = ExtendedEventConfig::from_secs(300).expect("timeframe");
    ExtendedEventSeries::compute(candles, &readings, &extended, &config)
        .events()
        .to_vec()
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
