//! Deterministic partition purge and embargo arithmetic.
//!
//! The D6 allocation contract separates label-overlap purge from the
//! dependence-risk embargo. Both are expressed in whole bars for a declared
//! timeframe so a split is reproducible and never uses a wall-clock default.

/// Bars excluded around a partition boundary to purge forward outcome labels
/// that cross the boundary.
///
/// `horizon_bars` is the declared forward horizon in one-hour bars;
/// `timeframe_secs` is the evaluation timeframe. The result is rounded up.
#[must_use]
pub fn purge_bars(horizon_bars: u32, timeframe_secs: u64) -> u32 {
    if timeframe_secs == 0 {
        return horizon_bars;
    }
    let numerator = u64::from(horizon_bars) * 3_600;
    let bars = numerator.div_ceil(timeframe_secs);
    u32::try_from(bars).unwrap_or(u32::MAX)
}

/// Bars excluded after the label purge for dependence risk: the larger of the
/// purge horizon and the declared cross-instrument lead-lag horizon, plus one
/// common panel bar.
#[must_use]
pub fn embargo_bars(horizon_bars: u32, timeframe_secs: u64, max_lead_lag_bars: u32) -> u32 {
    purge_bars(horizon_bars, timeframe_secs)
        .max(max_lead_lag_bars)
        .saturating_add(1)
}

#[cfg(test)]
mod tests {
    use super::{embargo_bars, purge_bars};

    #[test]
    fn one_hour_twenty_bar_horizon_purges_twenty_and_embargoes_twenty_one() {
        assert_eq!(purge_bars(20, 3_600), 20);
        assert_eq!(embargo_bars(20, 3_600, 1), 21);
    }

    #[test]
    fn purge_scales_with_the_timeframe_and_embargo_uses_the_larger_bound() {
        assert_eq!(purge_bars(20, 300), 240);
        assert_eq!(embargo_bars(20, 300, 1), 241);
        assert_eq!(embargo_bars(20, 3_600, 30), 31);
    }
}
