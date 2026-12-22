//! Markdown and CSV report documents.
//!
//! Markdown uses the generated view formats for readability; CSV keeps the raw
//! published values so a spreadsheet can consume them.

use std::io::{self, Write};

use quantrule_api::{DocumentExport, RunMetrics, RunReport};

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

/// Render one server-document export receipt.
pub(crate) fn document_export(writer: &mut dyn Write, receipt: &DocumentExport) -> io::Result<()> {
    writeln!(writer, "kind: {}", receipt.kind.as_str())?;
    writeln!(writer, "source_id: {}", receipt.source_id)?;
    writeln!(writer, "document_schema: {}", receipt.document_schema)?;
    writeln!(writer, "renderer_version: {}", receipt.renderer_version)?;
    writeln!(writer, "sha256: {}", receipt.sha256)?;
    writeln!(writer, "bytes: {}", receipt.bytes)?;
    writeln!(writer, "filename: {}", receipt.filename)?;
    writeln!(
        writer,
        "saved_to: {}",
        receipt.saved_to.as_deref().unwrap_or("not saved")
    )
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
            format_optional("MonthlyReturn", "return_fraction", month.return_fraction)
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
    for (key, value) in raw_metric_rows(metrics) {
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
        (
            "initial_cash",
            format_number("RunMetrics", "initial_cash", metrics.initial_cash),
        ),
        (
            "final_equity",
            format_number("RunMetrics", "final_equity", metrics.final_equity),
        ),
        (
            "total_return",
            format_number("RunMetrics", "total_return", metrics.total_return),
        ),
        (
            "realized_pnl",
            format_number("RunMetrics", "realized_pnl", metrics.realized_pnl),
        ),
        (
            "unrealized_pnl",
            format_number("RunMetrics", "unrealized_pnl", metrics.unrealized_pnl),
        ),
        (
            "gross_pnl",
            format_number("RunMetrics", "gross_pnl", metrics.gross_pnl),
        ),
        (
            "net_pnl",
            format_number("RunMetrics", "net_pnl", metrics.net_pnl),
        ),
        (
            "execution_fees",
            format_number("RunMetrics", "execution_fees", metrics.execution_fees),
        ),
        (
            "commission",
            format_number("RunMetrics", "commission", metrics.commission),
        ),
        (
            "funding_paid",
            format_number("RunMetrics", "funding_paid", metrics.funding_paid),
        ),
        (
            "funding_received",
            format_number("RunMetrics", "funding_received", metrics.funding_received),
        ),
        (
            "max_drawdown",
            format_number("RunMetrics", "max_drawdown", metrics.max_drawdown),
        ),
        (
            "max_drawdown_duration_bars",
            metrics.max_drawdown_duration_bars.to_string(),
        ),
        ("trades", metrics.trades.to_string()),
        ("wins", metrics.wins.to_string()),
        ("losses", metrics.losses.to_string()),
        (
            "win_rate",
            format_optional("RunMetrics", "win_rate", metrics.win_rate),
        ),
        (
            "profit_factor",
            format_optional("RunMetrics", "profit_factor", metrics.profit_factor),
        ),
        (
            "average_trade",
            format_optional("RunMetrics", "average_trade", metrics.average_trade),
        ),
        (
            "average_hold_bars",
            format_optional("RunMetrics", "average_hold_bars", metrics.average_hold_bars),
        ),
        (
            "exposure",
            format_optional("RunMetrics", "exposure", metrics.exposure),
        ),
        ("halted", metrics.halted.to_string()),
    ]
}

fn raw_metric_rows(metrics: &RunMetrics) -> Vec<(&'static str, String)> {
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

fn format_optional(view: &str, field: &str, value: Option<f64>) -> String {
    match value {
        Some(value) => format_number(view, field, value),
        None => String::from("—"),
    }
}

fn format_number(view: &str, field: &str, value: f64) -> String {
    match crate::command::generated::field_format(view, field) {
        Some("percent") => format!("{:.2}%", value * 100.0),
        Some("currency") => format_currency(value),
        Some("bps") => format!("{value:.2} bps"),
        Some("r") => format!("{value:.2}R"),
        Some("duration") => format_duration(value),
        Some("signed") => format!("{value:+.2}"),
        Some(_) | None => value.to_string(),
    }
}

fn format_currency(value: f64) -> String {
    let fixed = format!("{:.2}", value.abs());
    let (whole, fraction) = fixed.split_once('.').unwrap_or((&fixed, "00"));
    let mut grouped = String::with_capacity(whole.len() + whole.len() / 3);
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    let sign = if value < 0.0 { "-" } else { "" };
    format!("{sign}{grouped}.{fraction}")
}

fn format_duration(value: f64) -> String {
    let seconds = value / 1_000.0;
    if seconds < 60.0 {
        format!("{seconds:.1}s")
    } else {
        let minutes = (seconds / 60.0).floor();
        format!("{minutes:.0}m {:.0}s", (seconds % 60.0).round())
    }
}

fn option(value: Option<f64>) -> String {
    value.map_or_else(|| String::from("none"), |value| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::{format_currency, format_duration, format_number};

    #[test]
    fn currency_groups_the_whole_part_and_keeps_the_sign() {
        assert_eq!(format_currency(10_000.0), "10,000.00");
        assert_eq!(format_currency(-12.345), "-12.35");
        assert_eq!(format_currency(0.0), "0.00");
    }

    #[test]
    fn generated_formats_match_the_shared_scale() {
        assert_eq!(format_number("RunMetrics", "total_return", 0.02), "2.00%");
        assert_eq!(
            format_number("RunMetrics", "initial_cash", 10_000.0),
            "10,000.00"
        );
        assert_eq!(format_number("RunMetrics", "profit_factor", 2.0), "2");
        assert_eq!(
            format_number("RunMetrics", "max_drawdown", -0.015),
            "-1.50%"
        );
    }

    #[test]
    fn duration_uses_seconds_then_minutes() {
        assert_eq!(format_duration(1_200.0), "1.2s");
        assert_eq!(format_duration(125_000.0), "2m 5s");
    }
}
