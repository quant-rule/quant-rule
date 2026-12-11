//! Reference topics for the shell help.
//!
//! The glossary and workflow selection guide are generated from the client
//! contract, so the shell help and the browser Help screen use one source.

use std::io::{self, Write};

use crate::command::generated;

/// Renders the precise-term glossary.
pub(super) fn render_glossary(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "{}", generated::GLOSSARY_TITLE)?;
    writeln!(writer)?;
    for (term, definition) in generated::GLOSSARY {
        writeln!(writer, "{term:<13} {definition}")?;
    }
    Ok(())
}

/// Writes one row of the workflow selection table.
///
/// The column widths are fixed so the rendered text does not depend on the
/// terminal, which keeps the help output deterministic.
fn workflow_row(
    writer: &mut impl Write,
    intention: &str,
    workflow: &str,
    start: &str,
) -> io::Result<()> {
    writeln!(writer, "  {intention:<42} {workflow:<26} {start}")
}

/// Renders the workflow selection guide.
pub(super) fn render_workflows(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "{}", generated::WORKFLOW_TITLE)?;
    writeln!(writer)?;
    writeln!(writer, "{}", generated::WORKFLOW_INTRO)?;
    writeln!(writer)?;
    workflow_row(writer, "If you want to...", "Workflow", "Start with")?;
    for (intention, workflow, start) in generated::WORKFLOWS {
        workflow_row(writer, intention, workflow, start)?;
    }
    Ok(())
}

/// Renders the panel guide.
pub(super) fn render_panels(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "{}", generated::PANEL_TITLE)?;
    writeln!(writer)?;
    for panel in generated::PANELS {
        writeln!(writer, "  {} ({}, {})", panel.title, panel.id, panel.group)?;
        writeln!(writer, "    purpose: {}", panel.purpose)?;
        writeln!(writer, "    read:    {}", panel.reading)?;
        writeln!(writer, "    actions: {}", panel.actions)?;
        writeln!(writer, "    evidence: {}", panel.evidence)?;
    }
    Ok(())
}

/// Renders the metric dictionary.
pub(super) fn render_metrics(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "{}", generated::METRIC_TITLE)?;
    writeln!(writer)?;
    let mut section = "";
    for metric in generated::METRICS {
        if metric.section != section {
            section = metric.section;
            writeln!(writer, "{section}")?;
        }
        writeln!(
            writer,
            "  {:<32} {:<30} {:<9} {}",
            metric.id, metric.label, metric.unit, metric.definition
        )?;
    }
    writeln!(writer)?;
    writeln!(
        writer,
        "Unavailable metrics keep a stable reason: no_trades, no_losses, benchmark_not_published, insufficient_observations, capacity_model_not_published, liquidity_model_not_published, impact_model_not_published, borrow_model_not_published, spread_not_published, partial_fills_not_modeled, single_instrument, requires_linked_runs."
    )?;
    Ok(())
}

/// Renders the chart dictionary.
pub(super) fn render_charts(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "{}", generated::CHART_TITLE)?;
    writeln!(writer)?;
    for chart in generated::CHARTS {
        writeln!(
            writer,
            "  {:<26} {:<12} {}",
            chart.id, chart.section, chart.definition
        )?;
    }
    Ok(())
}

/// Renders the semantic colour legend.
pub(super) fn render_colors(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "{}", generated::COLOR_TITLE)?;
    writeln!(writer)?;
    for color in generated::COLORS {
        writeln!(
            writer,
            "  {:<12} {:<10} {}",
            color.role, color.token, color.meaning
        )?;
    }
    writeln!(writer)?;
    writeln!(
        writer,
        "Colour is never the only signal: every status also has a word and a glyph."
    )?;
    Ok(())
}

/// Renders the CLI layout guide.
pub(super) fn render_layout(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "{}", generated::LAYOUT_TITLE)?;
    writeln!(writer)?;
    writeln!(writer, "{}", generated::LAYOUT_INTRO)?;
    writeln!(writer)?;
    for rule in generated::LAYOUT {
        writeln!(writer, "  {:<12} {}", rule.label, rule.value)?;
    }
    writeln!(writer)?;
    writeln!(writer, "{}", generated::LAYOUT_NOTE)?;
    Ok(())
}

/// Renders the user/profile guide.
pub(super) fn render_user(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "User and profile")?;
    writeln!(writer)?;
    writeln!(
        writer,
        "  auth whoami       who you are, active profile, available profiles"
    )?;
    writeln!(writer, "  account show      notification preferences")?;
    writeln!(writer, "  profile list      research profiles and counts")?;
    writeln!(writer, "  profile create    create a research profile")?;
    writeln!(
        writer,
        "  profile use       select the active research profile"
    )?;
    writeln!(
        writer,
        "  auth session list browser, CLI, and agent sessions"
    )?;
    writeln!(writer, "  auth token list   named agent tokens")?;
    writeln!(writer)?;
    writeln!(
        writer,
        "A profile is an organisational scope. The user and session token are the security boundary."
    )?;
    Ok(())
}
