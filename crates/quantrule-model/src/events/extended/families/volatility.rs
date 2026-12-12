//! Volatility-asymmetry events: high and low upside-share crossings.

use crate::events::{EventRecord, EventType, codes};
use crate::readings::{ExtendedReadings, volatility};

use super::super::shared::{cross_down_value, cross_up_value, push};
use super::super::{ExtendedEventConfig, VOLATILITY_ASYMMETRY_SOURCE_CODE};

pub(super) fn events(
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
