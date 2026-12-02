//! Markdown and CSV report documents.

use std::io::{self, Write};

use quantrule_api::{RunMetrics, RunReport};

/// Write one report as the requested document.
pub(crate) fn report_export(
    writer: &mut dyn Write,
    report: &RunReport,
    format: &str,
) -> io::Result<()> {
    match format {
        "csv" => csv(writer, report),
        _ => markdown(writer, report),
    }
}

fn markdown(writer: &mut dyn Write, report: &RunReport) -> io::Result<()> {
    writeln!(writer, "# Run report")?;
    writeln!(writer)?;
    writeln!(writer, "- Run: {}", report.run_id)?;
    writeln!(writer, "- Status: {}", report.status.as_str())?;
    writeln!(writer, "- Data version: {}", report.data_version)?;
    writeln!(
        writer,
        "- Config hash: {}",
        report
            .config_hash
            .as_ref()
            .map_or_else(|| String::from("unavailable"), ToString::to_string)
    )?;
    writeln!(
        writer,
        "- Model artifact: {}",
        report
            .model_artifact_id
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    writeln!(
        writer,
        "- Canonical digest: {}",
        report
            .digest
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    writeln!(writer, "- Available: {}", report.available)?;
    writeln!(
        writer,
        "- Note: {}",
        report.note.as_deref().unwrap_or("none")
    )?;
    let Some(metrics) = &report.metrics else {
        return Ok(());
    };
    writeln!(writer)?;
    writeln!(writer, "| Metric | Value |")?;
    writeln!(writer, "|---|---:|")?;
    for (key, value) in metric_rows(metrics) {
        writeln!(writer, "| {key} | {value} |")?;
    }
    writeln!(writer)?;
    writeln!(writer, "| Month | Return |")?;
    writeln!(writer, "|---|---:|")?;
    for month in &metrics.monthly_returns {
        writeln!(
            writer,
            "| {}-{:02} | {} |",
            month.year,
            month.month,
            option(month.return_fraction)
        )?;
    }
    Ok(())
}

fn csv(writer: &mut dyn Write, report: &RunReport) -> io::Result<()> {
    writeln!(writer, "field,value")?;
    writeln!(writer, "run_id,{}", report.run_id)?;
    writeln!(writer, "status,{}", report.status.as_str())?;
    writeln!(writer, "data_version,{}", report.data_version)?;
    writeln!(
        writer,
        "config_hash,{}",
        report
            .config_hash
            .as_ref()
            .map_or_else(|| String::from("unavailable"), ToString::to_string)
    )?;
    writeln!(
        writer,
        "model_artifact_id,{}",
        report
            .model_artifact_id
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    writeln!(
        writer,
        "digest,{}",
        report
            .digest
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    writeln!(writer, "available,{}", report.available)?;
    writeln!(writer, "note,{}", report.note.as_deref().unwrap_or("none"))?;
    let Some(metrics) = &report.metrics else {
        return Ok(());
    };
    for (key, value) in metric_rows(metrics) {
        writeln!(writer, "metric.{key},{value}")?;
    }
    for month in &metrics.monthly_returns {
        writeln!(
            writer,
            "monthly.{}-{:02},{}",
            month.year,
            month.month,
            option(month.return_fraction)
        )?;
    }
    Ok(())
}

fn metric_rows(metrics: &RunMetrics) -> Vec<(&'static str, String)> {
    vec![
        ("initial_cash", metrics.initial_cash.to_string()),
        ("final_equity", metrics.final_equity.to_string()),
        ("total_return", metrics.total_return.to_string()),
        ("realized_pnl", metrics.realized_pnl.to_string()),
        ("unrealized_pnl", metrics.unrealized_pnl.to_string()),
        ("gross_pnl", metrics.gross_pnl.to_string()),
        ("net_pnl", metrics.net_pnl.to_string()),
        ("execution_fees", metrics.execution_fees.to_string()),
        ("commission", metrics.commission.to_string()),
        ("funding_paid", metrics.funding_paid.to_string()),
        ("funding_received", metrics.funding_received.to_string()),
        ("max_drawdown", metrics.max_drawdown.to_string()),
        (
            "max_drawdown_duration_bars",
            metrics.max_drawdown_duration_bars.to_string(),
        ),
        ("trades", metrics.trades.to_string()),
        ("wins", metrics.wins.to_string()),
        ("losses", metrics.losses.to_string()),
        ("win_rate", option(metrics.win_rate)),
        ("profit_factor", option(metrics.profit_factor)),
        ("average_trade", option(metrics.average_trade)),
        ("average_hold_bars", option(metrics.average_hold_bars)),
        ("exposure", option(metrics.exposure)),
        ("halted", metrics.halted.to_string()),
    ]
}

fn option(value: Option<f64>) -> String {
    value.map_or_else(|| String::from("none"), |value| value.to_string())
}
