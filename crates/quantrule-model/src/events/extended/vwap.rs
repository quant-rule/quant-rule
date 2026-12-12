//! VWAP event detection.

use super::{
    Candle, EventRecord, EventType, ExtendedEventConfig, ExtendedReadings, VWAP_SOURCE_CODE, codes,
    push,
};
use crate::kernel::sign;

pub(super) fn vwap_events(
    candles: &[Candle],
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    bar: usize,
    candle: Candle,
    atr: Option<f64>,
    events: &mut Vec<EventRecord>,
) {
    let Some(vwap) = extended.vwap.get(bar) else {
        return;
    };
    let close = candle.close();
    let distance = (close - vwap).abs();
    let timeframe = config.timeframe_secs();
    if let Some(atr) = atr
        && distance <= config.level_atr * atr
    {
        push(
            events,
            codes::LEVEL_VWAP_TEST,
            EventType::Level,
            1,
            VWAP_SOURCE_CODE,
            timeframe,
            bar,
            0,
            Some(distance),
            Some(vwap),
        );
    }

    let crossed = bar > 0
        && extended.vwap.get(bar - 1).is_some_and(|previous_vwap| {
            let previous_close = candles[bar - 1].close();
            (previous_close - previous_vwap) * (close - vwap) <= 0.0
                && (previous_close - previous_vwap) != (close - vwap)
        });
    let reclaim = reclaim_direction(candles, extended, config, bar, close, vwap);
    let rejection = rejection_direction(candle, close, vwap, crossed);

    // One occurrence has one event. A reclaim is a cross with history, and a
    // rejection is the failure half of a break test, so the specific signal
    // wins over the generic level event on the same bar.
    if bar > 0
        && let (Some(previous_vwap), Some(previous_close)) = (
            extended.vwap.get(bar - 1),
            candles.get(bar - 1).map(Candle::close),
        )
    {
        if crossed && reclaim.is_none() {
            push(
                events,
                codes::LEVEL_VWAP_CROSS,
                EventType::Level,
                2,
                VWAP_SOURCE_CODE,
                timeframe,
                bar,
                if close > vwap { 1 } else { -1 },
                Some(distance),
                Some(vwap),
            );
        }
        let side = sign(close - vwap);
        let previous_side = sign(previous_close - previous_vwap);
        if let Some(atr) = atr
            && side != 0.0
            && side == previous_side
            && distance >= config.level_atr * atr
            && (previous_close - previous_vwap).abs() >= config.level_atr * atr
            && rejection.is_none()
        {
            push(
                events,
                codes::LEVEL_VWAP_BREAK,
                EventType::Level,
                3,
                VWAP_SOURCE_CODE,
                timeframe,
                bar,
                if side > 0.0 { 1 } else { -1 },
                Some(distance),
                Some(vwap),
            );
        }
    }

    if let Some(direction) = reclaim {
        push(
            events,
            codes::SIGNAL_VWAP_RECLAIM,
            EventType::Signal,
            14,
            VWAP_SOURCE_CODE,
            timeframe,
            bar,
            direction,
            Some(distance),
            Some(vwap),
        );
    }
    if let Some(direction) = rejection {
        push(
            events,
            codes::SIGNAL_VWAP_REJECTION,
            EventType::Signal,
            14,
            VWAP_SOURCE_CODE,
            timeframe,
            bar,
            direction,
            Some(distance),
            Some(vwap),
        );
    }

    // Slope change.
    if bar > 0
        && let (Some(slope), Some(previous)) = (
            extended.vwap_slope.get(bar),
            extended.vwap_slope.get(bar - 1),
        )
        && sign(slope) != sign(previous)
    {
        push(
            events,
            codes::SIGNAL_VWAP_SLOPE,
            EventType::Signal,
            14,
            VWAP_SOURCE_CODE,
            timeframe,
            bar,
            if slope > 0.0 { 1 } else { -1 },
            Some(slope),
            Some(previous),
        );
    }
}

/// A cross after at least `reclaim_bars` bars on the other side.
fn reclaim_direction(
    candles: &[Candle],
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    bar: usize,
    close: f64,
    vwap: f64,
) -> Option<i8> {
    if bar < config.reclaim_bars {
        return None;
    }
    let mut below = true;
    let mut above = true;
    for (index, prior) in candles
        .iter()
        .enumerate()
        .take(bar)
        .skip(bar - config.reclaim_bars)
    {
        let prior_vwap = extended.vwap.get(index)?;
        if prior.close() >= prior_vwap {
            below = false;
        }
        if prior.close() <= prior_vwap {
            above = false;
        }
        if !below && !above {
            return None;
        }
    }
    let prior_vwap = extended.vwap.get(bar - 1)?;
    let previous_close = candles[bar - 1].close();
    if below && previous_close <= prior_vwap && close > vwap {
        Some(1)
    } else if above && previous_close >= prior_vwap && close < vwap {
        Some(-1)
    } else {
        None
    }
}

/// A wick through VWAP that closes back on the original side.
fn rejection_direction(candle: Candle, close: f64, vwap: f64, crossed: bool) -> Option<i8> {
    if crossed {
        return None;
    }
    if candle.high() >= vwap && close < vwap && close < candle.open() {
        Some(-1)
    } else if candle.low() <= vwap && close > vwap && close > candle.open() {
        Some(1)
    } else {
        None
    }
}
