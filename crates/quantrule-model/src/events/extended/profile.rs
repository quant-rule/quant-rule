//! Volume-profile event detection.

use std::collections::BTreeSet;

use super::{
    Candle, EventRecord, EventType, ExtendedEventConfig, ExtendedReadings, PROFILE_SOURCE_CODE,
    Readings, codes, push,
};
use crate::kernel::sign;

// Suppress an event whose physical occurrence already exists in the batch.
// The policy is one occurrence per source, bar, direction, and measured value;
// two event codes may not republish the same observation. `profile_events`
// builds one index per bar, so the duplicate check does not scan the batch.
type OccurrenceKey = (u16, usize, i8, Option<u64>, Option<u64>);

#[allow(clippy::too_many_arguments)]
fn push_unique(
    events: &mut Vec<EventRecord>,
    seen: &mut BTreeSet<OccurrenceKey>,
    event_code: u16,
    event_type: EventType,
    subtype: u8,
    source: u16,
    timeframe: u64,
    bar: usize,
    direction: i8,
    primary: Option<f64>,
    reference: Option<f64>,
) {
    let key = (
        source,
        bar,
        direction,
        primary.map(f64::to_bits),
        reference.map(f64::to_bits),
    );
    if seen.insert(key) {
        push(
            events, event_code, event_type, subtype, source, timeframe, bar, direction, primary,
            reference,
        );
    }
}

fn close_in_level_band(close: f64, level: f64, tolerance: f64) -> bool {
    (close - level).abs() <= tolerance
}

fn range_touches(candle: &Candle, level: f64, tolerance: f64) -> bool {
    candle.high() >= level - tolerance && candle.low() <= level + tolerance
}

fn previous_band_close(
    candles: &[Candle],
    series: &crate::readings::ReadingSeries,
    bar: usize,
    tolerance: Option<f64>,
) -> bool {
    let Some(tolerance) = tolerance else {
        return false;
    };
    if bar == 0 {
        return false;
    }
    match (candles.get(bar - 1), series.get(bar - 1)) {
        (Some(candle), Some(level)) => close_in_level_band(candle.close(), level, tolerance),
        _ => false,
    }
}

fn previous_band_range(
    candles: &[Candle],
    series: &crate::readings::ReadingSeries,
    bar: usize,
    tolerance: Option<f64>,
) -> bool {
    let Some(tolerance) = tolerance else {
        return false;
    };
    if bar == 0 {
        return false;
    }
    match (candles.get(bar - 1), series.get(bar - 1)) {
        (Some(candle), Some(level)) => range_touches(candle, level, tolerance),
        _ => false,
    }
}

fn previous_band_high(
    candles: &[Candle],
    series: &crate::readings::ReadingSeries,
    bar: usize,
    tolerance: Option<f64>,
) -> bool {
    let Some(tolerance) = tolerance else {
        return false;
    };
    if bar == 0 {
        return false;
    }
    match (candles.get(bar - 1), series.get(bar - 1)) {
        (Some(candle), Some(level)) => (candle.high() - level).abs() <= tolerance,
        _ => false,
    }
}

fn previous_band_low(
    candles: &[Candle],
    series: &crate::readings::ReadingSeries,
    bar: usize,
    tolerance: Option<f64>,
) -> bool {
    let Some(tolerance) = tolerance else {
        return false;
    };
    if bar == 0 {
        return false;
    }
    match (candles.get(bar - 1), series.get(bar - 1)) {
        (Some(candle), Some(level)) => (candle.low() - level).abs() <= tolerance,
        _ => false,
    }
}

fn same_session_as_previous(extended: &ExtendedReadings, bar: usize) -> bool {
    if bar == 0 {
        return false;
    }
    let current = extended.profile_session_ids.get(bar).copied().flatten();
    let previous = extended.profile_session_ids.get(bar - 1).copied().flatten();
    matches!((current, previous), (Some(now), Some(prior)) if now == prior)
}

pub(super) fn profile_events(
    candles: &[Candle],
    readings: &Readings,
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    bar: usize,
    events: &mut Vec<EventRecord>,
) {
    let mut seen = BTreeSet::new();
    let candle = candles[bar];
    let close = candle.close();
    let timeframe = config.timeframe_secs();
    let atr = readings.atr14.get(bar).filter(|atr| *atr > 0.0);
    let previous_test_tolerance = bar
        .checked_sub(1)
        .and_then(|previous| readings.atr14.get(previous))
        .filter(|atr| *atr > 0.0)
        .map(|atr| config.profile_test_atr() * atr);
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
            push_unique(
                events,
                &mut seen,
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
    if let Some(tolerance) = atr.map(|atr| config.profile_test_atr() * atr) {
        if let Some(poc) = extended.poc.get(bar)
            && close_in_level_band(close, poc, tolerance)
            && !previous_band_close(candles, &extended.poc, bar, previous_test_tolerance)
        {
            push_unique(
                events,
                &mut seen,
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
        if let Some(vah) = extended.vah.get(bar)
            && (candle.high() - vah).abs() <= tolerance
            && !previous_band_high(candles, &extended.vah, bar, previous_test_tolerance)
        {
            push_unique(
                events,
                &mut seen,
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
        if let Some(val) = extended.val.get(bar)
            && (candle.low() - val).abs() <= tolerance
            && !previous_band_low(candles, &extended.val, bar, previous_test_tolerance)
        {
            push_unique(
                events,
                &mut seen,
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
        for (series, code) in [
            (&extended.profile_hvn_nearest, codes::LEVEL_PROFILE_HVN_TEST),
            (&extended.profile_lvn_nearest, codes::LEVEL_PROFILE_LVN_TEST),
        ] {
            if let Some(level) = series.get(bar)
                && range_touches(&candle, level, tolerance)
                && !previous_band_range(candles, series, bar, previous_test_tolerance)
            {
                push_unique(
                    events,
                    &mut seen,
                    code,
                    EventType::Level,
                    1,
                    PROFILE_SOURCE_CODE,
                    timeframe,
                    bar,
                    0,
                    Some(close),
                    Some(level),
                );
            }
        }
        if let Some(poc) = extended.session_profile_poc.get(bar)
            && close_in_level_band(close, poc, tolerance)
            && !(same_session_as_previous(extended, bar)
                && previous_band_close(
                    candles,
                    &extended.session_profile_poc,
                    bar,
                    previous_test_tolerance,
                ))
        {
            push_unique(
                events,
                &mut seen,
                codes::LEVEL_PROFILE_SESSION_POC_TEST,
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
                push_unique(
                    events,
                    &mut seen,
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
                push_unique(
                    events,
                    &mut seen,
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
            let current_inside = close >= val && close <= vah;
            if current_inside && previous_close > previous_vah {
                push_unique(
                    events,
                    &mut seen,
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
            } else if current_inside && previous_close < previous_val {
                push_unique(
                    events,
                    &mut seen,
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
            push_unique(
                events,
                &mut seen,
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
    if profile_acceptance(
        candles,
        &extended.vah,
        &extended.val,
        bar,
        config.profile_acceptance_bars(),
    ) {
        let vah = extended.vah.get(bar);
        let val = extended.val.get(bar);
        let above = vah.is_some_and(|level| close > level);
        let level = if above { vah } else { val };
        if let Some(level) = level {
            push_unique(
                events,
                &mut seen,
                codes::SIGNAL_PROFILE_VA_ACCEPTANCE,
                EventType::Signal,
                13,
                PROFILE_SOURCE_CODE,
                timeframe,
                bar,
                if above { 1 } else { -1 },
                Some(close),
                Some(level),
            );
        }
    }
    if let (Some(session_vah), Some(session_val)) = (
        extended.session_profile_vah.get(bar),
        extended.session_profile_val.get(bar),
    ) && same_session_as_previous(extended, bar)
        && let (Some(previous_vah), Some(previous_val), Some(previous_close)) = (
            extended.session_profile_vah.get(bar - 1),
            extended.session_profile_val.get(bar - 1),
            candles.get(bar - 1).map(Candle::close),
        )
    {
        let previous_inside = previous_close >= previous_val && previous_close <= previous_vah;
        if close > session_vah && previous_inside {
            push_unique(
                events,
                &mut seen,
                codes::LEVEL_PROFILE_SESSION_VA_BREAK,
                EventType::Level,
                3,
                PROFILE_SOURCE_CODE,
                timeframe,
                bar,
                1,
                Some(close),
                Some(session_vah),
            );
        } else if close < session_val && previous_inside {
            push_unique(
                events,
                &mut seen,
                codes::LEVEL_PROFILE_SESSION_VA_BREAK,
                EventType::Level,
                3,
                PROFILE_SOURCE_CODE,
                timeframe,
                bar,
                -1,
                Some(close),
                Some(session_val),
            );
        }
    }
    if session_profile_acceptance(candles, extended, bar, config.profile_acceptance_bars()) {
        let above = extended
            .session_profile_vah
            .get(bar)
            .is_some_and(|level| close > level);
        let level = if above {
            extended.session_profile_vah.get(bar)
        } else {
            extended.session_profile_val.get(bar)
        };
        if let Some(level) = level {
            push_unique(
                events,
                &mut seen,
                codes::SIGNAL_PROFILE_SESSION_VA_ACCEPTANCE,
                EventType::Signal,
                13,
                PROFILE_SOURCE_CODE,
                timeframe,
                bar,
                if above { 1 } else { -1 },
                Some(close),
                Some(level),
            );
        }
    }
    // `naked_poc_tests` is appended in bar then price order, so only the
    // matching bar's slice is visited instead of scanning every prior touch.
    let naked_start = extended
        .naked_poc_tests
        .partition_point(|(touch_bar, _)| *touch_bar < bar);
    for (touch_bar, poc) in &extended.naked_poc_tests[naked_start..] {
        if *touch_bar != bar {
            break;
        }
        push_unique(
            events,
            &mut seen,
            codes::LEVEL_PROFILE_NAKED_POC_TEST,
            EventType::Level,
            1,
            PROFILE_SOURCE_CODE,
            timeframe,
            bar,
            0,
            Some(close),
            Some(*poc),
        );
    }
    if bar > 0 {
        if let (Some(poc), Some(previous_poc), Some(previous_close)) = (
            extended.poc.get(bar),
            extended.poc.get(bar - 1),
            candles.get(bar - 1).map(Candle::close),
        ) {
            let crossed_up = previous_close <= previous_poc && close > poc;
            let crossed_down = previous_close >= previous_poc && close < poc;
            if crossed_up || crossed_down {
                push_unique(
                    events,
                    &mut seen,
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
            push_unique(
                events,
                &mut seen,
                codes::SIGNAL_PROFILE_SKEW,
                EventType::Signal,
                13,
                PROFILE_SOURCE_CODE,
                timeframe,
                bar,
                sign(skew) as i8,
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
                push_unique(
                    events,
                    &mut seen,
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

fn profile_acceptance(
    candles: &[Candle],
    vah: &crate::readings::ReadingSeries,
    val: &crate::readings::ReadingSeries,
    bar: usize,
    bars: usize,
) -> bool {
    let bars = bars.max(1);
    if bar < bars {
        return false;
    }
    let current_above = vah
        .get(bar)
        .is_some_and(|level| candles[bar].close() > level);
    let current_below = val
        .get(bar)
        .is_some_and(|level| candles[bar].close() < level);
    if !current_above && !current_below {
        return false;
    }
    for offset in 1..bars {
        let index = bar - offset;
        let same = if current_above {
            vah.get(index)
                .is_some_and(|level| candles[index].close() > level)
        } else {
            val.get(index)
                .is_some_and(|level| candles[index].close() < level)
        };
        if !same {
            return false;
        }
    }
    let prior = bar - bars;
    let (Some(prior_vah), Some(prior_val), Some(prior_candle)) =
        (vah.get(prior), val.get(prior), candles.get(prior))
    else {
        return false;
    };
    let prior_close = prior_candle.close();
    prior_close >= prior_val && prior_close <= prior_vah
}

fn session_close_beyond(
    candles: &[Candle],
    extended: &ExtendedReadings,
    index: usize,
    above: bool,
) -> bool {
    let level = if above {
        extended.session_profile_vah.get(index)
    } else {
        extended.session_profile_val.get(index)
    };
    level.is_some_and(|level| {
        if above {
            candles[index].close() > level
        } else {
            candles[index].close() < level
        }
    })
}

fn session_profile_acceptance(
    candles: &[Candle],
    extended: &ExtendedReadings,
    bar: usize,
    bars: usize,
) -> bool {
    let bars = bars.max(1);
    if bar + 1 < bars {
        return false;
    }
    let Some(session) = extended.profile_session_ids.get(bar).copied().flatten() else {
        return false;
    };
    let current_above = extended
        .session_profile_vah
        .get(bar)
        .is_some_and(|level| candles[bar].close() > level);
    let current_below = extended
        .session_profile_val
        .get(bar)
        .is_some_and(|level| candles[bar].close() < level);
    if !current_above && !current_below {
        return false;
    }
    for offset in 0..bars {
        let index = bar - offset;
        if extended.profile_session_ids.get(index).copied().flatten() != Some(session)
            || !session_close_beyond(candles, extended, index, current_above)
        {
            return false;
        }
    }
    // Acceptance is a transition, not a condition that stays true: emit once
    // when the streak reaches `bars`, and re-arm only after leaving this side
    // or starting a new session.
    if bar >= bars {
        let prior = bar - bars;
        if extended.profile_session_ids.get(prior).copied().flatten() == Some(session)
            && session_close_beyond(candles, extended, prior, current_above)
        {
            return false;
        }
    }
    true
}
