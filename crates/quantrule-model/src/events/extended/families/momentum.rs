//! Momentum events: zero cross, ATR-threshold cross, and slope flip.

use crate::events::{EventRecord, EventType, codes};
use crate::readings::{ExtendedReadings, momentum};

use super::super::shared::push;
use super::super::{ExtendedEventConfig, MOMENTUM_SOURCE_CODE};

pub(super) fn events(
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
                Some(previous),
            );
        }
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
