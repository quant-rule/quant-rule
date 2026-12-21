//! Coupled opening-range promotion.
//!
//! The coupled model publishes the London opening-range breakout and fade as
//! `signal` events. The core and extended batches keep their old shape so the
//! spec path can still compute its own configurable session batch exactly once.

use quantrule_data::Candle;
use quantrule_model::events::{EventType, codes};
use quantrule_model::input::{MarketStateConfig, TimeframeInput};
use quantrule_model::report::FlatReport;
use quantrule_model::run::ModelRun;
use quantrule_model::spec::{ModelSpec, SPEC_SCHEMA, SpecCondition, SpecEvent, SpecExpression};
use quantrule_model::timeframe::TimeframeModel;

const HOUR: i64 = 3_600;

fn candle(index: usize, open: f64, high: f64, low: f64, close: f64) -> Candle {
    Candle::new(
        index as u64,
        1_704_067_200 + index as i64 * HOUR,
        open,
        high,
        low,
        close,
        Some(1_000.0),
    )
    .expect("the test candle is valid")
}

fn series() -> Vec<Candle> {
    (0..48)
        .map(|index| {
            // 2024-01-02 10:00 UTC is index 34. The first two London-session
            // bars are 32 and 33 (08:00 and 09:00 UTC in January).
            if index == 34 {
                candle(index, 100.2, 102.5, 100.1, 102.0)
            } else {
                let base = 100.0 + (index as f64 * 0.1).sin();
                candle(index, base, base + 0.5, base - 0.5, base + 0.1)
            }
        })
        .collect()
}

#[test]
fn the_coupled_model_publishes_the_opening_range_signal_once() {
    let candles = series();
    let model = TimeframeModel::compute(
        &TimeframeInput {
            timeframe_secs: 3_600,
            candles: &candles,
        },
        &MarketStateConfig::default(),
    )
    .expect("the fixture produces a model");

    let promoted = model
        .session_events()
        .iter()
        .filter(|event| event.event_code == codes::SIGNAL_OPENING_RANGE_BREAKOUT)
        .count();
    assert_eq!(promoted, 1, "the coupled run publishes one breakout event");
    assert!(
        model
            .all_events()
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_OPENING_RANGE_BREAKOUT),
        "the merged batch carries the promoted event"
    );
    assert!(
        !model
            .events()
            .iter()
            .any(|event| event.event_code == codes::SIGNAL_OPENING_RANGE_BREAKOUT),
        "the core batch stays free of the session batch"
    );
}

#[test]
fn promoted_session_events_reach_the_flat_report_and_v1_spec() {
    let candles = series();
    let run = ModelRun::compute(
        &[TimeframeInput {
            timeframe_secs: 3_600,
            candles: &candles,
        }],
        &MarketStateConfig::default(),
    );
    let report = FlatReport::compute(&run, &[3_600]);
    let timeframe = &report.timeframes[0];
    assert!(
        timeframe
            .events
            .extended_by_source
            .iter()
            .any(|source| source.source_code == 51 && source.count >= 1),
        "the flat report must count the promoted opening-range event"
    );
    let spec = ModelSpec {
        schema: SPEC_SCHEMA.to_string(),
        id: "opening-range".to_string(),
        ladder: vec![3_600],
        evaluation_timeframe_secs: 3_600,
        conditions: vec![SpecCondition {
            id: "breakout".to_string(),
            expression: SpecExpression::Event(SpecEvent {
                event_code: codes::SIGNAL_OPENING_RANGE_BREAKOUT,
                event_type: EventType::Signal,
                subtype: 23,
                source: 51,
                timeframe_secs: 3_600,
                direction: Some(1),
                within_bars: 0,
            }),
        }],
    };
    let evaluation = spec.evaluate(&run).expect("the v1 spec evaluates");
    assert!(
        evaluation.conditions[0].true_count >= 1,
        "the v1 spec must see the promoted opening-range event"
    );
}

#[test]
fn the_coupled_promotion_is_causal_and_deterministic() {
    let candles = series();
    let full = TimeframeModel::compute(
        &TimeframeInput {
            timeframe_secs: 3_600,
            candles: &candles,
        },
        &MarketStateConfig::default(),
    )
    .expect("the fixture produces a model");

    for cutoff in [33, 34, 35, candles.len()] {
        let prefix = TimeframeModel::compute(
            &TimeframeInput {
                timeframe_secs: 3_600,
                candles: &candles[..cutoff],
            },
            &MarketStateConfig::default(),
        )
        .expect("the prefix produces a model");
        let expected: Vec<_> = full
            .session_events()
            .iter()
            .filter(|event| event.available_bar_index < cutoff)
            .copied()
            .collect();
        assert_eq!(prefix.session_events(), expected, "prefix {cutoff}");
    }

    let repeated = TimeframeModel::compute(
        &TimeframeInput {
            timeframe_secs: 3_600,
            candles: &candles,
        },
        &MarketStateConfig::default(),
    )
    .expect("the fixture produces a model");
    assert_eq!(full, repeated);
}
