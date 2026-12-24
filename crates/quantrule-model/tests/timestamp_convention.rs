//! Timestamp-convention equivalence for session readings and spec as-of.
//!
//! An open-convention bar at `t` and a close-convention copy at
//! `t + interval` describe the same logical bar. Session membership and spec
//! as-of selection must be identical for both copies.

use quantrule_data::{Candle, TimestampConvention};
use quantrule_model::events::EventType;
use quantrule_model::input::{MarketStateConfig, TimeframeInput};
use quantrule_model::run::ModelRun;
use quantrule_model::spec::{
    ModelSpec, SPEC_SCHEMA, SpecCondition, SpecEvent, SpecExpression, SpecState, SpecStateField,
};

const M5: u64 = 300;
const M15: u64 = 900;
const H1: u64 = 3_600;
const BASE: i64 = 1_700_000_100;

fn candle(index: usize, timestamp: i64, close: f64, volume: f64) -> Candle {
    let open = close - 0.1;
    Candle::new(
        index as u64,
        timestamp,
        open,
        open.max(close) + 0.4,
        open.min(close) - 0.4,
        close,
        Some(volume),
    )
    .expect("the generated candle is valid")
}

fn wave(count: usize, interval: u64, timestamp_base: i64) -> Vec<Candle> {
    (0..count)
        .map(|index| {
            let phase = index as f64 * 0.17;
            let close = 100.0 + (phase).sin() * 4.0 + index as f64 * 0.01;
            let timestamp = timestamp_base + index as i64 * interval as i64;
            candle(index, timestamp, close, 10.0 + (index % 7) as f64)
        })
        .collect()
}

fn aggregate(candles: &[Candle], factor: usize, close_stamp: bool) -> Vec<Candle> {
    candles
        .chunks_exact(factor)
        .enumerate()
        .map(|(index, chunk)| {
            let open = chunk[0].open();
            let close = chunk[chunk.len() - 1].close();
            let high = chunk
                .iter()
                .map(Candle::high)
                .fold(f64::NEG_INFINITY, f64::max);
            let low = chunk.iter().map(Candle::low).fold(f64::INFINITY, f64::min);
            let volume = chunk.iter().filter_map(Candle::volume).sum();
            let timestamp = if close_stamp {
                chunk[chunk.len() - 1].timestamp()
            } else {
                chunk[0].timestamp()
            };
            Candle::new(
                index as u64,
                timestamp,
                open,
                high,
                low,
                close,
                Some(volume),
            )
            .expect("the aggregated candle is valid")
        })
        .collect()
}

fn config(convention: TimestampConvention) -> MarketStateConfig {
    let mut config = MarketStateConfig::default();
    config.set_timestamp_convention(convention);
    config
}

fn model(candles: &[Candle], timeframe_secs: u64, convention: TimestampConvention) -> ModelRun {
    ModelRun::compute(
        &[TimeframeInput {
            timeframe_secs,
            candles,
        }],
        &config(convention),
    )
}

#[test]
fn close_convention_model_session_events_match_open_convention() {
    let open_candles = wave(48, H1, BASE);
    let close_candles: Vec<Candle> = open_candles
        .iter()
        .map(|candle| {
            Candle::new(
                candle.series_index(),
                candle.timestamp() + H1 as i64,
                candle.open(),
                candle.high(),
                candle.low(),
                candle.close(),
                candle.volume(),
            )
            .expect("the close candle is valid")
        })
        .collect();
    let open_run = model(&open_candles, H1, TimestampConvention::Open);
    let close_run = model(&close_candles, H1, TimestampConvention::Close);
    let open = open_run.timeframe(H1).expect("open model");
    let close = close_run.timeframe(H1).expect("close model");
    assert_eq!(open.session_readings(), close.session_readings());
    assert_eq!(open.session_events(), close.session_events());
    assert_eq!(open.all_events(), close.all_events());
}

#[test]
fn spec_as_of_is_equivalent_under_open_and_close_conventions() {
    let m5_open = wave(240, M5, BASE);
    let m15_open = aggregate(&m5_open, 3, false);

    let m5_close: Vec<Candle> = m5_open
        .iter()
        .map(|candle| {
            Candle::new(
                candle.series_index(),
                candle.timestamp() + M5 as i64,
                candle.open(),
                candle.high(),
                candle.low(),
                candle.close(),
                candle.volume(),
            )
            .expect("the close candle is valid")
        })
        .collect();
    let m15_close = aggregate(&m5_close, 3, true);

    let mut open_config = config(TimestampConvention::Open);
    open_config.set_max_timeframe_secs(14_400);
    let open_run = ModelRun::compute(
        &[
            TimeframeInput {
                timeframe_secs: M5,
                candles: &m5_open,
            },
            TimeframeInput {
                timeframe_secs: M15,
                candles: &m15_open,
            },
        ],
        &open_config,
    );
    let close_run = ModelRun::compute(
        &[
            TimeframeInput {
                timeframe_secs: M5,
                candles: &m5_close,
            },
            TimeframeInput {
                timeframe_secs: M15,
                candles: &m15_close,
            },
        ],
        &config(TimestampConvention::Close),
    );
    assert_eq!(
        open_run.timeframe(M15).expect("open M15").states_at(80),
        close_run.timeframe(M15).expect("close M15").states_at(80)
    );

    let spec = ModelSpec {
        schema: SPEC_SCHEMA.to_string(),
        id: "timestamp-convention".to_string(),
        ladder: vec![M5, M15],
        evaluation_timeframe_secs: M5,
        conditions: vec![
            SpecCondition {
                id: "macd-up".to_string(),
                expression: SpecExpression::State(SpecState {
                    state: SpecStateField::MacdState,
                    timeframe_secs: M15,
                    equals: 1,
                }),
            },
            SpecCondition {
                id: "breakout".to_string(),
                expression: SpecExpression::Event(SpecEvent {
                    event_code: quantrule_model::events::codes::SIGNAL_OPENING_RANGE_BREAKOUT,
                    event_type: EventType::Signal,
                    subtype: 23,
                    source: 51,
                    timeframe_secs: M15,
                    direction: Some(1),
                    within_bars: 0,
                }),
            },
        ],
    };
    let open_eval = spec.evaluate(&open_run).expect("open evaluation");
    let close_eval = spec.evaluate(&close_run).expect("close evaluation");
    assert_eq!(open_eval, close_eval);
    assert!(
        open_eval.conditions[0].true_count > 0,
        "the fixture must exercise the higher-timeframe state"
    );
}
