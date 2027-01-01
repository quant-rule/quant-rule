/**
 * Dashboard presentation helpers.
 *
 * The dashboard and the run analysis tab share one display formatter so the
 * same published value is printed the same way in both views. The helpers here
 * only choose labels and formatting; they never compute a metric or infer a
 * context field that a published response did not carry.
 */
import { formatDecimal, formatInteger, formatPercent } from "./format";
import type {
  AnalysisMetric,
  ConfigDetail,
  RunAnalysis,
  RunDetail,
  RunState,
} from "./types";

/** The stable marker for a context field the published response did not carry. */
export const NOT_PUBLISHED = "not published";

/** One dashboard metric group. */
export interface MetricGroup {
  readonly id: string;
  readonly title: string;
  readonly ids: readonly string[];
}

/** The four groups that cover all twelve headline metric ids. */
export const METRIC_GROUPS: readonly MetricGroup[] = [
  {
    id: "return",
    title: "Return",
    ids: ["total_return", "expectancy", "expectancy_return"],
  },
  {
    id: "trade_quality",
    title: "Trade quality",
    ids: ["win_rate", "profit_factor", "average_risk_reward", "total_trades"],
  },
  {
    id: "risk_adjusted",
    title: "Risk-adjusted",
    ids: ["sharpe_ratio", "sortino_ratio", "calmar_ratio"],
  },
  {
    id: "risk",
    title: "Risk",
    ids: ["max_drawdown", "max_exposure_observed"],
  },
];

/** Metric ids whose return or currency value carries an explicit sign. */
const SIGNED_METRIC_IDS = new Set([
  "total_return",
  "annualized_return",
  "cagr",
  "expectancy",
  "expectancy_return",
  "daily_return_mean",
  "monthly_return_mean",
  "best_month",
  "worst_month",
  "best_year",
  "worst_year",
  "benchmark_return",
  "excess_return",
  "alpha_annualized",
  "gross_return",
  "net_return",
  "average_win",
  "average_loss",
  "largest_win",
  "largest_loss",
  "median_trade_return",
]);

function fixed(value: number, digits: number): string {
  if (!Number.isFinite(value)) return String(value);
  return value.toFixed(digits);
}

function signedFixed(value: number, digits: number): string {
  if (!Number.isFinite(value)) return String(value);
  const body = Math.abs(value).toFixed(digits);
  return value < 0 ? `-${body}` : `+${body}`;
}

/**
 * Format one published analysis metric with the cross-client precision
 * contract: days 1, currency 2, ratio 3, bars 0, bps 2, counts 0, fractions 2%.
 * Trailing zeros are kept and there is no grouping, so the shell prints the
 * same string for the same published value.
 */
export function formatMetric(item: AnalysisMetric | null | undefined): string {
  if (item === null || item === undefined || item.value === null) {
    return "—";
  }
  const signed = SIGNED_METRIC_IDS.has(item.id);
  switch (item.unit) {
    case "fraction":
      return `${signed ? signedFixed(item.value * 100, 2) : fixed(item.value * 100, 2)}%`;
    case "currency":
      return signed ? signedFixed(item.value, 2) : fixed(item.value, 2);
    case "count":
      return fixed(item.value, 0);
    case "days":
      return `${fixed(item.value, 1)}d`;
    case "bars":
      return `${fixed(item.value, 0)} bars`;
    case "bps":
      return `${fixed(item.value, 2)} bps`;
    case "ratio":
      return fixed(item.value, 3);
    default:
      return fixed(item.value, 3);
  }
}

/** The semantic colour role of one dashboard metric. */
export function metricTone(
  id: string,
  item: AnalysisMetric | null | undefined,
): "neutral" | "positive" | "negative" | "caution" | "info" | "evaluation" {
  if (item === null || item === undefined || item.value === null) {
    return "neutral";
  }
  if (id === "total_return" || id === "expectancy" || id === "expectancy_return") {
    return item.value > 0 ? "positive" : item.value < 0 ? "negative" : "neutral";
  }
  if (id === "max_drawdown" || id === "max_exposure_observed") {
    return "caution";
  }
  if (id === "sharpe_ratio" || id === "sortino_ratio" || id === "calmar_ratio") {
    return "evaluation";
  }
  return "info";
}

/** The published metric row with one id, if present. */
export function metricById(
  analysis: RunAnalysis | null | undefined,
  id: string,
): AnalysisMetric | undefined {
  return analysis?.metrics.find((item) => item.id === id);
}

/** Read one explicit string or finite number from a published JSON section. */
export function publishedValue(value: unknown, path: readonly string[]): string | null {
  let cursor = value;
  for (const key of path) {
    if (cursor === null || typeof cursor !== "object" || Array.isArray(cursor)) {
      return null;
    }
    cursor = (cursor as Record<string, unknown>)[key];
  }
  if (typeof cursor === "string" && cursor.trim() !== "") {
    return cursor;
  }
  if (typeof cursor === "number" && Number.isFinite(cursor)) {
    return String(cursor);
  }
  return null;
}

/** One assumption row shown in the context disclosure. */
export interface ContextAssumption {
  readonly label: string;
  readonly value: string;
}

/** The view model shared by the dashboard and the persistent run context strip. */
export interface RunContextView {
  readonly resultId: string;
  readonly status: RunState | string;
  readonly dataset: string;
  readonly config: string;
  readonly configName: string | null;
  readonly period: string;
  readonly observations: string;
  readonly sample: string;
  readonly instrument: string;
  readonly timeframe: string;
  readonly model: string;
  readonly strategy: string;
  readonly portfolio: string;
  readonly assumptions: readonly ContextAssumption[];
  readonly assumptionSummary: string;
}

/** Build context strictly from published response fields. */
export function buildRunContext(input: {
  runId: string;
  status: RunState | string;
  configId: string;
  dataVersion: string;
  detail?: RunDetail | null;
  analysis?: RunAnalysis | null;
  config?: ConfigDetail | null;
}): RunContextView {
  const { detail, analysis, config } = input;
  const period = analysis?.period;
  const assumptions: ContextAssumption[] = analysis
    ? [
        { label: "Risk-free rate", value: formatPercent(analysis.assumptions.risk_free_rate) },
        { label: "Confidence", value: formatPercent(analysis.assumptions.confidence) },
        { label: "Bootstrap resamples", value: formatInteger(analysis.assumptions.bootstrap_resamples) },
        { label: "Monte Carlo paths", value: formatInteger(analysis.assumptions.monte_carlo_paths) },
        { label: "Seed", value: formatInteger(analysis.assumptions.seed) },
        {
          label: "Periods per year",
          value:
            analysis.assumptions.periods_per_year === null
              ? NOT_PUBLISHED
              : formatDecimal(analysis.assumptions.periods_per_year, 4),
        },
        { label: "Benchmark basis", value: analysis.assumptions.benchmark_basis },
        { label: "Regime rule", value: analysis.assumptions.regime_rule },
      ]
    : [];
  const trades = metricById(analysis, "total_trades");
  const observations = period?.observations;
  const sampleParts: string[] = [];
  if (observations !== undefined) {
    sampleParts.push(`${formatInteger(observations)} observations`);
  }
  if (trades !== undefined && trades.status === "available" && trades.value !== null) {
    sampleParts.push(`${formatInteger(trades.value)} closed trades`);
  }
  const timeframe =
    publishedValue(config?.strategy, ["execution_timeframe"]) ??
    publishedValue(config?.execution, ["fill_timeframe"]) ??
    NOT_PUBLISHED;
  const strategy =
    publishedValue(config?.strategy, ["strategy_id"]) ??
    publishedValue(config?.strategy, ["id"]) ??
    publishedValue(config?.strategy, ["name"]) ??
    NOT_PUBLISHED;
  const portfolio =
    publishedValue(config?.portfolio, ["policy_id"]) ??
    publishedValue(config?.portfolio, ["id"]) ??
    NOT_PUBLISHED;
  const assumptionSummary =
    analysis === undefined || analysis === null
      ? NOT_PUBLISHED
      : [
          `rf ${formatPercent(analysis.assumptions.risk_free_rate)}`,
          `confidence ${formatPercent(analysis.assumptions.confidence)}`,
          `resamples ${formatInteger(analysis.assumptions.bootstrap_resamples)}`,
          `seed ${formatInteger(analysis.assumptions.seed)}`,
        ].join(" · ");
  return {
    resultId: input.runId,
    status: input.status,
    dataset: input.dataVersion,
    config: input.configId === "" ? NOT_PUBLISHED : input.configId,
    configName: config?.summary.name ?? null,
    period:
      period === undefined
        ? NOT_PUBLISHED
        : `${(period.from ?? NOT_PUBLISHED).slice(0, 10)} → ${(period.to ?? NOT_PUBLISHED).slice(0, 10)} · ${period.days} days`,
    observations:
      observations === undefined ? NOT_PUBLISHED : formatInteger(observations),
    sample: sampleParts.length > 0 ? sampleParts.join(" · ") : NOT_PUBLISHED,
    instrument: publishedValue(config?.data, ["instrument"]) ?? NOT_PUBLISHED,
    timeframe,
    model:
      detail?.provenance.model_version !== undefined &&
      detail.provenance.model_version !== ""
        ? detail.provenance.model_version
        : NOT_PUBLISHED,
    strategy,
    portfolio,
    assumptions,
    assumptionSummary,
  };
}
