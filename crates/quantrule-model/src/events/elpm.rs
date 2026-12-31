//! Estimated liquidation-pressure event detection.
//!
//! The detector reads only the derived scalar imbalance series. It is pure and
//! causal: it compares the current closed bar with the previous closed bar and
//! emits one threshold-crossing event at the current bar.

use super::extended::push;
use super::source_codes::LIQUIDATION_PRESSURE_SOURCE_CODE;
use super::{EventRecord, EventType, codes};
use crate::elpm_pressure::{LiquidationPressureReadings, PRESSURE_EVENT_THRESHOLD};

/// Computes the registered liquidation-pressure threshold events.
///
/// A positive imbalance means near-price short-liquidation pressure dominates
/// and emits a bullish (+1) signal when it crosses above the threshold. A
/// negative imbalance means near-price long-liquidation pressure dominates and
/// emits a bearish (-1) signal when it crosses below the negative threshold.
/// Equality at the threshold is not a cross; a missing previous/current value
/// suppresses the event.
#[must_use]
pub fn liquidation_pressure_events(
    readings: &[LiquidationPressureReadings],
    timeframe_secs: u64,
) -> Vec<EventRecord> {
    let mut events = Vec::new();
    for bar in 1..readings.len() {
        let (Some(previous), Some(current)) =
            (readings[bar - 1].imbalance, readings[bar].imbalance)
        else {
            continue;
        };
        if current > PRESSURE_EVENT_THRESHOLD && previous <= PRESSURE_EVENT_THRESHOLD {
            push(
                &mut events,
                codes::SIGNAL_LIQUIDATION_PRESSURE_IMBALANCE,
                EventType::Signal,
                1,
                LIQUIDATION_PRESSURE_SOURCE_CODE,
                timeframe_secs,
                bar,
                1,
                Some(current),
                Some(PRESSURE_EVENT_THRESHOLD),
            );
        } else if current < -PRESSURE_EVENT_THRESHOLD && previous >= -PRESSURE_EVENT_THRESHOLD {
            push(
                &mut events,
                codes::SIGNAL_LIQUIDATION_PRESSURE_IMBALANCE,
                EventType::Signal,
                1,
                LIQUIDATION_PRESSURE_SOURCE_CODE,
                timeframe_secs,
                bar,
                -1,
                Some(current),
                Some(-PRESSURE_EVENT_THRESHOLD),
            );
        }
    }
    events
}

#[cfg(test)]
mod tests {
    use super::*;

    fn readings(imbalances: &[Option<f64>]) -> Vec<LiquidationPressureReadings> {
        imbalances
            .iter()
            .map(|value| LiquidationPressureReadings {
                long_share: value.map(|imbalance| (1.0 - imbalance) / 2.0),
                short_share: value.map(|imbalance| (1.0 + imbalance) / 2.0),
                imbalance: *value,
                abs_imbalance: value.map(f64::abs),
            })
            .collect()
    }

    #[test]
    fn liquidation_pressure_imbalance_row_contract() {
        let series = readings(&[
            Some(0.0),
            Some(0.05),
            Some(0.10),
            Some(0.11),
            Some(0.20),
            Some(-0.11),
            Some(-0.20),
            Some(0.11),
            None,
            Some(0.50),
        ]);
        let events = liquidation_pressure_events(&series, 3_600);
        assert_eq!(events.len(), 3);
        assert!(events.iter().all(|event| {
            event.event_code == codes::SIGNAL_LIQUIDATION_PRESSURE_IMBALANCE
                && event.event_type == EventType::Signal
                && event.event_subtype_code == 1
                && event.source_code == LIQUIDATION_PRESSURE_SOURCE_CODE
                && event.timeframe_secs == 3_600
                && event.available_bar_index == event.occurred_bar_index
        }));
        assert_eq!(events[0].occurred_bar_index, 3);
        assert_eq!(events[0].direction_code, 1);
        assert_eq!(events[0].primary_value, Some(0.11));
        assert_eq!(events[0].reference_value, Some(PRESSURE_EVENT_THRESHOLD));
        assert_eq!(events[1].occurred_bar_index, 5);
        assert_eq!(events[1].direction_code, -1);
        assert_eq!(events[1].primary_value, Some(-0.11));
        assert_eq!(events[1].reference_value, Some(-PRESSURE_EVENT_THRESHOLD));
        assert_eq!(events[2].occurred_bar_index, 7);
        assert_eq!(events[2].direction_code, 1);

        // Equality, repeated same-side bars, missing bars, and empty series
        // emit nothing; appending or changing later bars never changes earlier
        // events.
        assert!(liquidation_pressure_events(&[], 3_600).is_empty());
        assert!(
            liquidation_pressure_events(&readings(&[Some(0.10), Some(0.10)]), 3_600).is_empty()
        );
        assert!(
            liquidation_pressure_events(&readings(&[Some(-0.10), Some(-0.10)]), 3_600).is_empty()
        );
        assert!(
            liquidation_pressure_events(&readings(&[Some(0.11), Some(0.20)]), 3_600).is_empty()
        );
        let base = readings(&[Some(0.0), Some(0.11), Some(0.2)]);
        let mut extended = base.clone();
        extended.push(LiquidationPressureReadings {
            long_share: Some(0.0),
            short_share: Some(1.0),
            imbalance: Some(-1.0),
            abs_imbalance: Some(1.0),
        });
        assert_eq!(
            liquidation_pressure_events(&base, 3_600),
            liquidation_pressure_events(&extended, 3_600)[..1]
        );
        assert_eq!(
            liquidation_pressure_events(&base, 3_600),
            liquidation_pressure_events(&base, 3_600)
        );
    }
}
