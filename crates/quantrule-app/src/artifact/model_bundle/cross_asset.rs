//! Cross-asset panel artifact rendering.
//!
//! The cross-asset domain model publishes the evaluation bar's OHLCV identity
//! and the panel readings aligned at the same timestamp. A missing panel row is
//! null, never forward-filled.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::artifacts::{available_at_timestamp, optional};

/// The cross-asset readings for one evaluation bar from the aligned panel.
///
/// A timestamp absent from the common panel is null, never forward-filled.
pub(super) fn cross_asset_readings_csv(
    run: &quantrule_model::spec::v2::SpecRun,
    timestamp_convention: &str,
) -> Result<String, String> {
    let panel = run
        .panel_readings()
        .ok_or_else(|| "a cross-asset artifact needs a v2 panel run".to_owned())?;
    let instrument = run.instrument();
    let series = panel
        .instruments
        .get(instrument)
        .ok_or_else(|| format!("the evaluated instrument {instrument} is absent from the panel"))?;
    let timeframe_secs = run.evaluation_timeframe_secs();
    let timeframe = run
        .base()
        .timeframe(timeframe_secs)
        .ok_or_else(|| format!("the evaluation timeframe {timeframe_secs}s is absent"))?;
    let positions: BTreeMap<i64, usize> = panel
        .timestamps
        .iter()
        .enumerate()
        .map(|(position, timestamp)| (*timestamp, position))
        .collect();
    let mut csv = String::from(
        "timeframe_secs,bar,timestamp,open,high,low,close,volume,relative_strength,leader_return,lead_lag,breadth,co_movement,dispersion,relative_strength_slope,leadership_rotation,cross_asset_spread,available_at\n",
    );
    for bar in 0..timeframe.len() {
        let Some(candle) = timeframe.candle(bar) else {
            continue;
        };
        let position = positions.get(&candle.timestamp()).copied();
        let value = |series: &[Option<f64>]| -> String {
            position
                .and_then(|position| series.get(position).copied().flatten())
                .map_or_else(String::new, |value| value.to_string())
        };
        let _ = writeln!(
            csv,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            timeframe_secs,
            bar,
            candle.timestamp(),
            candle.open(),
            candle.high(),
            candle.low(),
            candle.close(),
            optional(candle.volume()),
            value(&series.relative_strength),
            value(&series.leader_return),
            value(&series.lead_lag),
            value(&series.breadth),
            value(&series.co_movement),
            value(&series.dispersion),
            value(&series.relative_strength_slope),
            value(&series.leadership_rotation),
            value(&series.cross_asset_spread),
            available_at_timestamp(candle.timestamp(), timeframe_secs, timestamp_convention),
        );
    }
    Ok(csv)
}
