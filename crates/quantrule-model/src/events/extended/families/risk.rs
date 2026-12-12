//! Downside-risk events: expansion, contraction, and regime change.

use crate::events::{EventRecord, EventType, codes};
use crate::readings::{ExtendedReadings, risk};

use super::super::shared::{cross_down_value, cross_up_value, push};
use super::super::{DOWNSIDE_RISK_SOURCE_CODE, ExtendedEventConfig};

pub(super) fn events(
    extended: &ExtendedReadings,
    config: &ExtendedEventConfig,
    bar: usize,
    out: &mut Vec<EventRecord>,
) {
    let timeframe = config.timeframe_secs();
    if cross_up_value(&extended.downside_risk, bar, risk::EXPANSION_ATR) {
        push(
            out,
            codes::SIGNAL_RISK_EXPANSION,
            EventType::Signal,
            25,
            DOWNSIDE_RISK_SOURCE_CODE,
            timeframe,
            bar,
            0,
            extended.downside_risk.get(bar),
            Some(risk::EXPANSION_ATR),
        );
    }
    if cross_down_value(&extended.downside_risk, bar, risk::CONTRACTION_ATR) {
        push(
            out,
            codes::SIGNAL_RISK_CONTRACTION,
            EventType::Signal,
            25,
            DOWNSIDE_RISK_SOURCE_CODE,
            timeframe,
            bar,
            0,
            extended.downside_risk.get(bar),
            Some(risk::CONTRACTION_ATR),
        );
    }
    if bar > 0
        && let (Some(now), Some(previous)) = (
            extended.risk_regime.get(bar),
            extended.risk_regime.get(bar - 1),
        )
        && now != previous
    {
        push(
            out,
            codes::SIGNAL_RISK_REGIME_CHANGE,
            EventType::Signal,
            3,
            DOWNSIDE_RISK_SOURCE_CODE,
            timeframe,
            bar,
            0,
            Some(now),
            Some(previous),
        );
    }
}
