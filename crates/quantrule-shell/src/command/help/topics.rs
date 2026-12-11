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
    writeln!(writer, "Workstation panels")?;
    writeln!(writer)?;
    for (panel, purpose, reading) in [
        (
            "Now",
            "active runs, recent results, pending decisions, baselines, data",
            "counts are server read models",
        ),
        (
            "Dashboard",
            "latest result: KPI strip, equity, report, robustness",
            "green positive, red negative, yellow caution, purple evaluation",
        ),
        (
            "Datasets",
            "dataset identity, coverage, quality, upload",
            "a data version is content identity, not a path",
        ),
        (
            "Inspect",
            "candles, timeframe ladder, coverage, events",
            "read-only inspection; diagnostic, not evidence",
        ),
        (
            "Configs",
            "configuration records, sections, diff, submit",
            "strategy is human-owned; model and execution are contracts",
        ),
        (
            "Packs",
            "strategy, execution, and portfolio definitions; signals",
            "a pack is a definition; a signal is computed alpha",
        ),
        (
            "Diagnostics",
            "model, strategy, and portfolio diagnostic stages",
            "diagnostic stages are never evidence",
        ),
        (
            "Backtests",
            "run list and the record, report, analysis, charts, trades, equity, compare tabs",
            "a succeeded run has a canonical digest",
        ),
        (
            "Analysis",
            "trade, return, risk, benchmark, cost, statistics, exposure, regime, robustness",
            "derived evaluation; missing values carry a reason",
        ),
        (
            "Charts",
            "deterministic SVG gallery and ZIP export",
            "presentation only; source values stay in the artifacts",
        ),
        (
            "Simulation",
            "chart-first hindsight research",
            "human marks are judgment, not computation",
        ),
        (
            "Programme",
            "premise, budget, partitions, cells, holdout",
            "the human approves the protocol",
        ),
        (
            "Research",
            "pre-registration, comparison, decision, baselines",
            "an accepted decision needs a canonical digest",
        ),
        (
            "Profile",
            "user, active profile, sessions, tokens, notifications",
            "a profile is organisational; the user is the security boundary",
        ),
        (
            "Connection",
            "gateway, services, version, image digest",
            "a degraded service keeps the stack reachable",
        ),
        (
            "Operations",
            "retention, cleanup, run verification",
            "runs and research memory are permanent",
        ),
        (
            "History",
            "archive and typed-confirmation erase",
            "a protected record refuses erase",
        ),
        (
            "Help",
            "commands, panels, metrics, charts, colours, glossary, workflows",
            "one reference, two clients",
        ),
    ] {
        writeln!(writer, "  {panel:<12} {purpose}")?;
        writeln!(writer, "               read: {reading}")?;
    }
    Ok(())
}

/// Renders the metric dictionary.
pub(super) fn render_metrics(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "Metric dictionary")?;
    writeln!(writer)?;
    for (section, metrics) in [
        (
            "Trades",
            "win rate, loss rate, average win/loss, average risk/reward, expectancy, profit factor, streaks, holding period, largest win/loss, median return, frequency",
        ),
        (
            "Returns",
            "total return, simple annualized return, CAGR, daily/weekly/monthly dispersion, best/worst month and year, positive share, consistency",
        ),
        (
            "Risk",
            "max/average drawdown, duration, recovery, volatility, downside deviation, VaR/CVaR, largest daily/monthly loss, configured risk, exposure, leverage",
        ),
        (
            "Risk-adjusted",
            "Sharpe, Sortino, Calmar, return/drawdown, return/volatility, recovery factor, Ulcer Index",
        ),
        (
            "Benchmark",
            "benchmark return, excess return, alpha, beta, correlation, information ratio, upside/downside capture",
        ),
        (
            "Costs",
            "commission, execution fees, funding, net costs, slippage, turnover, gross/net return, fill rate, cost drag",
        ),
        (
            "Statistics",
            "observations, standard error, bootstrap interval, t-statistic, bootstrap p-value, Monte Carlo, skew, kurtosis, autocorrelation, outlier sensitivity",
        ),
        (
            "Exposure",
            "long/short/net/gross exposure, time in market, concentration",
        ),
        (
            "Regime",
            "bull, bear, sideways, high/low volatility performance",
        ),
        (
            "Robustness",
            "in/out-of-sample, holdout, multiple testing, walk-forward, sensitivity, cost/slippage stress, look-ahead, survivorship, data snooping",
        ),
    ] {
        writeln!(writer, "  {section:<14} {metrics}")?;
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
    writeln!(writer, "Chart dictionary")?;
    writeln!(writer)?;
    for (id, section, definition) in [
        ("equity", "returns", "published equity at each UTC date"),
        ("drawdown", "risk", "underwater curve from the running peak"),
        ("monthly_returns", "returns", "return per UTC month"),
        ("yearly_returns", "returns", "return per UTC year"),
        ("trade_pnl", "trades", "net P&L distribution"),
        ("trade_return", "trades", "return-fraction distribution"),
        (
            "cumulative_trade_pnl",
            "trades",
            "cumulative closed-trade P&L",
        ),
        ("exposure", "exposure", "signed position value over equity"),
        (
            "rolling_sharpe",
            "statistics",
            "thirty-observation annualized Sharpe",
        ),
        (
            "rolling_volatility",
            "risk",
            "thirty-observation annualized volatility",
        ),
        (
            "benchmark",
            "benchmark",
            "execution-timeframe close, price return",
        ),
        ("trade_frequency", "trades", "closed trades by entry month"),
        ("cost_breakdown", "costs", "commission, fees, funding"),
        ("regime_performance", "regime", "return by trailing regime"),
    ] {
        writeln!(writer, "  {id:<26} {section:<12} {definition}")?;
    }
    Ok(())
}

/// Renders the semantic colour legend.
pub(super) fn render_colors(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "Semantic colour legend")?;
    writeln!(writer)?;
    for (role, meaning) in [
        ("neutral", "structure, neutral data, benchmark, unavailable"),
        ("positive", "profit, win, pass, long, success"),
        ("negative", "loss, fail, short, drawdown, error"),
        ("caution", "pending, running, stale, incomplete"),
        ("info", "information, link, selection, equity line"),
        ("cost", "fees, commission, funding, slippage, exit"),
        ("evaluation", "statistics, evaluation, model diagnostics"),
    ] {
        writeln!(writer, "  {role:<12} {meaning}")?;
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
    writeln!(writer, "CLI layout")?;
    writeln!(writer)?;
    writeln!(
        writer,
        "  header      QUANTRULE / GROUP / SECTION / COMMAND"
    )?;
    writeln!(
        writer,
        "  sections    uppercase headings with a fixed-width table"
    )?;
    writeln!(
        writer,
        "  status      ✓ succeeded  ✗ failed  ● running  · queued  × cancelled"
    )?;
    writeln!(writer, "  views       the record tabs, printed as commands")?;
    writeln!(writer, "  next        one deterministic next action")?;
    writeln!(writer, "  help        one documentation topic")?;
    writeln!(writer)?;
    writeln!(
        writer,
        "--color emits ANSI semantic colour; --plain forces plain text; --json prints the gateway JSON and no ANSI."
    )?;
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
