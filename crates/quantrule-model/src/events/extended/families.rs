//! Momentum, volatility-asymmetry, and downside-risk events.
//!
//! The detectors read only the published reading series and the current closed
//! bar. Momentum events are signals; volatility-asymmetry and risk events are
//! context, because they condition a decision but do not predict direction
//! alone.

use crate::events::EventRecord;
use crate::events::EventType;
use crate::events::codes;
use crate::readings::{ExtendedReadings, momentum, risk, volatility};

use super::{
    DOWNSIDE_RISK_SOURCE_CODE, ExtendedEventConfig, MOMENTUM_SOURCE_CODE,
    VOLATILITY_ASYMMETRY_SOURCE_CODE, cross_down_value, cross_up_value, push,
};

/// Emits the momentum, volatility-asymmetry, and risk events at one bar.
pub(crate) fn events(
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    bar: usize,
    out: &mut Vec<EventRecord>,
) {
    momentum_events(extended, config, bar, out);
    asymmetry_events(extended, config, bar, out);
    risk_events(extended, config, bar, out);
}

fn momentum_events(
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    bar: usize,
    out: &mut Vec<EventRecord>,
) {
    let timeframe = config.timeframe_secs();
    if bar > 0
        && let (Some(now), Some(previous)) = (extended.roc.get(bar), extended.roc.get(bar - 1))
    {
        let now_sign = sign(now);
        let previous_sign = sign(previous);
        if now_sign != 0 && previous_sign != 0 && now_sign != previous_sign {
            push(
                out,
                codes::SIGNAL_MOMENTUM_ZERO_CROSS,
                EventType::Signal,
                5,
                MOMENTUM_SOURCE_CODE,
                timeframe,
                bar,
                now_sign,
                Some(now),
                Some(0.0),
            );
        }
    }
    if bar > 0
        && let (Some(now), Some(previous)) = (
            extended.momentum_atr.get(bar),
            extended.momentum_atr.get(bar - 1),
        )
    {
        let threshold = momentum::THRESHOLD_ATR;
        if now.abs() >= threshold && previous.abs() < threshold {
            push(
                out,
                codes::SIGNAL_MOMENTUM_THRESHOLD,
                EventType::Signal,
                1,
                MOMENTUM_SOURCE_CODE,
                timeframe,
                bar,
                sign(now),
                Some(now),
                Some(threshold * f64::from(sign(now))),
            );
        }
    }
    if bar > 0
        && let (Some(now), Some(previous)) = (
            extended.momentum_atr_slope.get(bar),
            extended.momentum_atr_slope.get(bar - 1),
        )
    {
        let now_sign = sign(now);
        let previous_sign = sign(previous);
        if now_sign != previous_sign {
            push(
                out,
                codes::SIGNAL_MOMENTUM_SLOPE_FLIP,
                EventType::Signal,
                4,
                MOMENTUM_SOURCE_CODE,
                timeframe,
                bar,
                now_sign,
                Some(now),
                Some(0.0),
            );
        }
    }
}

fn asymmetry_events(
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    bar: usize,
    out: &mut Vec<EventRecord>,
) {
    let timeframe = config.timeframe_secs();
    if cross_up_value(&extended.upside_share, bar, volatility::UPPER) {
        push(
            out,
            codes::SIGNAL_VOLATILITY_ASYMMETRY_HIGH,
            EventType::Signal,
            16,
            VOLATILITY_ASYMMETRY_SOURCE_CODE,
            timeframe,
            bar,
            0,
            extended.upside_share.get(bar),
            Some(volatility::UPPER),
        );
    }
    if cross_down_value(&extended.upside_share, bar, volatility::LOWER) {
        push(
            out,
            codes::SIGNAL_VOLATILITY_ASYMMETRY_LOW,
            EventType::Signal,
            16,
            VOLATILITY_ASYMMETRY_SOURCE_CODE,
            timeframe,
            bar,
            0,
            extended.upside_share.get(bar),
            Some(volatility::LOWER),
        );
    }
}

fn risk_events(
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    bar: usize,
    out: &mut Vec<EventRecord>,
) {
    let timeframe = config.timeframe_secs();
    if cross_up_value(&extended.downside_risk, bar, risk::EXPANSION_ATR) {
        push(
            out,
            codes::SIGNAL_RISK_EXPANSION,
            EventType::Signal,
            25,
            DOWNSIDE_RISK_SOURCE_CODE,
            timeframe,
            bar,
            0,
            extended.downside_risk.get(bar),
            Some(risk::EXPANSION_ATR),
        );
    }
    if cross_down_value(&extended.downside_risk, bar, risk::CONTRACTION_ATR) {
        push(
            out,
            codes::SIGNAL_RISK_CONTRACTION,
            EventType::Signal,
            25,
            DOWNSIDE_RISK_SOURCE_CODE,
            timeframe,
            bar,
            0,
            extended.downside_risk.get(bar),
            Some(risk::CONTRACTION_ATR),
        );
    }
    if bar > 0
        && let (Some(now), Some(previous)) = (
            extended.risk_regime.get(bar),
            extended.risk_regime.get(bar - 1),
        )
        && now != previous
    {
        push(
            out,
            codes::SIGNAL_RISK_REGIME_CHANGE,
            EventType::Signal,
            3,
            DOWNSIDE_RISK_SOURCE_CODE,
            timeframe,
            bar,
            0,
            Some(now),
            Some(previous),
        );
    }
}

fn sign(value: f64) -> i8 {
    if value > 0.0 {
        1
    } else if value < 0.0 {
        -1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::{asymmetry_events, momentum_events, risk_events};
    use crate::events::codes;
    use crate::events::{EventRecord, EventType};
    use crate::readings::{ExtendedReadings, ReadingSeries};
    use std::num::NonZeroU64;

    fn config() -> super::ExtendedEventConfig {
        super::ExtendedEventConfig::new(NonZeroU64::new(300).expect("timeframe"))
    }

    fn series(values: &[Option<f64>]) -> ReadingSeries {
        ReadingSeries::new(values.to_vec())
    }

    #[test]
    fn momentum_events_are_causal_and_typed() {
        let mut extended = ExtendedReadings::empty(4);
        extended.roc = series(&[None, Some(-1.0), Some(1.0), Some(2.0)]);
        extended.momentum_atr = series(&[None, Some(0.2), Some(1.2), Some(0.3)]);
        extended.momentum_atr_slope = series(&[None, Some(0.1), Some(-0.2), Some(0.1)]);
        let mut events = Vec::new();
        momentum_events(&extended, &config(), 2, &mut events);
        assert!(events.iter().any(|event| {
            event.event_code == codes::SIGNAL_MOMENTUM_ZERO_CROSS
                && event.event_type == EventType::Signal
                && event.available_bar_index == 2
        }));
        assert!(events.iter().any(|event| {
            event.event_code == codes::SIGNAL_MOMENTUM_THRESHOLD && event.direction_code == 1
        }));
        assert!(events.iter().any(|event| {
            event.event_code == codes::SIGNAL_MOMENTUM_SLOPE_FLIP && event.direction_code == -1
        }));
    }

    #[test]
    fn asymmetry_events_are_context_and_neutral() {
        let mut extended = ExtendedReadings::empty(3);
        extended.upside_share = series(&[None, Some(0.4), Some(0.8)]);
        let mut events = Vec::new();
        asymmetry_events(&extended, &config(), 2, &mut events);
        assert_eq!(events.len(), 1);
        assert_eq!(
            events[0].event_code,
            codes::SIGNAL_VOLATILITY_ASYMMETRY_HIGH
        );
        assert_eq!(events[0].event_type, EventType::Signal);
        assert_eq!(events[0].direction_code, 0);
    }

    #[test]
    fn risk_events_are_context_and_neutral() {
        let mut extended = ExtendedReadings::empty(3);
        extended.downside_risk = series(&[None, Some(0.4), Some(1.2)]);
        extended.risk_regime = series(&[None, Some(2.0), Some(3.0)]);
        let mut events = Vec::new();
        risk_events(&extended, &config(), 2, &mut events);
        assert!(events.iter().any(|event| {
            event.event_code == codes::SIGNAL_RISK_EXPANSION && event.direction_code == 0
        }));
        assert!(events.iter().any(|event| {
            event.event_code == codes::SIGNAL_RISK_REGIME_CHANGE
                && event.reference_value == Some(2.0)
        }));
    }

    #[test]
    fn momentum_zero_cross_row_contract() {
        let mut extended = ExtendedReadings::empty(2);
        extended.roc = series(&[Some(-1.0), Some(1.0)]);
        let mut events = Vec::new();
        momentum_events(&extended, &config(), 1, &mut events);
        assert!(
            events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_MOMENTUM_ZERO_CROSS)
        );
    }

    #[test]
    fn momentum_zero_cross_ignores_a_zero_side() {
        let mut extended = ExtendedReadings::empty(2);
        extended.roc = series(&[Some(0.0), Some(1.0)]);
        let mut events = Vec::new();
        momentum_events(&extended, &config(), 1, &mut events);
        assert!(
            !events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_MOMENTUM_ZERO_CROSS)
        );

        extended.roc = series(&[Some(-1.0), Some(0.0)]);
        let mut events = Vec::new();
        momentum_events(&extended, &config(), 1, &mut events);
        assert!(
            !events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_MOMENTUM_ZERO_CROSS)
        );
    }

    #[test]
    fn momentum_threshold_row_contract() {
        let mut extended = ExtendedReadings::empty(2);
        extended.momentum_atr = series(&[Some(0.2), Some(1.2)]);
        let mut events = Vec::new();
        momentum_events(&extended, &config(), 1, &mut events);
        assert!(
            events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_MOMENTUM_THRESHOLD)
        );
    }

    #[test]
    fn momentum_slope_flip_row_contract() {
        let mut extended = ExtendedReadings::empty(2);
        extended.momentum_atr_slope = series(&[Some(0.1), Some(-0.2)]);
        let mut events = Vec::new();
        momentum_events(&extended, &config(), 1, &mut events);
        assert!(
            events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_MOMENTUM_SLOPE_FLIP)
        );
    }

    #[test]
    fn volatility_asymmetry_high_row_contract() {
        let mut extended = ExtendedReadings::empty(2);
        extended.upside_share = series(&[Some(0.4), Some(0.8)]);
        let mut events = Vec::new();
        asymmetry_events(&extended, &config(), 1, &mut events);
        assert!(
            events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_VOLATILITY_ASYMMETRY_HIGH)
        );
    }

    #[test]
    fn volatility_asymmetry_low_row_contract() {
        let mut extended = ExtendedReadings::empty(2);
        extended.upside_share = series(&[Some(0.6), Some(0.2)]);
        let mut events = Vec::new();
        asymmetry_events(&extended, &config(), 1, &mut events);
        assert!(
            events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_VOLATILITY_ASYMMETRY_LOW)
        );
    }

    #[test]
    fn risk_expansion_row_contract() {
        let mut extended = ExtendedReadings::empty(2);
        extended.downside_risk = series(&[Some(0.4), Some(1.2)]);
        let mut events = Vec::new();
        risk_events(&extended, &config(), 1, &mut events);
        assert!(
            events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_RISK_EXPANSION)
        );
    }

    #[test]
    fn risk_contraction_row_contract() {
        let mut extended = ExtendedReadings::empty(2);
        extended.downside_risk = series(&[Some(0.8), Some(0.4)]);
        let mut events = Vec::new();
        risk_events(&extended, &config(), 1, &mut events);
        assert!(
            events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_RISK_CONTRACTION)
        );
    }

    #[test]
    fn risk_regime_change_row_contract() {
        let mut extended = ExtendedReadings::empty(2);
        extended.risk_regime = series(&[Some(2.0), Some(3.0)]);
        let mut events = Vec::new();
        risk_events(&extended, &config(), 1, &mut events);
        assert!(
            events
                .iter()
                .any(|event| event.event_code == codes::SIGNAL_RISK_REGIME_CHANGE)
        );
    }

    #[test]
    fn missing_previous_values_do_not_emit() {
        let mut extended = ExtendedReadings::empty(2);
        extended.roc = series(&[Some(-1.0), Some(1.0)]);
        extended.downside_risk = series(&[None, Some(1.2)]);
        let mut events = Vec::new();
        momentum_events(&extended, &config(), 0, &mut events);
        risk_events(&extended, &config(), 1, &mut events);
        assert!(events.is_empty());
    }

    fn values(len: usize, entries: &[(usize, f64)]) -> Vec<Option<f64>> {
        let mut values = vec![None; len];
        for (index, value) in entries {
            values[*index] = Some(*value);
        }
        values
    }

    fn assert_causal_and_deterministic(
        label: &str,
        make: impl Fn(usize) -> ExtendedReadings,
        detect: fn(&ExtendedReadings, &super::ExtendedEventConfig, usize, &mut Vec<EventRecord>),
        bar: usize,
    ) {
        let base = make(bar + 1);
        let mut first = Vec::new();
        detect(&base, &config(), bar, &mut first);
        let mut second = Vec::new();
        detect(&base, &config(), bar, &mut second);
        assert_eq!(first, second, "{label} is not deterministic");

        let future = make(bar + 2);
        let mut with_future = Vec::new();
        detect(&future, &config(), bar, &mut with_future);
        assert_eq!(
            first, with_future,
            "{label} changed when a later bar was appended"
        );
    }

    #[test]
    fn price_core_events_are_causal_and_deterministic() {
        assert_causal_and_deterministic(
            "momentum",
            |len| {
                let mut extended = ExtendedReadings::empty(len);
                extended.roc = series(&values(len, &[(1, -1.0), (2, 1.0)]));
                extended.momentum_atr = series(&values(len, &[(1, 0.2), (2, 1.2)]));
                extended.momentum_atr_slope = series(&values(len, &[(1, 0.1), (2, -0.2)]));
                extended
            },
            momentum_events,
            2,
        );
        assert_causal_and_deterministic(
            "asymmetry high",
            |len| {
                let mut extended = ExtendedReadings::empty(len);
                extended.upside_share = series(&values(len, &[(1, 0.4), (2, 0.8)]));
                extended
            },
            asymmetry_events,
            2,
        );
        assert_causal_and_deterministic(
            "asymmetry low",
            |len| {
                let mut extended = ExtendedReadings::empty(len);
                extended.upside_share = series(&values(len, &[(1, 0.6), (2, 0.2)]));
                extended
            },
            asymmetry_events,
            2,
        );
        assert_causal_and_deterministic(
            "risk expansion and regime change",
            |len| {
                let mut extended = ExtendedReadings::empty(len);
                extended.downside_risk = series(&values(len, &[(1, 0.4), (2, 1.2)]));
                extended.risk_regime = series(&values(len, &[(1, 2.0), (2, 3.0)]));
                extended
            },
            risk_events,
            2,
        );
        assert_causal_and_deterministic(
            "risk contraction",
            |len| {
                let mut extended = ExtendedReadings::empty(len);
                extended.downside_risk = series(&values(len, &[(1, 0.8), (2, 0.4)]));
                extended.risk_regime = series(&values(len, &[(1, 2.0), (2, 2.0)]));
                extended
            },
            risk_events,
            2,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn assert_record(
        event: &EventRecord,
        code: u16,
        subtype: u8,
        source: u16,
        direction: i8,
        primary: f64,
        reference: f64,
    ) {
        assert_eq!(event.event_code, code);
        assert_eq!(event.event_type, EventType::Signal);
        assert_eq!(event.event_subtype_code, subtype);
        assert_eq!(event.source_code, source);
        assert_eq!(event.timeframe_secs, 300);
        assert_eq!(event.occurred_bar_index, 2);
        assert_eq!(event.available_bar_index, 2);
        assert_eq!(event.direction_code, direction);
        assert_eq!(
            event.primary_value.map(f64::to_bits),
            Some(primary.to_bits())
        );
        assert_eq!(
            event.reference_value.map(f64::to_bits),
            Some(reference.to_bits())
        );
    }

    #[test]
    fn price_core_events_publish_registered_records() {
        let mut extended = ExtendedReadings::empty(3);
        extended.roc = series(&values(3, &[(1, -1.0), (2, 1.0)]));
        extended.momentum_atr = series(&values(3, &[(1, 0.2), (2, 1.2)]));
        extended.momentum_atr_slope = series(&values(3, &[(1, 0.1), (2, -0.2)]));
        let mut events = Vec::new();
        momentum_events(&extended, &config(), 2, &mut events);
        assert_record(
            &find(&events, codes::SIGNAL_MOMENTUM_ZERO_CROSS),
            codes::SIGNAL_MOMENTUM_ZERO_CROSS,
            5,
            58,
            1,
            1.0,
            0.0,
        );
        assert_record(
            &find(&events, codes::SIGNAL_MOMENTUM_THRESHOLD),
            codes::SIGNAL_MOMENTUM_THRESHOLD,
            1,
            58,
            1,
            1.2,
            1.0,
        );
        assert_record(
            &find(&events, codes::SIGNAL_MOMENTUM_SLOPE_FLIP),
            codes::SIGNAL_MOMENTUM_SLOPE_FLIP,
            4,
            58,
            -1,
            -0.2,
            0.0,
        );

        let mut extended = ExtendedReadings::empty(3);
        extended.upside_share = series(&values(3, &[(1, 0.4), (2, 0.8)]));
        let mut events = Vec::new();
        asymmetry_events(&extended, &config(), 2, &mut events);
        assert_record(
            &find(&events, codes::SIGNAL_VOLATILITY_ASYMMETRY_HIGH),
            codes::SIGNAL_VOLATILITY_ASYMMETRY_HIGH,
            16,
            59,
            0,
            0.8,
            0.65,
        );

        let mut extended = ExtendedReadings::empty(3);
        extended.upside_share = series(&values(3, &[(1, 0.6), (2, 0.2)]));
        let mut events = Vec::new();
        asymmetry_events(&extended, &config(), 2, &mut events);
        assert_record(
            &find(&events, codes::SIGNAL_VOLATILITY_ASYMMETRY_LOW),
            codes::SIGNAL_VOLATILITY_ASYMMETRY_LOW,
            16,
            59,
            0,
            0.2,
            0.35,
        );

        let mut extended = ExtendedReadings::empty(3);
        extended.downside_risk = series(&values(3, &[(1, 0.4), (2, 1.2)]));
        extended.risk_regime = series(&values(3, &[(1, 2.0), (2, 3.0)]));
        let mut events = Vec::new();
        risk_events(&extended, &config(), 2, &mut events);
        assert_record(
            &find(&events, codes::SIGNAL_RISK_EXPANSION),
            codes::SIGNAL_RISK_EXPANSION,
            25,
            60,
            0,
            1.2,
            1.0,
        );
        assert_record(
            &find(&events, codes::SIGNAL_RISK_REGIME_CHANGE),
            codes::SIGNAL_RISK_REGIME_CHANGE,
            3,
            60,
            0,
            3.0,
            2.0,
        );

        let mut extended = ExtendedReadings::empty(3);
        extended.downside_risk = series(&values(3, &[(1, 0.8), (2, 0.4)]));
        extended.risk_regime = series(&values(3, &[(1, 2.0), (2, 2.0)]));
        let mut events = Vec::new();
        risk_events(&extended, &config(), 2, &mut events);
        assert_record(
            &find(&events, codes::SIGNAL_RISK_CONTRACTION),
            codes::SIGNAL_RISK_CONTRACTION,
            25,
            60,
            0,
            0.4,
            0.5,
        );
    }

    fn find(events: &[EventRecord], code: u16) -> EventRecord {
        let matches: Vec<&EventRecord> = events
            .iter()
            .filter(|event| event.event_code == code)
            .collect();
        assert_eq!(matches.len(), 1, "event {code} occurrence count");
        *matches[0]
    }
}
