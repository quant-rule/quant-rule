//! Run submission, detail, table, and artifact rendering.

use std::io::{self, Write};

use quantrule_api::{
    ReportEmailPreview, ReportEmailReceipt, RunAnalysis, RunDetail, RunLineage, RunReport,
    RunState, RunSummary,
};

use super::stage::stage_status;

/// Render a run submission.
pub(crate) fn run_submit(
    writer: &mut dyn Write,
    run_id: &str,
    status: RunState,
    created: bool,
) -> io::Result<()> {
    writeln!(writer, "run_id: {run_id}")?;
    writeln!(writer, "status: {}", status.as_str())?;
    writeln!(writer, "created: {created}")
}
/// Render one appended run annotation.
pub(crate) fn run_annotation(
    writer: &mut dyn Write,
    annotation: &quantrule_api::RunAnnotation,
) -> io::Result<()> {
    writeln!(writer, "run_id: {}", annotation.run_id)?;
    writeln!(writer, "version: {}", annotation.version)?;
    writeln!(writer, "owner: {}", annotation.owner)?;
    writeln!(writer, "note: {}", annotation.note)?;
    writeln!(writer, "tags: {}", annotation.tags.join(","))?;
    writeln!(writer, "created_at: {}", annotation.created_at)
}

/// Render one run's annotation history, newest first.
pub(crate) fn run_annotations(
    writer: &mut dyn Write,
    annotations: &quantrule_api::RunAnnotations,
) -> io::Result<()> {
    writeln!(writer, "run_id: {}", annotations.run_id)?;
    writeln!(writer, "versions: {}", annotations.versions.len())?;
    for version in &annotations.versions {
        writeln!(
            writer,
            "version {}: owner={} note={} tags={} created_at={}",
            version.version,
            version.owner,
            version.note,
            version.tags.join(","),
            version.created_at
        )?;
    }
    Ok(())
}

/// Render one on-demand report-email receipt.
pub(crate) fn run_email(writer: &mut dyn Write, receipt: &ReportEmailReceipt) -> io::Result<()> {
    writeln!(writer, "sent: {}", receipt.sent)?;
    writeln!(writer, "recipient: {}", receipt.recipient)?;
    writeln!(
        writer,
        "email_id: {}",
        receipt.email_id.as_deref().unwrap_or("none")
    )?;
    writeln!(
        writer,
        "sent_at: {}",
        receipt.sent_at.as_deref().unwrap_or("none")
    )?;
    writeln!(
        writer,
        "reason: {}",
        receipt.reason.as_deref().unwrap_or("none")
    )?;
    writeln!(
        writer,
        "message_bytes: {}",
        receipt
            .message_bytes
            .map_or_else(|| "none".to_owned(), |bytes| bytes.to_string())
    )?;
    if receipt.sent {
        writeln!(writer, "attachments: {}", receipt.attachments.len())?;
        for attachment in &receipt.attachments {
            writeln!(
                writer,
                "attachment: name={} kind={} content_type={} bytes={} sha256={} included={} reason={}",
                attachment.name,
                attachment.kind.as_str(),
                attachment.content_type,
                attachment.bytes,
                attachment.sha256,
                attachment.included,
                attachment.reason.as_deref().unwrap_or("none")
            )?;
        }
    } else {
        writeln!(writer, "attachments: not returned (no new message)")?;
    }
    Ok(())
}

/// Render a side-effect-free email preview.
pub(crate) fn report_email_preview(
    writer: &mut dyn Write,
    preview: &ReportEmailPreview,
) -> io::Result<()> {
    writeln!(writer, "document_kind: {}", preview.document_kind)?;
    writeln!(writer, "source_id: {}", preview.source_id)?;
    writeln!(
        writer,
        "baseline_id: {}",
        preview.baseline_id.as_deref().unwrap_or("none")
    )?;
    writeln!(writer, "recipient: {}", preview.recipient)?;
    writeln!(writer, "subject: {}", preview.subject)?;
    writeln!(writer, "message_bytes: {}", preview.message_bytes)?;
    writeln!(
        writer,
        "already_sent: {}",
        if preview.already_sent {
            "true"
        } else {
            "false"
        }
    )?;
    writeln!(writer, "attachments: {}", preview.attachments.len())?;
    for attachment in &preview.attachments {
        writeln!(
            writer,
            "attachment: name={} kind={} content_type={} bytes={} sha256={} included={} reason={}",
            attachment.name,
            attachment.kind.as_str(),
            attachment.content_type,
            attachment.bytes,
            attachment.sha256,
            attachment.included,
            attachment.reason.as_deref().unwrap_or("none")
        )?;
    }
    writeln!(writer, "body:")?;
    for line in preview.body_text.lines() {
        writeln!(writer, "  {line}")?;
    }
    Ok(())
}

/// Render a run report over published portfolio metrics.
pub(crate) fn run_report(writer: &mut dyn Write, report: &RunReport) -> io::Result<()> {
    writeln!(writer, "run_id: {}", report.run_id)?;
    writeln!(writer, "status: {}", report.status.as_str())?;
    writeln!(writer, "data_version: {}", report.data_version)?;
    writeln!(
        writer,
        "config_hash: {}",
        report
            .config_hash
            .as_ref()
            .map_or_else(|| "unavailable".to_owned(), ToString::to_string)
    )?;
    writeln!(
        writer,
        "model_artifact_id: {}",
        report
            .model_artifact_id
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    writeln!(
        writer,
        "digest: {}",
        report
            .digest
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    writeln!(writer, "available: {}", report.available)?;
    writeln!(writer, "note: {}", report.note.as_deref().unwrap_or("none"))?;
    let Some(metrics) = &report.metrics else {
        writeln!(writer, "metrics: unavailable")?;
        return Ok(());
    };
    writeln!(writer, "initial_cash: {}", metrics.initial_cash)?;
    writeln!(writer, "final_equity: {}", metrics.final_equity)?;
    writeln!(writer, "total_return: {}", metrics.total_return)?;
    writeln!(writer, "realized_pnl: {}", metrics.realized_pnl)?;
    writeln!(writer, "unrealized_pnl: {}", metrics.unrealized_pnl)?;
    writeln!(writer, "gross_pnl: {}", metrics.gross_pnl)?;
    writeln!(writer, "net_pnl: {}", metrics.net_pnl)?;
    writeln!(writer, "execution_fees: {}", metrics.execution_fees)?;
    writeln!(writer, "commission: {}", metrics.commission)?;
    writeln!(writer, "funding_paid: {}", metrics.funding_paid)?;
    writeln!(writer, "funding_received: {}", metrics.funding_received)?;
    writeln!(writer, "max_drawdown: {}", metrics.max_drawdown)?;
    writeln!(
        writer,
        "max_drawdown_duration_bars: {}",
        metrics.max_drawdown_duration_bars
    )?;
    writeln!(writer, "trades: {}", metrics.trades)?;
    writeln!(writer, "wins: {}", metrics.wins)?;
    writeln!(writer, "losses: {}", metrics.losses)?;
    writeln!(writer, "win_rate: {}", option(metrics.win_rate))?;
    writeln!(writer, "profit_factor: {}", option(metrics.profit_factor))?;
    writeln!(writer, "average_trade: {}", option(metrics.average_trade))?;
    writeln!(
        writer,
        "average_hold_bars: {}",
        option(metrics.average_hold_bars)
    )?;
    writeln!(writer, "exposure: {}", option(metrics.exposure))?;
    writeln!(writer, "halted: {}", metrics.halted)?;
    writeln!(writer, "monthly_returns: {}", metrics.monthly_returns.len())?;
    let monthly: Vec<f64> = metrics
        .monthly_returns
        .iter()
        .filter_map(|month| month.return_fraction)
        .collect();
    writeln!(
        writer,
        "monthly_sparkline: {}",
        super::layout::sparkline(&monthly)
    )?;
    for month in &metrics.monthly_returns {
        writeln!(
            writer,
            "monthly {}-{:02}: {}",
            month.year,
            month.month,
            option(month.return_fraction)
        )?;
    }
    Ok(())
}

fn option(value: Option<f64>) -> String {
    value.map_or_else(|| String::from("none"), |value| value.to_string())
}

/// Render one derived run analysis.
pub(crate) fn run_analysis(
    writer: &mut dyn Write,
    analysis: &RunAnalysis,
    color: bool,
    section_filter: Option<&str>,
    _profile: &str,
) -> io::Result<()> {
    let paint = super::layout::Painter::new(color);
    paint.status(
        writer,
        "STATUS",
        &format!(
            "{} {}",
            super::layout::state_glyph(analysis.status.as_str()),
            analysis.status.as_str()
        ),
        super::layout::state_role(analysis.status.as_str()),
    )?;
    paint.field(
        writer,
        "PERIOD",
        &format!(
            "{}..{} ({} days, {} points)",
            analysis.period.from.as_deref().unwrap_or("none"),
            analysis.period.to.as_deref().unwrap_or("none"),
            analysis.period.days,
            analysis.period.observations
        ),
    )?;
    let source_digest = analysis
        .source_digest
        .as_ref()
        .map_or_else(|| "none".to_owned(), ToString::to_string);
    paint.field(writer, "SOURCE", &source_digest)?;
    paint.field(
        writer,
        "ASSUMPTIONS",
        &format!(
            "rf={:.2}%  confidence={:.0}%  resamples={}  paths={}  seed={}  obs/yr={}",
            analysis.assumptions.risk_free_rate * 100.0,
            analysis.assumptions.confidence * 100.0,
            analysis.assumptions.bootstrap_resamples,
            analysis.assumptions.monte_carlo_paths,
            analysis.assumptions.seed,
            analysis
                .assumptions
                .periods_per_year
                .map_or_else(|| String::from("none"), |value| format!("{value:.1}"))
        ),
    )?;
    paint.field(
        writer,
        "AVAILABLE",
        if analysis.available { "true" } else { "false" },
    )?;
    if let Some(note) = analysis.note.as_deref() {
        paint.field(writer, "NOTE", note)?;
    }
    if !analysis.available {
        return Ok(());
    }

    let headline = crate::command::generated::METRIC_HEADLINE;
    let summary = section_filter.is_none() || section_filter == Some("summary");
    if summary {
        paint.heading(writer, "HEADLINE")?;
    }
    for id in headline {
        if !summary {
            break;
        }
        if let Some(metric) = analysis.metrics.iter().find(|metric| metric.id == *id) {
            let role = metric_role(metric);
            let value = metric_text(metric);
            let spark = if *id == "total_return" {
                let series: Vec<f64> = analysis
                    .monthly_returns
                    .iter()
                    .filter_map(|month| month.return_fraction)
                    .collect();
                super::layout::sparkline(&series)
            } else {
                String::new()
            };
            writeln!(
                writer,
                "  {:<22} {}  {}",
                metric.id.replace('_', " ").to_uppercase(),
                paint.paint(role, &value),
                spark
            )?;
        }
    }

    for section in [
        "trades",
        "returns",
        "risk",
        "risk_adjusted",
        "benchmark",
        "costs",
        "statistics",
        "exposure",
        "regime",
    ] {
        if let Some(filter) = section_filter
            && section != filter
        {
            continue;
        }
        let rows: Vec<_> = analysis
            .metrics
            .iter()
            .filter(|metric| metric.section == section)
            .collect();
        if rows.is_empty() {
            continue;
        }
        paint.heading(writer, &section.replace('_', " ").to_uppercase())?;
        for metric in rows {
            let role = metric_role(metric);
            writeln!(
                writer,
                "  {:<32} {:>16}  {:<8} {:<9} {}",
                metric.id,
                paint.paint(role, &metric_text(metric)),
                metric.unit,
                metric.source,
                metric.reason.as_deref().unwrap_or(metric.status.as_str())
            )?;
        }
    }

    if summary || section_filter == Some("robustness") {
        paint.heading(writer, "ROBUSTNESS")?;
        for check in &analysis.checks {
            let role = match check.status.as_str() {
                "pass" => super::layout::Role::Positive,
                "fail" => super::layout::Role::Negative,
                "not_recorded" | "unavailable" => super::layout::Role::Caution,
                "not_applicable" => super::layout::Role::Neutral,
                _ => super::layout::Role::Info,
            };
            writeln!(
                writer,
                "  {:<28} {:<18} {}",
                check.id,
                paint.paint(role, &check.status),
                check.reason.as_deref().unwrap_or("none")
            )?;
        }
    }

    paint.heading(writer, "VIEWS")?;
    writeln!(writer, "  charts  trades  equity  compare")?;
    paint.footer(
        writer,
        "NEXT",
        &format!("quantrule run charts {} ./charts", analysis.run_id),
    )?;
    paint.footer(writer, "HELP", "help metrics")
}

fn metric_text(metric: &quantrule_api::AnalysisMetric) -> String {
    let Some(value) = metric.value else {
        return "—".to_owned();
    };
    let signed = matches!(
        metric.id.as_str(),
        "total_return"
            | "annualized_return"
            | "cagr"
            | "expectancy"
            | "expectancy_return"
            | "daily_return_mean"
            | "monthly_return_mean"
            | "best_month"
            | "worst_month"
            | "best_year"
            | "worst_year"
            | "benchmark_return"
            | "excess_return"
            | "alpha_annualized"
            | "gross_return"
            | "net_return"
            | "average_win"
            | "average_loss"
            | "largest_win"
            | "largest_loss"
            | "median_trade_return"
    );
    match metric.unit.as_str() {
        "fraction" if signed => format!("{:+0.2}%", value * 100.0),
        "fraction" => format!("{:.2}%", value * 100.0),
        "currency" if signed => format!("{value:+.2}"),
        "currency" => format!("{value:.2}"),
        "count" => format!("{value:.0}"),
        "days" => format!("{value:.1}d"),
        "bars" => format!("{value:.0} bars"),
        "bps" => format!("{value:.2} bps"),
        "ratio" => format!("{value:.3}"),
        _ => format!("{value:.3}"),
    }
}

fn metric_role(metric: &quantrule_api::AnalysisMetric) -> super::layout::Role {
    if metric.status != "available" || metric.value.is_none() {
        return super::layout::Role::Neutral;
    }
    match metric.section.as_str() {
        "costs" => super::layout::Role::Cost,
        "statistics" | "risk_adjusted" | "benchmark" => super::layout::Role::Evaluation,
        _ if metric.id.contains("drawdown") => super::layout::Role::Negative,
        _ if metric.direction == "higher" && metric.value.unwrap_or(0.0) >= 0.0 => {
            super::layout::Role::Positive
        }
        _ if metric.direction == "lower" && metric.id.contains("loss") => {
            super::layout::Role::Negative
        }
        _ => super::layout::Role::Info,
    }
}

/// Render one chart export result.
pub(crate) fn run_charts(
    writer: &mut dyn Write,
    run_id: &str,
    directory: &str,
    files: &[(String, u64)],
    color: bool,
    _profile: &str,
) -> io::Result<()> {
    let paint = super::layout::Painter::new(color);
    writeln!(writer, "run_id: {run_id}")?;
    paint.status(
        writer,
        "WRITTEN",
        &format!("{} files", files.len()),
        super::layout::Role::Positive,
    )?;
    paint.field(writer, "DIRECTORY", directory)?;
    for (name, bytes) in files {
        writeln!(writer, "  {:<32} {:>10} bytes", name, bytes)?;
    }
    paint.footer(writer, "GALLERY", &format!("{directory}/index.html"))?;
    paint.footer(writer, "HELP", "help run charts")
}

/// Render a run detail.
pub(crate) fn run_detail(writer: &mut dyn Write, detail: &RunDetail) -> io::Result<()> {
    writeln!(writer, "run_id: {}", detail.run_id)?;
    writeln!(writer, "status: {}", detail.status.as_str())?;
    writeln!(writer, "owner: {}", detail.owner)?;
    writeln!(writer, "data_version: {}", detail.provenance.data_version)?;
    writeln!(
        writer,
        "config_hash: {}",
        detail
            .provenance
            .config_hash
            .as_ref()
            .map_or_else(|| "unavailable".to_owned(), ToString::to_string)
    )?;
    writeln!(writer, "model_version: {}", detail.provenance.model_version)?;
    writeln!(
        writer,
        "model_artifact_id: {}",
        detail
            .model_artifact_id
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    writeln!(
        writer,
        "image_digest: {}",
        detail
            .provenance
            .image_digest
            .as_ref()
            .map_or_else(|| "unavailable".to_owned(), ToString::to_string)
    )?;
    if let Some(selection) = &detail.model_selection {
        writeln!(writer, "model_selection: {} models", selection.models.len())?;
        for entry in &selection.models {
            writeln!(
                writer,
                "  model {} artifact={} baseline={}",
                entry.model_id,
                entry.model_artifact_id,
                entry.baseline_ref.as_deref().unwrap_or("none")
            )?;
        }
    }
    writeln!(writer, "stages: {}", detail.stages.len())?;
    for stage in &detail.stages {
        writeln!(
            writer,
            "stage {}: {} {}",
            stage.name.as_str(),
            stage_status(stage.state),
            elapsed(stage.elapsed_ms)
        )?;
    }
    writeln!(writer, "artifacts: {}", detail.artifacts.len())?;
    for artifact in &detail.artifacts {
        writeln!(
            writer,
            "artifact {}: bytes={} sha256={}",
            artifact.name, artifact.bytes, artifact.sha256
        )?;
    }
    writeln!(
        writer,
        "digest: {}",
        detail
            .digest
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    writeln!(
        writer,
        "error: {}",
        detail.error.as_deref().unwrap_or("none")
    )
}

/// Render a run's recorded research artifact lineage.
pub(crate) fn run_lineage(writer: &mut dyn Write, lineage: &RunLineage) -> io::Result<()> {
    writeln!(writer, "run_id: {}", lineage.run_id)?;
    writeln!(writer, "recorded_at: {}", lineage.recorded_at)?;
    writeln!(writer, "references: {}", lineage.references.len())?;
    for (index, reference) in lineage.references.iter().enumerate() {
        write!(
            writer,
            "reference {index}: kind={} id={} hash={}",
            reference.kind, reference.id, reference.hash
        )?;
        if let Some(pack) = &reference.pack {
            write!(
                writer,
                " pack_kind={} pack_name={} pack_version={} pack_owner={} pack_state={}",
                pack.kind, pack.name, pack.version, pack.owner, pack.state
            )?;
        }
        writeln!(writer)?;
    }
    Ok(())
}

/// Render the run table.
pub(crate) fn run_list(writer: &mut dyn Write, runs: &[RunSummary]) -> io::Result<()> {
    let mut rows = runs.to_vec();
    rows.sort_by(|left, right| {
        right
            .submitted_at
            .cmp(&left.submitted_at)
            .then_with(|| left.run_id.cmp(&right.run_id))
    });
    writeln!(writer, "runs: {}", rows.len())?;
    for run in rows {
        writeln!(
            writer,
            "{} status={} config={} data={} submitted={} elapsed={}",
            run.run_id,
            run.status.as_str(),
            run.config_id,
            run.data_version,
            run.submitted_at,
            elapsed(run.elapsed_ms)
        )?;
    }
    Ok(())
}
/// Render a downloaded artifact set.
pub(crate) fn fetched(
    writer: &mut dyn Write,
    run_id: &str,
    directory: &str,
    artifacts: &[(String, u64, String, String)],
) -> io::Result<()> {
    writeln!(writer, "run_id: {run_id}")?;
    writeln!(writer, "directory: {directory}")?;
    for (name, bytes, digest, path) in artifacts {
        writeln!(
            writer,
            "artifact {name}: bytes={bytes} sha256={digest} written={path}"
        )?;
    }
    Ok(())
}
fn elapsed(value: Option<u64>) -> String {
    value.map_or_else(|| String::from("-"), |value| format!("{value}ms"))
}

/// Render a run's published trades.
pub(crate) fn run_trades(
    writer: &mut dyn Write,
    trades: &quantrule_api::RunTrades,
) -> io::Result<()> {
    writeln!(writer, "run_id: {}", trades.run_id)?;
    writeln!(writer, "status: {}", trades.status.as_str())?;
    writeln!(writer, "available: {}", trades.available)?;
    writeln!(writer, "note: {}", trades.note.as_deref().unwrap_or("none"))?;
    writeln!(writer, "total: {}", trades.total)?;
    writeln!(writer, "limit: {}", trades.limit)?;
    for trade in &trades.trades {
        writeln!(
            writer,
            "trade {}: side={} quantity={} entry={}@{} exit={}@{} gross={} fees={} commission={} funding={} net={} return={} hold={} reason={}",
            trade.trade_id,
            trade.side,
            trade.quantity,
            trade.entry_time,
            trade.entry_price,
            trade.exit_time,
            trade.exit_price,
            trade.gross_pnl,
            trade.execution_fees,
            trade.commission,
            trade.funding,
            trade.net_pnl,
            option(trade.return_fraction),
            trade.hold_bars,
            trade.exit_reason,
        )?;
    }
    Ok(())
}

/// Render a run's published equity and drawdown series.
pub(crate) fn run_equity(
    writer: &mut dyn Write,
    equity: &quantrule_api::RunEquity,
) -> io::Result<()> {
    writeln!(writer, "run_id: {}", equity.run_id)?;
    writeln!(writer, "status: {}", equity.status.as_str())?;
    writeln!(writer, "available: {}", equity.available)?;
    writeln!(writer, "note: {}", equity.note.as_deref().unwrap_or("none"))?;
    writeln!(writer, "points: {}", equity.points.len())?;
    for point in &equity.points {
        writeln!(
            writer,
            "equity {}: cash={} position={} equity={} peak={} drawdown={}",
            point.date,
            point.cash,
            point.position_value,
            point.equity,
            point.peak_equity,
            point.drawdown,
        )?;
    }
    Ok(())
}

/// Render a comparison of two runs' published metrics.
pub(crate) fn run_compare(
    writer: &mut dyn Write,
    comparison: &quantrule_api::RunComparison,
) -> io::Result<()> {
    writeln!(writer, "candidate_run_id: {}", comparison.candidate_run_id)?;
    writeln!(writer, "baseline_run_id: {}", comparison.baseline_run_id)?;
    writeln!(
        writer,
        "candidate_status: {}",
        comparison.candidate_status.as_str()
    )?;
    writeln!(
        writer,
        "baseline_status: {}",
        comparison.baseline_status.as_str()
    )?;
    writeln!(writer, "available: {}", comparison.available)?;
    writeln!(
        writer,
        "note: {}",
        comparison.note.as_deref().unwrap_or("none")
    )?;
    for row in &comparison.rows {
        writeln!(
            writer,
            "metric {}: candidate={} baseline={} delta={} direction={}",
            row.metric,
            option(row.candidate),
            option(row.baseline),
            option(row.delta),
            row.direction,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_api::{Digest, MonthlyReturn, RunId, RunMetrics};

    fn report() -> RunReport {
        RunReport {
            run_id: RunId(Digest::sha256(b"run")),
            status: RunState::Succeeded,
            data_version: Digest::sha256(b"data"),
            config_hash: Some(Digest::sha256(b"config")),
            model_artifact_id: None,
            digest: Some(Digest::sha256(b"digest")),
            available: true,
            note: None,
            metrics: Some(RunMetrics {
                initial_cash: 10_000.0,
                final_equity: 10_200.0,
                total_return: 0.02,
                realized_pnl: 200.0,
                unrealized_pnl: 0.0,
                gross_pnl: 210.0,
                net_pnl: 200.0,
                execution_fees: 5.0,
                commission: 5.0,
                funding_paid: 0.0,
                funding_received: 0.0,
                max_drawdown: 0.01,
                max_drawdown_duration_bars: 3,
                trades: 2,
                wins: 1,
                losses: 1,
                win_rate: Some(0.5),
                profit_factor: Some(2.0),
                average_trade: Some(100.0),
                average_hold_bars: Some(4.0),
                exposure: None,
                halted: false,
                monthly_returns: vec![MonthlyReturn {
                    year: 2026,
                    month: 12,
                    return_fraction: Some(0.02),
                }],
            }),
        }
    }

    fn text(report: &RunReport) -> String {
        let mut out = Vec::new();
        run_report(&mut out, report).expect("render");
        String::from_utf8(out).expect("utf8")
    }

    #[test]
    fn a_report_prints_the_published_metrics_and_months() {
        let text = text(&report());
        assert!(text.contains("available: true"));
        assert!(text.contains("total_return: 0.02"));
        assert!(text.contains("profit_factor: 2"));
        assert!(text.contains("monthly 2026-12: 0.02"));
        assert!(text.contains("monthly_sparkline:"));
        assert!(text.contains("exposure: none"));
    }

    #[test]
    fn a_report_email_receipt_prints_the_sent_and_repeat_forms() {
        let sent = ReportEmailReceipt {
            sent: true,
            recipient: "operator@quantrule.test".to_owned(),
            email_id: Some("email-1".to_owned()),
            sent_at: Some("2026-12-06T12:00:00Z".to_owned()),
            reason: None,
            message_bytes: Some(2048),
            attachments: vec![quantrule_api::ReportEmailAttachment {
                name: "run-report.pdf".to_owned(),
                kind: quantrule_api::ReportEmailAttachmentKind::RunReportPdf,
                content_type: "application/pdf".to_owned(),
                bytes: 1024,
                sha256: quantrule_api::Digest::sha256(b"%PDF-"),
                included: true,
                reason: None,
            }],
        };
        let mut out = Vec::new();
        run_email(&mut out, &sent).expect("render");
        let text = String::from_utf8(out).expect("utf8");
        assert!(text.starts_with(
            "sent: true\nrecipient: operator@quantrule.test\nemail_id: email-1\n\
             sent_at: 2026-12-06T12:00:00Z\nreason: none\nmessage_bytes: 2048\nattachments: 1\n"
        ));
        assert!(text.contains(
            "attachment: name=run-report.pdf kind=run_report_pdf content_type=application/pdf bytes=1024"
        ));
        assert!(text.contains("included=true reason=none"));

        let repeat = ReportEmailReceipt {
            sent: false,
            recipient: "operator@quantrule.test".to_owned(),
            email_id: None,
            sent_at: None,
            reason: Some("already_sent".to_owned()),
            message_bytes: None,
            attachments: Vec::new(),
        };
        let mut out = Vec::new();
        run_email(&mut out, &repeat).expect("render");
        let text = String::from_utf8(out).expect("utf8");
        assert!(text.contains("email_id: none"));
        assert!(text.contains("reason: already_sent"));
        assert!(text.contains("message_bytes: none"));
        assert!(text.contains("attachments: not returned (no new message)"));
    }
    #[test]
    fn an_unavailable_report_prints_the_note_and_no_metrics() {
        let mut value = report();
        value.available = false;
        value.note = Some("the run is queued".to_owned());
        value.metrics = None;
        let text = text(&value);
        assert!(text.contains("available: false"));
        assert!(text.contains("note: the run is queued"));
        assert!(text.contains("metrics: unavailable"));
        assert!(!text.contains("total_return"));
    }

    fn analysis() -> RunAnalysis {
        serde_json::from_value(serde_json::json!({
            "schema": "quantrule.run-analysis/v1",
            "run_id": format!("sha256:{}", "a".repeat(64)),
            "status": "succeeded",
            "available": true,
            "note": null,
            "source_digest": format!("sha256:{}", "b".repeat(64)),
            "sources": [],
            "period": {
                "from": "2025-01-01T00:00:00Z",
                "to": "2025-12-31T00:00:00Z",
                "days": 365,
                "observations": 252
            },
            "assumptions": {
                "risk_free_rate": 0.0,
                "confidence": 0.95,
                "bootstrap_resamples": 5000,
                "monte_carlo_paths": 5000,
                "seed": 0,
                "periods_per_year": 252,
                "benchmark_basis": "price_return_no_costs",
                "regime_rule": "trailing_20d_2pct_median_vol"
            },
            "metrics": [
                {"id": "total_return", "section": "returns", "value": 0.124, "unit": "fraction", "direction": "higher", "source": "published", "status": "available", "reason": null, "observations": 252},
                {"id": "win_rate", "section": "trades", "value": 0.548, "unit": "fraction", "direction": "higher", "source": "published", "status": "available", "reason": null, "observations": 142},
                {"id": "max_drawdown", "section": "risk", "value": 0.084, "unit": "fraction", "direction": "lower", "source": "published", "status": "available", "reason": null, "observations": 252}
            ],
            "checks": [
                {"id": "look_ahead_bias", "status": "covered_by_test_suite", "reason": "workspace_causality_tests"}
            ],
            "monthly_returns": [],
            "yearly_returns": [],
            "regimes": []
        }))
        .expect("the analysis fixture")
    }

    #[test]
    fn the_section_filter_prints_only_the_named_section() {
        let mut out = Vec::new();
        run_analysis(&mut out, &analysis(), false, Some("risk"), "default").expect("render");
        let text = String::from_utf8(out).expect("utf8");
        assert!(text.contains("RISK"));
        assert!(text.contains("max_drawdown"));
        assert!(!text.contains("WIN RATE"));
        assert!(!text.contains("HEADLINE"));
        assert!(!text.contains("TRADES"));
    }

    #[test]
    fn an_unavailable_analysis_prints_availability_and_the_note() {
        let mut value = analysis();
        value.available = false;
        value.note = Some("the run is queued".to_owned());
        let mut out = Vec::new();
        run_analysis(&mut out, &value, false, None, "default").expect("render");
        let text = String::from_utf8(out).expect("utf8");
        assert!(text.contains("AVAILABLE"), "{text}");
        assert!(text.contains("false"), "{text}");
        assert!(text.contains("NOTE"), "{text}");
        assert!(text.contains("the run is queued"), "{text}");
        assert!(!text.contains("HEADLINE"), "{text}");
        assert!(!text.contains("ROBUSTNESS"), "{text}");
    }

    #[test]
    fn the_plain_writer_makes_the_analysis_ascii() {
        let mut out = Vec::new();
        {
            let mut writer = super::super::AsciiWriter::new(&mut out);
            run_analysis(&mut writer, &analysis(), false, None, "default").expect("render");
        }
        let text = String::from_utf8(out).expect("utf8");
        assert!(
            text.is_ascii(),
            "the plain analysis carried a non-ASCII byte"
        );
        assert!(text.contains("OK succeeded"));
    }

    #[test]
    fn metric_formatting_matches_the_cross_client_fixture() {
        let fixture: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../../tests/fixtures/client-parity/metric-format.json"
        ))
        .expect("the metric formatting fixture");
        for row in fixture {
            let metric = quantrule_api::AnalysisMetric {
                id: row["id"].as_str().expect("id").to_owned(),
                section: "trades".to_owned(),
                value: row["value"].as_f64(),
                unit: row["unit"].as_str().expect("unit").to_owned(),
                direction: "higher".to_owned(),
                source: "derived".to_owned(),
                status: if row["value"].is_null() {
                    "unavailable".to_owned()
                } else {
                    "available".to_owned()
                },
                reason: None,
                observations: None,
            };
            assert_eq!(
                super::metric_text(&metric),
                row["expected"].as_str().expect("expected"),
                "{}",
                metric.id
            );
        }
    }
}
