//! Signal events for the trend and volatility NEW indicator wave.
//!
//! The detector reads only published causal readings and closed candles. A
//! flip or band/cloud break is recorded once on the bar that becomes knowable.

use crate::events::EventRecord;
use crate::events::EventType;
use crate::events::codes;
use crate::events::source_codes::{
    BOLLINGER_SOURCE_CODE, ICHIMOKU_SOURCE_CODE, SUPERTREND_SOURCE_CODE,
};
use crate::readings::ExtendedReadings;
use quantrule_data::Candle;

use super::{ExtendedEventConfig, push};

pub(super) fn compute(
    candles: &[Candle],
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    events: &mut Vec<EventRecord>,
) {
    let timeframe = config.timeframe_secs();
    for bar in 0..candles.len() {
        if let (Some(current), Some(previous)) = (
            extended.supertrend_direction.get(bar),
            bar.checked_sub(1)
                .and_then(|prior| extended.supertrend_direction.get(prior)),
        ) && current != previous
        {
            let direction = if current > previous { 1 } else { -1 };
            push(
                events,
                codes::SIGNAL_SUPERTREND_FLIP,
                EventType::Signal,
                3,
                SUPERTREND_SOURCE_CODE,
                timeframe,
                bar,
                direction,
                extended.supertrend.get(bar),
                Some(previous),
            );
        }

        if bar > 0
            && let (
                Some(current_upper),
                Some(current_lower),
                Some(previous_upper),
                Some(previous_lower),
            ) = (
                extended.ichimoku_cloud_upper.get(bar),
                extended.ichimoku_cloud_lower.get(bar),
                extended.ichimoku_cloud_upper.get(bar - 1),
                extended.ichimoku_cloud_lower.get(bar - 1),
            )
            && let Some(previous_close) = candles.get(bar - 1).map(Candle::close)
        {
            let close = candles[bar].close();
            if close > current_upper && previous_close <= previous_upper {
                push(
                    events,
                    codes::SIGNAL_ICHIMOKU_CLOUD_BREAK,
                    EventType::Signal,
                    18,
                    ICHIMOKU_SOURCE_CODE,
                    timeframe,
                    bar,
                    1,
                    Some(current_upper),
                    Some(close),
                );
            } else if close < current_lower && previous_close >= previous_lower {
                push(
                    events,
                    codes::SIGNAL_ICHIMOKU_CLOUD_BREAK,
                    EventType::Signal,
                    18,
                    ICHIMOKU_SOURCE_CODE,
                    timeframe,
                    bar,
                    -1,
                    Some(current_lower),
                    Some(close),
                );
            }
        }

        if bar > 0
            && let (
                Some(current_upper),
                Some(current_lower),
                Some(previous_upper),
                Some(previous_lower),
            ) = (
                extended.bollinger_upper.get(bar),
                extended.bollinger_lower.get(bar),
                extended.bollinger_upper.get(bar - 1),
                extended.bollinger_lower.get(bar - 1),
            )
            && let Some(previous_close) = candles.get(bar - 1).map(Candle::close)
        {
            let close = candles[bar].close();
            if close > current_upper && previous_close <= previous_upper {
                push(
                    events,
                    codes::SIGNAL_BOLLINGER_BREAKOUT,
                    EventType::Signal,
                    18,
                    BOLLINGER_SOURCE_CODE,
                    timeframe,
                    bar,
                    1,
                    Some(current_upper),
                    Some(close),
                );
            } else if close < current_lower && previous_close >= previous_lower {
                push(
                    events,
                    codes::SIGNAL_BOLLINGER_BREAKOUT,
                    EventType::Signal,
                    18,
                    BOLLINGER_SOURCE_CODE,
                    timeframe,
                    bar,
                    -1,
                    Some(current_lower),
                    Some(close),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::compute;
    use crate::events::codes;
    use crate::events::extended::ExtendedEventConfig;
    use crate::readings::{
        ExtendedConfig, ExtendedReadings, ReadingSeries, Readings, ReadingsConfig,
    };
    use quantrule_data::Candle;

    fn series(len: usize, values: &[(usize, f64)]) -> ReadingSeries {
        let mut values_vec = vec![None; len];
        for (bar, value) in values {
            values_vec[*bar] = Some(*value);
        }
        ReadingSeries::new(values_vec)
    }

    fn candles(len: usize) -> Vec<Candle> {
        (0..len)
            .map(|index| {
                Candle::new(
                    index as u64,
                    index as i64 * 3_600,
                    100.0,
                    100.5,
                    99.5,
                    100.0,
                    Some(1.0),
                )
                .expect("valid test candle")
            })
            .collect()
    }

    fn config() -> ExtendedEventConfig {
        ExtendedEventConfig::from_secs(3_600).expect("timeframe")
    }

    #[test]
    fn supertrend_flip_direction_reverses() {
        let values = candles(10);
        let mut extended = ExtendedReadings::empty(10);
        extended.supertrend = series(10, &[(7, 99.0), (8, 101.0)]);
        extended.supertrend_direction = series(10, &[(6, 1.0), (7, 1.0), (8, -1.0)]);
        let mut events = Vec::new();
        compute(&values, &extended, &config(), &mut events);
        let flips: Vec<_> = events
            .iter()
            .filter(|event| event.event_code == codes::SIGNAL_SUPERTREND_FLIP)
            .collect();
        assert_eq!(flips.len(), 1);
        assert_eq!(flips[0].direction_code, -1);
        assert_eq!(flips[0].available_bar_index, 8);
    }

    #[test]
    fn ichimoku_cloud_break_uses_prior_close_and_boundary() {
        let mut values = candles(6);
        values[4] =
            Candle::new(4, 4 * 3_600, 100.0, 100.5, 99.5, 100.0, Some(1.0)).expect("valid candle");
        values[5] =
            Candle::new(5, 5 * 3_600, 100.0, 103.0, 99.5, 102.0, Some(1.0)).expect("valid candle");
        let mut extended = ExtendedReadings::empty(6);
        extended.ichimoku_cloud_upper = series(6, &[(4, 101.0), (5, 101.0)]);
        extended.ichimoku_cloud_lower = series(6, &[(4, 99.0), (5, 99.0)]);
        let mut events = Vec::new();
        compute(&values, &extended, &config(), &mut events);
        let breaks: Vec<_> = events
            .iter()
            .filter(|event| event.event_code == codes::SIGNAL_ICHIMOKU_CLOUD_BREAK)
            .collect();
        assert_eq!(breaks.len(), 1);
        assert_eq!(breaks[0].direction_code, 1);
        assert_eq!(breaks[0].primary_value, Some(101.0));
        assert_eq!(breaks[0].reference_value, Some(102.0));
    }

    #[test]
    fn bollinger_breakout_emits_both_directions() {
        let mut up = candles(6);
        up[5] =
            Candle::new(5, 5 * 3_600, 100.0, 103.0, 99.5, 102.0, Some(1.0)).expect("valid candle");
        let mut down = up.clone();
        down[5] =
            Candle::new(5, 5 * 3_600, 100.0, 100.5, 97.0, 98.0, Some(1.0)).expect("valid candle");
        let mut extended = ExtendedReadings::empty(6);
        extended.bollinger_upper = series(6, &[(4, 101.0), (5, 101.0)]);
        extended.bollinger_lower = series(6, &[(4, 99.0), (5, 99.0)]);
        let mut events = Vec::new();
        compute(&up, &extended, &config(), &mut events);
        let up_event = events
            .iter()
            .find(|event| {
                event.event_code == codes::SIGNAL_BOLLINGER_BREAKOUT && event.direction_code == 1
            })
            .expect("an upper-band breakout");
        assert_eq!(up_event.primary_value, Some(101.0));
        assert_eq!(up_event.reference_value, Some(102.0));
        let mut events = Vec::new();
        let mut extended_down = extended.clone();
        extended_down.bollinger_upper = series(6, &[(4, 101.0), (5, 101.0)]);
        extended_down.bollinger_lower = series(6, &[(4, 99.0), (5, 99.0)]);
        compute(&down, &extended_down, &config(), &mut events);
        let down_event = events
            .iter()
            .find(|event| {
                event.event_code == codes::SIGNAL_BOLLINGER_BREAKOUT && event.direction_code == -1
            })
            .expect("a lower-band breakout");
        assert_eq!(down_event.primary_value, Some(99.0));
        assert_eq!(down_event.reference_value, Some(98.0));
    }

    #[test]
    fn events_are_causal_deterministic_and_safe_on_empty() {
        let mut values = candles(80);
        let readings = Readings::compute_with_config(&values, &ReadingsConfig::DEFAULT);
        let mut extended = ExtendedReadings::compute(&values, &readings, &ExtendedConfig::DEFAULT);
        extended.bollinger_upper = series(80, &[(40, 100.5), (41, 100.5)]);
        values[41] = Candle::new(41, 41 * 3_600, 100.0, 102.0, 99.0, 102.0, Some(1.0))
            .expect("valid candle");
        let mut full = Vec::new();
        compute(&values, &extended, &config(), &mut full);
        let mut again = Vec::new();
        compute(&values, &extended, &config(), &mut again);
        assert_eq!(full, again);
        let mut empty = Vec::new();
        compute(&[], &ExtendedReadings::empty(0), &config(), &mut empty);
        assert!(empty.is_empty());
    }
}
