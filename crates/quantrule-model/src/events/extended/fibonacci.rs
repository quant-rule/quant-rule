//! Fibonacci retracement, extension, reaction, invalidation, and confluence
//! event detection.
//!
//! Tests are causal: a candidate pivot never produces a level, and a reaction
//! is appended only on its confirmation bar with `occurred_bar_index` naming
//! the original test bar.

use super::shared::push_confirmed_with_reference;
use super::{
    Candle, EventRecord, EventType, ExtendedEventConfig, ExtendedReadings, Readings, codes, push,
    push_with_reference,
};
pub use crate::events::source_codes::FIBONACCI_SOURCE_CODE;

const RETRACEMENT_CODES: [u32; 5] = [236, 382, 500, 618, 786];
const EXTENSION_CODES: [u32; 3] = [1272, 1618, 2618];

struct OpenTest {
    ratio: u32,
    level: f64,
    test_bar: usize,
    direction: i8,
    leg_id: u64,
}

pub(super) fn fibonacci_events(
    candles: &[Candle],
    readings: &Readings,
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    events: &mut Vec<EventRecord>,
) {
    let timeframe = config.timeframe_secs();
    let tolerance_factor = config.fib_test_atr();
    let mut open: Vec<OpenTest> = Vec::new();
    let mut previous_state: Option<f64> = None;
    let mut last_direction: Option<i8> = None;
    let mut last_emitted_leg: Option<u64> = None;
    let mut previous_leg_id: Option<u64> = None;
    let mut previous_active = false;
    for bar in 0..candles.len() {
        let candle = candles[bar];
        let close = candle.close();
        let state = extended.fib_leg_state.get(bar);
        let current_leg_id = extended.fib_leg_ids.get(bar).copied().flatten();
        let atr = readings.atr14.get(bar).filter(|atr| *atr > 0.0);
        let previous_tolerance = bar
            .checked_sub(1)
            .and_then(|previous| readings.atr14.get(previous))
            .filter(|atr| *atr > 0.0)
            .map(|atr| tolerance_factor * atr);
        if let Some(direction) = extended.fib_direction.get(bar) {
            last_direction = Some(if direction > 0.0 { 1 } else { -1 });
        }
        if state == Some(2.0) {
            let leg_id = current_leg_id;
            let should_emit = match leg_id {
                Some(id) => last_emitted_leg != Some(id),
                None => previous_state != Some(2.0),
            };
            if should_emit {
                let direction = extended
                    .fib_leg_directions
                    .get(bar)
                    .copied()
                    .flatten()
                    .map(|value| -value)
                    .or_else(|| last_direction.map(|value| -value))
                    .unwrap_or(0);
                let origin = extended
                    .fib_leg_origins
                    .get(bar)
                    .copied()
                    .flatten()
                    .or_else(|| extended.fib_origin.get(bar));
                push(
                    events,
                    codes::LEVEL_FIB_INVALIDATION,
                    EventType::Level,
                    3,
                    FIBONACCI_SOURCE_CODE,
                    timeframe,
                    bar,
                    direction,
                    Some(close),
                    origin,
                );
                if let Some(id) = leg_id {
                    last_emitted_leg = Some(id);
                }
            }
            open.clear();
            previous_state = state;
            previous_leg_id = current_leg_id;
            previous_active = false;
            continue;
        }

        let active = state == Some(1.0) && current_leg_id.is_some();
        if !active {
            open.clear();
        } else if !previous_active || previous_leg_id != current_leg_id {
            // A new confirmed leg is a new episode boundary even when its
            // low, high, and direction equal the superseded leg.
            open.clear();
        }
        if let Some(leg_id) = current_leg_id {
            open.retain(|test| test.leg_id == leg_id);
        } else {
            open.clear();
        }
        let previous_same_leg =
            active && previous_active && previous_leg_id == current_leg_id && bar > 0;
        previous_state = state;
        previous_leg_id = current_leg_id;
        previous_active = active;

        let Some(atr) = atr else {
            // A missing or non-positive ATR suppresses new tests and
            // confirmations, but it does not pause the episode clock.
            let horizon = config.fib_reaction_bars();
            open.retain(|test| bar < test.test_bar + horizon);
            continue;
        };
        let tolerance = tolerance_factor * atr;

        if active {
            let leg_id = current_leg_id.unwrap_or_default();
            let direction = extended
                .fib_direction
                .get(bar)
                .map(|value| if value > 0.0 { 1 } else { -1 })
                .unwrap_or(0);
            let retracement_levels = [
                extended.fib_236.get(bar),
                extended.fib_382.get(bar),
                extended.fib_500.get(bar),
                extended.fib_618.get(bar),
                extended.fib_786.get(bar),
            ];
            let previous_levels = [
                if previous_same_leg {
                    extended.fib_236.get(bar - 1)
                } else {
                    None
                },
                if previous_same_leg {
                    extended.fib_382.get(bar - 1)
                } else {
                    None
                },
                if previous_same_leg {
                    extended.fib_500.get(bar - 1)
                } else {
                    None
                },
                if previous_same_leg {
                    extended.fib_618.get(bar - 1)
                } else {
                    None
                },
                if previous_same_leg {
                    extended.fib_786.get(bar - 1)
                } else {
                    None
                },
            ];
            for (index, ratio) in RETRACEMENT_CODES.into_iter().enumerate() {
                let Some(level) = retracement_levels[index] else {
                    continue;
                };
                let hit = touched(&candle, level, tolerance);
                let previous_touched = previous_tolerance.is_some_and(|previous_tolerance| {
                    previous_levels[index].is_some_and(|previous| {
                        touched(&candles[bar - 1], previous, previous_tolerance)
                    })
                });
                if hit && !previous_touched {
                    push_with_reference(
                        events,
                        codes::LEVEL_FIB_TEST,
                        EventType::Level,
                        1,
                        FIBONACCI_SOURCE_CODE,
                        timeframe,
                        bar,
                        direction,
                        Some(ratio),
                        Some(close),
                        Some(level),
                    );
                    if !open.iter().any(|test| {
                        test.ratio == ratio && test.test_bar == bar && test.leg_id == leg_id
                    }) {
                        open.push(OpenTest {
                            ratio,
                            level,
                            test_bar: bar,
                            direction,
                            leg_id,
                        });
                    }
                }
            }
            let extension_levels = [
                extended.fib_1272.get(bar),
                extended.fib_1618.get(bar),
                extended.fib_2618.get(bar),
            ];
            let previous_extensions = [
                if previous_same_leg {
                    extended.fib_1272.get(bar - 1)
                } else {
                    None
                },
                if previous_same_leg {
                    extended.fib_1618.get(bar - 1)
                } else {
                    None
                },
                if previous_same_leg {
                    extended.fib_2618.get(bar - 1)
                } else {
                    None
                },
            ];
            for (index, ratio) in EXTENSION_CODES.into_iter().enumerate() {
                let Some(level) = extension_levels[index] else {
                    continue;
                };
                let touched_now = touched(&candle, level, tolerance);
                let previous_touched = previous_tolerance.is_some_and(|previous_tolerance| {
                    previous_extensions[index].is_some_and(|previous| {
                        touched(&candles[bar - 1], previous, previous_tolerance)
                    })
                });
                if touched_now && !previous_touched {
                    push_with_reference(
                        events,
                        codes::LEVEL_FIB_EXTENSION_TEST,
                        EventType::Level,
                        1,
                        FIBONACCI_SOURCE_CODE,
                        timeframe,
                        bar,
                        direction,
                        Some(ratio),
                        Some(close),
                        Some(level),
                    );
                }
            }
            if let Some(cluster) = extended.fib_confluence_price.get(bar) {
                let count = extended
                    .fib_confluence_count
                    .get(bar)
                    .map(|value| value as u32);
                let touched_now = touched(&candle, cluster, tolerance);
                let previous_cluster = if previous_same_leg {
                    extended.fib_confluence_price.get(bar - 1)
                } else {
                    None
                };
                let previous_touched = previous_tolerance.is_some_and(|previous_tolerance| {
                    previous_cluster.is_some_and(|previous| {
                        touched(&candles[bar - 1], previous, previous_tolerance)
                    })
                });
                if touched_now && !previous_touched {
                    push_with_reference(
                        events,
                        codes::LEVEL_FIB_CONFLUENCE_TEST,
                        EventType::Level,
                        1,
                        FIBONACCI_SOURCE_CODE,
                        timeframe,
                        bar,
                        0,
                        count,
                        Some(close),
                        Some(cluster),
                    );
                }
            }
        }

        if !active {
            open.clear();
            continue;
        }
        let reaction_distance = config.fib_reaction_atr() * atr;
        let break_distance = config.fib_break_atr() * atr;
        let horizon = config.fib_reaction_bars();
        let mut kept = Vec::with_capacity(open.len());
        for test in open {
            if bar <= test.test_bar {
                kept.push(test);
                continue;
            }
            let up = test.direction > 0;
            let reacted = if up {
                close > test.level + reaction_distance
            } else {
                close < test.level - reaction_distance
            };
            let broke = if up {
                close < test.level - break_distance
            } else {
                close > test.level + break_distance
            };
            if reacted {
                push_confirmed_with_reference(
                    events,
                    codes::SIGNAL_FIB_REACTION,
                    EventType::Signal,
                    19,
                    FIBONACCI_SOURCE_CODE,
                    timeframe,
                    test.test_bar,
                    bar,
                    test.direction,
                    Some(test.ratio),
                    Some(close),
                    Some(test.level),
                );
                continue;
            }
            if broke {
                push_with_reference(
                    events,
                    codes::LEVEL_FIB_BREAK,
                    EventType::Level,
                    3,
                    FIBONACCI_SOURCE_CODE,
                    timeframe,
                    bar,
                    -test.direction,
                    Some(test.ratio),
                    Some(close),
                    Some(test.level),
                );
                continue;
            }
            if bar < test.test_bar + horizon {
                kept.push(test);
            }
        }
        open = kept;
    }
}

fn touched(candle: &Candle, level: f64, tolerance: f64) -> bool {
    candle.high() >= level - tolerance && candle.low() <= level + tolerance
}
