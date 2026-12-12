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
    use crate::events::EventType;
    use crate::events::codes;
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
}
