//! Shared evaluator input-contract checks.
//!
//! Both the typed model-claim evaluator and the model-prediction evaluator read
//! recorded CSV bundles. This module owns the continuity rules that keep a
//! malformed or gapped series from being counted as a contiguous forward
//! horizon. It performs no I/O; the callers read the CSV rows.

/// Validate an ordered single-timeframe observed series.
///
/// `bars` is `(bar_index, timestamp)` in file order. Bar indices must be
/// consecutive, timestamps must be present, strictly increasing, and aligned to
/// a whole number of `timeframe_secs` steps. A jump larger than one step is a
/// legitimate market gap and is counted; outcomes whose horizon spans that gap
/// are excluded separately by the callers. Returns the number of gaps.
///
/// # Errors
///
/// Returns a message when a bar, timestamp, or step is malformed.
pub(super) fn validate_series(
    context: &str,
    timeframe_secs: i64,
    bars: &[(i64, Option<i64>)],
) -> Result<usize, String> {
    if timeframe_secs <= 0 {
        return Err(format!("{context}: timeframe_secs must be positive"));
    }
    let mut gaps = 0_usize;
    let mut previous: Option<(i64, i64)> = None;
    for (bar, timestamp) in bars {
        let Some(timestamp) = timestamp else {
            return Err(format!("{context}: missing timestamp at bar {bar}"));
        };
        if let Some((previous_bar, previous_timestamp)) = previous {
            if *bar != previous_bar + 1 {
                return Err(format!(
                    "{context}: non-continuous bar sequence {previous_bar} -> {bar}"
                ));
            }
            let delta = *timestamp - previous_timestamp;
            if delta <= 0 || delta % timeframe_secs != 0 {
                return Err(format!(
                    "{context}: timestamp is not aligned to the {timeframe_secs}s series at bar {bar}"
                ));
            }
            if delta > timeframe_secs {
                gaps += 1;
            }
        }
        previous = Some((*bar, *timestamp));
    }
    Ok(gaps)
}

/// Whether `start..=end` is a contiguous sequence of timestamps at the series
/// step. A missing timestamp or a market gap makes the window ineligible.
pub(super) fn continuous_window(
    timestamps: &[Option<i64>],
    timeframe_secs: i64,
    start: usize,
    end: usize,
) -> bool {
    if end >= timestamps.len() || start > end || timeframe_secs <= 0 {
        return false;
    }
    let Some(mut previous) = timestamps[start] else {
        return false;
    };
    for timestamp in &timestamps[start + 1..=end] {
        let Some(timestamp) = timestamp else {
            return false;
        };
        if *timestamp - previous != timeframe_secs {
            return false;
        }
        previous = *timestamp;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_continuous_series_has_no_gaps() {
        let bars = [(0, Some(100)), (1, Some(200)), (2, Some(300))];
        assert_eq!(validate_series("fixture", 100, &bars), Ok(0));
    }

    #[test]
    fn a_market_gap_is_counted_but_a_window_spanning_it_is_ineligible() {
        let bars = [(0, Some(100)), (1, Some(200)), (2, Some(500))];
        assert_eq!(validate_series("fixture", 100, &bars), Ok(1));
        let timestamps: Vec<Option<i64>> = bars.iter().map(|(_, timestamp)| *timestamp).collect();
        assert!(continuous_window(&timestamps, 100, 0, 1));
        assert!(!continuous_window(&timestamps, 100, 1, 2));
        assert!(!continuous_window(&timestamps, 100, 0, 2));
    }

    #[test]
    fn malformed_series_are_rejected() {
        assert!(
            validate_series("fixture", 100, &[(0, None), (1, Some(200))]).is_err(),
            "missing timestamp accepted"
        );
        assert!(
            validate_series("fixture", 100, &[(0, Some(100)), (2, Some(200))]).is_err(),
            "missing bar accepted"
        );
        assert!(
            validate_series("fixture", 100, &[(0, Some(100)), (1, Some(150))]).is_err(),
            "misaligned timestamp accepted"
        );
        assert!(
            validate_series("fixture", 100, &[(0, Some(100)), (1, Some(100))]).is_err(),
            "duplicate timestamp accepted"
        );
    }
}
