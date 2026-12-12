//! Trader-overview rendering.

use std::io::{self, Write};

/// Render the trader overview.
pub(crate) fn overview(
    writer: &mut dyn Write,
    overview: &quantrule_api::Overview,
) -> io::Result<()> {
    super::layout::navigation_strip(writer, "Home")?;
    writeln!(writer)?;
    let counts = overview.counts;
    writeln!(
        writer,
        "counts: active_runs={} recent_results={} pending_decisions={} baselines={} datasets={}",
        counts.active_runs,
        counts.recent_results,
        counts.pending_decisions,
        counts.baselines,
        counts.datasets
    )?;
    writeln!(writer, "active_runs: {}", overview.active_runs.len())?;
    for run in &overview.active_runs {
        writeln!(
            writer,
            "{} status={} config={} data={} submitted={}",
            run.run_id,
            run.status.as_str(),
            run.config_id,
            run.data_version,
            run.submitted_at
        )?;
    }
    writeln!(writer, "recent_results: {}", overview.recent_results.len())?;
    for run in &overview.recent_results {
        writeln!(
            writer,
            "{} status={} config={} data={} submitted={} elapsed_ms={} return={} drawdown={} trades={} profit_factor={} digest={}",
            run.run_id,
            run.status.as_str(),
            run.config_id,
            run.data_version,
            run.submitted_at,
            run.elapsed_ms
                .map_or_else(|| String::from("none"), |value| value.to_string()),
            run.total_return
                .map_or_else(|| String::from("none"), |value| value.to_string()),
            run.max_drawdown
                .map_or_else(|| String::from("none"), |value| value.to_string()),
            run.trades
                .map_or_else(|| String::from("none"), |value| value.to_string()),
            run.profit_factor
                .map_or_else(|| String::from("none"), |value| value.to_string()),
            run.digest
                .as_ref()
                .map_or_else(|| String::from("none"), ToString::to_string)
        )?;
    }
    writeln!(
        writer,
        "pending_decisions: {}",
        overview.pending_decisions.len()
    )?;
    for row in &overview.pending_decisions {
        writeln!(
            writer,
            "{} tier={} submitted={}",
            row.improvement_id,
            row.tier.as_str(),
            row.submitted_at.as_deref().unwrap_or("none")
        )?;
    }
    writeln!(writer, "baselines: {}", overview.baselines.len())?;
    for baseline in &overview.baselines {
        writeln!(
            writer,
            "{} tier={} accepted_on={} run={}",
            baseline.baseline_id,
            baseline.tier.as_str(),
            baseline.accepted_on,
            baseline.run_id.as_deref().unwrap_or("none")
        )?;
    }
    writeln!(
        writer,
        "latest_datasets: {}",
        overview.latest_datasets.len()
    )?;
    for dataset in &overview.latest_datasets {
        writeln!(
            writer,
            "{} name={} candles={} first_bar={} last_bar={}",
            dataset.data_version,
            dataset.name,
            dataset.candles,
            dataset.first_bar,
            dataset.last_bar
        )?;
    }
    Ok(())
}
