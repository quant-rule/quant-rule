//! Reading-metric outcome definitions for the typed-claim evaluator.
//!
//! Each supported metric has one explicit definition; unknown metrics return an
//! error rather than falling back. Outcome windows spanning a timestamp gap are
//! excluded by the caller-visible `outcome_for`.

use super::Row;
use crate::improvement::model_eval;

pub(super) const READING_METRICS: [&str; 8] = [
    "abs_return_atr",
    "range_atr",
    "realized_range_atr",
    "downside_atr",
    "tail_loss_atr",
    "drawdown_atr",
    "mfe_atr",
    "mae_atr",
];

pub(super) fn outcome_for(
    rows: &[Row],
    index: usize,
    horizon: i64,
    metric: &str,
) -> Result<Option<f64>, String> {
    if horizon <= 0 {
        return Ok(None);
    }
    let horizon = usize::try_from(horizon).map_err(|_| "horizon is too large".to_owned())?;
    let Some(entry) = rows.get(index) else {
        return Ok(None);
    };
    let Some(atr) = entry.atr else {
        return Ok(None);
    };
    let Some(end) = index.checked_add(horizon).filter(|end| *end < rows.len()) else {
        return Ok(None);
    };
    let timestamps: Vec<Option<i64>> = rows[index..=end].iter().map(|row| row.timestamp).collect();
    if !model_eval::continuous_window(&timestamps, entry.timeframe_secs, 0, horizon) {
        return Ok(None);
    }
    let window = &rows[index + 1..=end];
    let max_high = window
        .iter()
        .map(|row| row.high)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_low = window
        .iter()
        .map(|row| row.low)
        .fold(f64::INFINITY, f64::min);
    let min_close = window
        .iter()
        .map(|row| row.close)
        .fold(f64::INFINITY, f64::min);
    let exit = rows[end].close;
    let value = match metric {
        "abs_return_atr" => ((exit - entry.close).abs()) / atr,
        "range_atr" | "realized_range_atr" => (max_high - min_low) / atr,
        "downside_atr" => ((entry.close - min_low).max(0.0)) / atr,
        "tail_loss_atr" => ((entry.close - min_close).max(0.0)) / atr,
        "mfe_atr" => ((max_high - entry.close).max(0.0)) / atr,
        "mae_atr" => ((entry.close - min_low).max(0.0)) / atr,
        "drawdown_atr" => {
            let mut peak = entry.close;
            let mut drawdown = 0.0_f64;
            for row in window {
                peak = peak.max(row.close);
                drawdown = drawdown.max(peak - row.close);
            }
            drawdown / atr
        }
        other => {
            return Err(format!(
                "unsupported reading metric {other}; supported metrics are {}",
                READING_METRICS.join(", ")
            ));
        }
    };
    Ok(Some(value))
}
