//! Volume-profile event detection.

use super::{
    Candle, EventRecord, EventType, ExtendedEventConfig, ExtendedReadings, PROFILE_SOURCE_CODE,
    Readings, codes, push,
};
use crate::kernel::sign;
pub(super) fn profile_events(
    candles: &[Candle],
    readings: &Readings,
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    bar: usize,
    events: &mut Vec<EventRecord>,
) {
    let candle = candles[bar];
    let close = candle.close();
    let timeframe = config.timeframe_secs();
    let atr = readings.atr14.get(bar).filter(|atr| *atr > 0.0);
    if let (Some(balance_price), Some(atr), Some(previous_close)) = (
        extended.balance_price.get(bar),
        atr,
        bar.checked_sub(1)
            .and_then(|previous| candles.get(previous))
            .map(Candle::close),
    ) {
        let tolerance = config.balance_price_test_atr() * atr;
        let upper = previous_close > balance_price
            && close > balance_price
            && (candle.low() - balance_price).abs() <= tolerance;
        let lower = previous_close < balance_price
            && close < balance_price
            && (candle.high() - balance_price).abs() <= tolerance;
        if upper || lower {
            push(
                events,
                codes::LEVEL_BALANCE_PRICE_TEST,
                EventType::Level,
                1,
                PROFILE_SOURCE_CODE,
                timeframe,
                bar,
                if upper { 1 } else { -1 },
                Some(close),
                Some(balance_price),
            );
        }
    }
    let Some(poc) = extended.poc.get(bar) else {
        return;
    };
    if let (Some(atr), Some(vah)) = (atr, extended.vah.get(bar))
        && (candle.high() - vah).abs() <= config.level_atr * atr
    {
        push(
            events,
            codes::LEVEL_PROFILE_VAH_TEST,
            EventType::Level,
            1,
            PROFILE_SOURCE_CODE,
            timeframe,
            bar,
            0,
            Some(candle.high()),
            Some(vah),
        );
    }
    if let (Some(atr), Some(val)) = (atr, extended.val.get(bar))
        && (candle.low() - val).abs() <= config.level_atr * atr
    {
        push(
            events,
            codes::LEVEL_PROFILE_VAL_TEST,
            EventType::Level,
            1,
            PROFILE_SOURCE_CODE,
            timeframe,
            bar,
            0,
            Some(candle.low()),
            Some(val),
        );
    }
    if let Some(atr) = atr
        && (close - poc).abs() <= config.level_atr * atr
    {
        push(
            events,
            codes::LEVEL_PROFILE_POC_TEST,
            EventType::Level,
            1,
            PROFILE_SOURCE_CODE,
            timeframe,
            bar,
            0,
            Some(close),
            Some(poc),
        );
    }
    if let (Some(vah), Some(val)) = (extended.vah.get(bar), extended.val.get(bar)) {
        if bar > 0
            && let (Some(previous_vah), Some(previous_val), Some(previous_close)) = (
                extended.vah.get(bar - 1),
                extended.val.get(bar - 1),
                candles.get(bar - 1).map(Candle::close),
            )
        {
            let previous_inside = previous_close >= previous_val && previous_close <= previous_vah;
            if close > vah && previous_inside {
                push(
                    events,
                    codes::LEVEL_PROFILE_VA_BREAK,
                    EventType::Level,
                    3,
                    PROFILE_SOURCE_CODE,
                    timeframe,
                    bar,
                    1,
                    Some(close),
                    Some(vah),
                );
            } else if close < val && previous_inside {
                push(
                    events,
                    codes::LEVEL_PROFILE_VA_BREAK,
                    EventType::Level,
                    3,
                    PROFILE_SOURCE_CODE,
                    timeframe,
                    bar,
                    -1,
                    Some(close),
                    Some(val),
                );
            }
            if close <= vah && previous_close > previous_vah {
                push(
                    events,
                    codes::LEVEL_PROFILE_VA_REENTRY,
                    EventType::Level,
                    2,
                    PROFILE_SOURCE_CODE,
                    timeframe,
                    bar,
                    -1,
                    Some(close),
                    Some(vah),
                );
            } else if close >= val && previous_close < previous_val {
                push(
                    events,
                    codes::LEVEL_PROFILE_VA_REENTRY,
                    EventType::Level,
                    2,
                    PROFILE_SOURCE_CODE,
                    timeframe,
                    bar,
                    1,
                    Some(close),
                    Some(val),
                );
            }
        }
        if let Some(rvol) = readings.rvol20.get(bar)
            && (close > vah || close < val)
            && rvol >= 1.5
        {
            push(
                events,
                codes::SIGNAL_PROFILE_VA_BREAKOUT,
                EventType::Signal,
                13,
                PROFILE_SOURCE_CODE,
                timeframe,
                bar,
                if close > vah { 1 } else { -1 },
                Some(rvol),
                Some(if close > vah { vah } else { val }),
            );
        }
    }
    if bar > 0 {
        if let (Some(previous_poc), Some(previous_close)) = (
            extended.poc.get(bar - 1),
            candles.get(bar - 1).map(Candle::close),
        ) {
            let crossed_up = previous_close <= previous_poc && close > poc;
            let crossed_down = previous_close >= previous_poc && close < poc;
            if crossed_up || crossed_down {
                push(
                    events,
                    codes::SIGNAL_PROFILE_POC_CROSS,
                    EventType::Signal,
                    13,
                    PROFILE_SOURCE_CODE,
                    timeframe,
                    bar,
                    if crossed_up { 1 } else { -1 },
                    Some(close),
                    Some(poc),
                );
            }
        }
        if let (Some(skew), Some(previous)) = (
            extended.profile_skew.get(bar),
            extended.profile_skew.get(bar - 1),
        ) && sign(skew) != sign(previous)
        {
            push(
                events,
                codes::SIGNAL_PROFILE_SKEW,
                EventType::Signal,
                13,
                PROFILE_SOURCE_CODE,
                timeframe,
                bar,
                if skew > 0.0 { 1 } else { -1 },
                Some(skew),
                Some(0.0),
            );
        }
        if let (Some(concentration), Some(previous)) = (
            extended.profile_concentration.get(bar),
            extended.profile_concentration.get(bar - 1),
        ) {
            // Equality is not a direction. Only a strict crossing of the
            // threshold emits the event.
            let direction = if concentration > 0.5 && previous <= 0.5 {
                1
            } else if concentration < 0.5 && previous >= 0.5 {
                -1
            } else {
                0
            };
            if direction != 0 {
                push(
                    events,
                    codes::SIGNAL_PROFILE_CONCENTRATION,
                    EventType::Signal,
                    13,
                    PROFILE_SOURCE_CODE,
                    timeframe,
                    bar,
                    direction,
                    Some(concentration),
                    Some(0.5),
                );
            }
        }
    }
}
