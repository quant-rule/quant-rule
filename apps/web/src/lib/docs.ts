/** In-app reference for the workstation panels, metrics, charts, and colours. */
export interface PanelGuide {
  id: string;
  group: string;
  title: string;
  purpose: string;
  reading: string;
  actions: string;
  evidence: string;
}

export const PANEL_GUIDES: readonly PanelGuide[] = [
  { id: "overview", group: "Overview", title: "Now", purpose: "What to work on next: active backtests, recent results, pending research decisions, baselines, and the freshest data.", reading: "Counts are server read models. A result row links to its record; the newest result carries a published-equity sparkline.", actions: "Open a record, refresh the read model, or follow the next-action card.", evidence: "Read model; no metric is recomputed." },
  { id: "dashboard", group: "Overview", title: "Dashboard", purpose: "The latest succeeded result as one page: headline metrics, equity, drawdown, the published report, and the robustness checklist.", reading: "KPI tiles use the generated metric dictionary. A dash means the artifact cannot support the metric; the reason is shown in the Analysis tab.", actions: "Pick a result, open the full report, or inspect the analysis and chart tabs.", evidence: "Derived evaluation; not evidence." },
  { id: "runs", group: "Results", title: "Backtests", purpose: "List and open coupled runs. The run detail owns the record, report, analysis, charts, trades, equity, and comparison tabs.", reading: "Status glyphs: succeeded green, failed red, queued/running yellow. Return and drawdown carry their own tones.", actions: "Submit from Configs, cancel, compare, archive, fetch artifacts, or open the chart export.", evidence: "A succeeded run has a canonical digest; the published report is a presentation of its portfolio metrics." },
  { id: "analysis", group: "Results", title: "Analysis", purpose: "The derived evaluation of one run across trade, return, risk, risk-adjusted, benchmark, cost, statistical, exposure, regime, and robustness sections.", reading: "Each row names its source (published, derived, linked), status, unit, and reason when unavailable. Green is positive, red negative, orange cost, purple evaluation, yellow caution.", actions: "Filter by section, open a metric definition, compare runs, or export charts.", evidence: "Derived evaluation · not evidence. The canonical digest stays on the run record." },
  { id: "charts", group: "Results", title: "Charts", purpose: "Deterministic SVG export for equity, drawdown, returns, trades, exposure, risk, benchmark, costs, and regimes.", reading: "Each card names its source and colour role. The file is a paper chart; the app never computes chart numbers.", actions: "Download one SVG or the whole ZIP; the shell `run charts` writes the same folder plus a gallery.", evidence: "Presentation only; the source values are in the run artifacts and the analysis." },
  { id: "profile", group: "System", title: "Profile", purpose: "The signed-in user, active research profile, sessions, agent tokens, and result-email preferences in one place.", reading: "A profile is an organisational scope; the user and session token are the security boundary.", actions: "Switch or create a research profile, create or revoke a session, create or revoke an agent token, set notification preferences, or sign out.", evidence: "Account state and preferences; no market measurement." },
  { id: "account", group: "System", title: "Account and profile", purpose: "Who you are, the active research profile, sessions, agent tokens, and result-email preferences.", reading: "A profile is an organisational scope; the user/session token is the security boundary. Single-user mode has no account rows.", actions: "Switch profile, create a profile, create/revoke a session or token, set notification preferences, sign out.", evidence: "Account state and preferences; no market measurement." },
  { id: "help", group: "System", title: "Help", purpose: "The command reference, panel guide, metric dictionary, chart definitions, colour legend, glossary, and workflows.", reading: "Search by command, panel, metric, chart, colour, or term. Every screen links to its guide.", actions: "Open a screen, read a definition, or copy a command.", evidence: "Reference; it never changes a record." },
];

export interface MetricDoc {
  label: string;
  section: string;
  definition: string;
  unit: string;
}

export const METRIC_DOCS: Readonly<Record<string, MetricDoc>> = {
  total_return: { label: "Net return", section: "Returns", definition: "Final equity divided by starting cash, minus one. Includes every published cost.", unit: "percent" },
  win_rate: { label: "Win rate", section: "Trades", definition: "Winning closed trades divided by all closed trades.", unit: "percent" },
  loss_rate: { label: "Loss rate", section: "Trades", definition: "Losing closed trades divided by all closed trades.", unit: "percent" },
  average_win: { label: "Average win", section: "Trades", definition: "Mean net P&L of the winning closed trades.", unit: "currency" },
  average_loss: { label: "Average loss", section: "Trades", definition: "Mean net P&L of the losing closed trades; shown signed.", unit: "currency" },
  average_risk_reward: { label: "Average risk/reward", section: "Trades", definition: "Average win divided by the absolute average loss.", unit: "ratio" },
  expectancy: { label: "Expectancy", section: "Trades", definition: "Mean net P&L per closed trade: win rate × average win minus loss rate × absolute average loss.", unit: "currency" },
  expectancy_return: { label: "Expectancy return", section: "Trades", definition: "Mean published return fraction per closed trade.", unit: "percent" },
  profit_factor: { label: "Profit factor", section: "Trades", definition: "Gross profit divided by the absolute gross loss.", unit: "ratio" },
  total_trades: { label: "Total trades", section: "Trades", definition: "Closed trades in the run.", unit: "count" },
  max_consecutive_wins: { label: "Max consecutive wins", section: "Trades", definition: "Longest run of winning trades in portfolio order.", unit: "count" },
  max_consecutive_losses: { label: "Max consecutive losses", section: "Trades", definition: "Longest run of losing trades in portfolio order.", unit: "count" },
  cagr: { label: "CAGR", section: "Returns", definition: "Compound annual growth rate over the calendar-day period.", unit: "percent" },
  weekly_return_mean: { label: "Weekly return mean", section: "Returns", definition: "Mean return between the last equity point of consecutive UTC weeks.", unit: "percent" },
  weekly_return_stdev: { label: "Weekly return σ", section: "Returns", definition: "Standard deviation of weekly returns.", unit: "percent" },
  annualized_return: { label: "Annualized return", section: "Returns", definition: "Simple total return scaled to 365 calendar days.", unit: "percent" },
  max_drawdown: { label: "Max drawdown", section: "Risk", definition: "Largest peak-to-trough fall of published equity.", unit: "percent" },
  max_drawdown_duration_bars: { label: "Max drawdown duration (bars)", section: "Risk", definition: "Published longest run of strategy bars below the running equity peak.", unit: "bars" },
  max_drawdown_duration_days: { label: "Max drawdown duration", section: "Risk", definition: "Longest run of dates below the running equity peak.", unit: "days" },
  max_drawdown_recovery_days: { label: "Recovery time", section: "Risk", definition: "Calendar days from the max-drawdown trough back to the prior peak; empty when not recovered.", unit: "days" },
  volatility_annualized: { label: "Volatility", section: "Risk", definition: "Standard deviation of daily returns, annualized from the observed return frequency.", unit: "percent" },
  downside_deviation_annualized: { label: "Downside deviation", section: "Risk", definition: "Annualized root-mean-square of negative daily returns.", unit: "percent" },
  var_95_daily: { label: "VaR 95", section: "Risk", definition: "Historical daily loss threshold at the 95% confidence level, reported as a positive magnitude.", unit: "percent" },
  cvar_95_daily: { label: "CVaR 95", section: "Risk", definition: "Mean loss beyond the historical 95% VaR threshold.", unit: "percent" },
  sharpe_ratio: { label: "Sharpe", section: "Risk-adjusted", definition: "Mean daily return divided by daily volatility, annualized; risk-free rate is zero.", unit: "ratio" },
  sortino_ratio: { label: "Sortino", section: "Risk-adjusted", definition: "Mean daily return divided by downside deviation, annualized.", unit: "ratio" },
  calmar_ratio: { label: "Calmar", section: "Risk-adjusted", definition: "CAGR divided by the absolute maximum drawdown.", unit: "ratio" },
  recovery_factor: { label: "Recovery factor", section: "Risk-adjusted", definition: "Net P&L divided by the maximum drawdown in currency.", unit: "ratio" },
  ulcer_index: { label: "Ulcer Index", section: "Risk-adjusted", definition: "Root mean square of the published drawdown series.", unit: "percent" },
  benchmark_return: { label: "Benchmark return", section: "Benchmark", definition: "Execution-timeframe close-to-close price return, without costs.", unit: "percent" },
  excess_return: { label: "Excess return", section: "Benchmark", definition: "Strategy total return minus benchmark return.", unit: "percent" },
  beta: { label: "Beta", section: "Benchmark", definition: "Sensitivity of strategy daily returns to benchmark daily returns.", unit: "ratio" },
  correlation: { label: "Correlation", section: "Benchmark", definition: "Pearson correlation of strategy and benchmark daily returns.", unit: "ratio" },
  information_ratio: { label: "Information ratio", section: "Benchmark", definition: "Mean active return divided by active-return volatility, annualized.", unit: "ratio" },
  upside_capture: { label: "Upside capture", section: "Benchmark", definition: "Mean strategy return on benchmark-positive days divided by the mean benchmark return on those days.", unit: "ratio" },
  downside_capture: { label: "Downside capture", section: "Benchmark", definition: "Mean strategy return on benchmark-negative days divided by the mean benchmark return on those days.", unit: "ratio" },
  commission: { label: "Commission", section: "Costs", definition: "Commission paid on every fill.", unit: "currency" },
  execution_fees: { label: "Execution fees", section: "Costs", definition: "Exchange or execution fee paid on every fill.", unit: "currency" },
  net_costs: { label: "Net costs", section: "Costs", definition: "Execution fees plus commission plus funding paid minus funding received.", unit: "currency" },
  slippage_cost: { label: "Slippage cost", section: "Costs", definition: "Per-unit adverse price adjustment times filled quantity.", unit: "currency" },
  turnover_total: { label: "Turnover", section: "Costs", definition: "Filled notional divided by average equity.", unit: "ratio" },
  fill_rate: { label: "Fill rate", section: "Costs", definition: "Filled orders divided by filled plus rejected orders.", unit: "percent" },
  standard_error_trade_return: { label: "Standard error", section: "Statistics", definition: "Standard deviation of trade returns divided by the square root of the sample size.", unit: "percent" },
  confidence_interval_low: { label: "CI low", section: "Statistics", definition: "Lower bound of the 95% bootstrap interval for the mean trade return.", unit: "percent" },
  confidence_interval_high: { label: "CI high", section: "Statistics", definition: "Upper bound of the 95% bootstrap interval for the mean trade return.", unit: "percent" },
  t_statistic: { label: "t-statistic", section: "Statistics", definition: "Mean trade return divided by its standard error.", unit: "ratio" },
  bootstrap_p_value: { label: "Bootstrap p-value", section: "Statistics", definition: "One-sided bootstrap probability of a mean at or below zero; 5000 resamples, seed 0.", unit: "percent" },
  skewness: { label: "Skewness", section: "Statistics", definition: "Third standardized moment of the trade-return sample.", unit: "ratio" },
  excess_kurtosis: { label: "Excess kurtosis", section: "Statistics", definition: "Fourth standardized moment minus three.", unit: "ratio" },
  autocorrelation_lag1: { label: "Autocorrelation", section: "Statistics", definition: "Lag-one correlation of daily returns.", unit: "ratio" },
  monte_carlo_return_p05: { label: "Monte Carlo p05", section: "Statistics", definition: "Fifth percentile of final return across 5000 seeded trade-order reshuffles.", unit: "percent" },
  monte_carlo_return_p50: { label: "Monte Carlo p50", section: "Statistics", definition: "Median final return across 5000 seeded trade-order reshuffles.", unit: "percent" },
  monte_carlo_return_p95: { label: "Monte Carlo p95", section: "Statistics", definition: "Ninety-fifth percentile of final return across 5000 seeded trade-order reshuffles.", unit: "percent" },
  long_exposure_avg: { label: "Long exposure", section: "Exposure", definition: "Mean positive position value divided by equity.", unit: "percent" },
  short_exposure_avg: { label: "Short exposure", section: "Exposure", definition: "Mean absolute negative position value divided by equity.", unit: "percent" },
  net_exposure_avg: { label: "Net exposure", section: "Exposure", definition: "Mean signed position value divided by equity.", unit: "percent" },
  gross_exposure_avg: { label: "Gross exposure", section: "Exposure", definition: "Mean absolute position value divided by equity.", unit: "percent" },
  time_in_market: { label: "Time in market", section: "Exposure", definition: "Share of published equity dates with a non-zero position.", unit: "percent" },
  regime_bull_return: { label: "Bull return", section: "Regime", definition: "Strategy return on days whose trailing 20-day benchmark return is above +2%.", unit: "percent" },
  regime_bear_return: { label: "Bear return", section: "Regime", definition: "Strategy return on days whose trailing 20-day benchmark return is below -2%.", unit: "percent" },
  regime_sideways_return: { label: "Sideways return", section: "Regime", definition: "Strategy return on days whose trailing 20-day benchmark return is between -2% and +2%.", unit: "percent" },
};

export const COLOR_LEGEND = [
  { role: "neutral", meaning: "Structure, neutral data, benchmark, unavailable", token: "grey" },
  { role: "positive", meaning: "Profit, win, pass, long, success", token: "green" },
  { role: "negative", meaning: "Loss, fail, short, drawdown, error", token: "red" },
  { role: "caution", meaning: "Pending, running, stale, incomplete", token: "yellow" },
  { role: "info", meaning: "Information, link, selection, equity line", token: "blue" },
  { role: "cost", meaning: "Fees, commission, funding, slippage, exit", token: "orange" },
  { role: "evaluation", meaning: "Statistics, evaluation, model diagnostics", token: "purple" },
] as const;

export const CHART_DOCS = [
  { id: "equity", title: "Equity", section: "Returns", definition: "Published equity at each UTC date." },
  { id: "drawdown", title: "Drawdown", section: "Risk", definition: "Underwater curve from the running equity peak." },
  { id: "monthly_returns", title: "Monthly returns", section: "Returns", definition: "Return per UTC calendar month." },
  { id: "yearly_returns", title: "Yearly returns", section: "Returns", definition: "Return per UTC calendar year." },
  { id: "trade_pnl", title: "Trade net P&L", section: "Trades", definition: "Distribution of net P&L per closed trade." },
  { id: "trade_return", title: "Trade return", section: "Trades", definition: "Distribution of return fraction per closed trade." },
  { id: "cumulative_trade_pnl", title: "Cumulative trade P&L", section: "Trades", definition: "Closed-trade P&L accumulated in portfolio order." },
  { id: "exposure", title: "Exposure", section: "Exposure", definition: "Signed position value divided by equity." },
  { id: "rolling_sharpe", title: "Rolling Sharpe", section: "Statistics", definition: "Thirty-observation rolling annualized Sharpe." },
  { id: "rolling_volatility", title: "Rolling volatility", section: "Risk", definition: "Thirty-observation rolling annualized volatility." },
  { id: "benchmark", title: "Benchmark", section: "Benchmark", definition: "Execution-timeframe close, price return without costs." },
  { id: "trade_frequency", title: "Trade frequency", section: "Trades", definition: "Closed trades by entry month." },
  { id: "cost_breakdown", title: "Cost breakdown", section: "Costs", definition: "Published commission, fees, and funding." },
  { id: "regime_performance", title: "Regime performance", section: "Regime", definition: "Strategy return by trailing regime class." },
  { id: "monte_carlo", title: "Monte Carlo final return", section: "Statistics", definition: "Seeded trade-order reshuffle distribution: p05, p50, and p95 final return." },
] as const;

export function metricDoc(id: string): MetricDoc {
  return METRIC_DOCS[id] ?? { label: id.replaceAll("_", " "), section: "Other", definition: "The generated metric dictionary has no entry for this id.", unit: "number" };
}

export function panelGuide(id: string): PanelGuide | undefined {
  return PANEL_GUIDES.find((panel) => panel.id === id);
}
