<script lang="ts">
  import { metricLabel } from "./docs";
  import {
    formatCurrency,
    formatDecimal,
    formatInteger,
    formatPercent,
  } from "./format";
  import OptionForm from "./OptionForm.svelte";
  import type { FormPayload, FormValues } from "./optionForm";
  import PortfolioEquityChart from "./PortfolioEquityChart.svelte";
  import PortfolioTable from "./PortfolioTable.svelte";
  import { defaultDisplay } from "./recordView";
  import { requireCommand } from "./screens";
  import StagePanel from "./StagePanel.svelte";
  import type { StageDetailRow } from "./stagePanel";
  import StatTile from "./StatTile.svelte";
  import { stages, submitPortfolio } from "./stages.svelte";

  const view = $derived(stages());
  const submitSpec = requireCommand("stage.run.portfolio");
  let formValues = $state<FormValues>({});
  let submitting = $state(false);

  async function run(payload: FormPayload, reload: () => Promise<void>): Promise<void> {
    const decisionsArtifact = payload.positionals["decisions_artifact_id"];
    const configId = payload.positionals["config_id"];
    if (
      submitting ||
      typeof decisionsArtifact !== "string" ||
      typeof configId !== "string"
    ) {
      return;
    }
    submitting = true;
    await submitPortfolio(decisionsArtifact.trim(), configId.trim());
    await reload();
    submitting = false;
  }

  const CURRENCY_METRICS = new Set([
    "initial_cash",
    "final_equity",
    "realized_pnl",
    "unrealized_pnl",
    "gross_pnl",
    "net_pnl",
    "execution_fees",
    "commission",
    "funding_paid",
    "funding_received",
    "average_trade",
  ]);

  const PERCENT_METRICS = new Set(["total_return", "max_drawdown", "win_rate"]);
  const INTEGER_METRICS = new Set([
    "max_drawdown_duration_bars",
    "trades",
    "wins",
    "losses",
    "average_hold_bars",
  ]);

  const METRIC_LABELS: Readonly<Record<string, string>> = {
    initial_cash: "Initial cash",
    final_equity: "Final equity",
    total_return: metricLabel("total_return", "Total return"),
    realized_pnl: "Realized P&L",
    unrealized_pnl: "Unrealized P&L",
    gross_pnl: "Gross P&L",
    net_pnl: "Net P&L",
    execution_fees: "Execution fees",
    commission: "Commission",
    funding_paid: "Funding paid",
    funding_received: "Funding received",
    max_drawdown: "Max drawdown",
    max_drawdown_duration_bars: metricLabel("max_drawdown_duration_bars", "Max drawdown bars"),
    trades: "Trades",
    wins: "Wins",
    losses: "Losses",
    win_rate: "Win rate",
    profit_factor: "Profit factor",
    average_trade: "Average trade",
    average_hold_bars: "Average hold bars",
    exposure: "Exposure",
    halted: "Halted",
    open_position: "Open position",
    monthly_returns: "Monthly returns",
    schema: "Schema",
  };

  function metricValue(key: string, value: unknown): string {
    if (value === null || value === undefined) {
      return "—";
    }
    if (typeof value === "boolean") {
      return value ? "true" : "false";
    }
    if (typeof value === "number") {
      if (CURRENCY_METRICS.has(key)) return formatCurrency(value);
      if (PERCENT_METRICS.has(key)) return formatPercent(value);
      if (INTEGER_METRICS.has(key)) return formatInteger(value);
      return formatDecimal(value);
    }
    return defaultDisplay(value);
  }

  function metricText(key: string): string {
    if (METRIC_LABELS[key] !== undefined) {
      return METRIC_LABELS[key];
    }
    const spaced = key.replace(/_/g, " ");
    return spaced.length === 0 ? key : spaced[0]!.toUpperCase() + spaced.slice(1);
  }

  function dataValue(value: unknown): string {
    return JSON.stringify(value === undefined ? null : value);
  }

  function headlineValue(key: string, format: (value: unknown) => string): string {
    const metrics = view.portfolio?.metrics;
    if (metrics === undefined) return "—";
    return format(metrics[key]);
  }
</script>

<StagePanel
  kind="portfolio"
  testIdPrefix="portfolio"
  title="Portfolio stage"
  notice="A diagnostic stage is not evidence, not a baseline, and not a canonical digest. Its P&L is diagnostic accounting, not an accepted result; the stage does not enter research memory or authorize a claim."
  note="The stage replays a frozen decisions artifact through execution and portfolio accounting. It does not decide a signal, and its P&L is not evidence."
  backLabel="Back to portfolios"
  detailTitle="Portfolio detail"
  detailIntro="The published P&L is diagnostic accounting, not an accepted result."
  artifactHeading="Artifacts"
  loadingMessage="Loading portfolio stages…"
  emptyMessage="No portfolio stages. Submit one above."
>
  {#snippet submitForm(reload: () => Promise<void>)}
    <div data-testid="portfolio-submit">
      <OptionForm
        command={submitSpec}
        bind:value={formValues}
        labels={{ decisions_artifact_id: "Decisions artifact id", config_id: "Config id" }}
        placeholders={{ decisions_artifact_id: "sha256:…", config_id: "cfg_…" }}
        submitLabel={submitting ? "Submitting…" : "Run portfolio stage"}
        disabled={submitting}
        onSubmit={(payload) => void run(payload, reload)}
      />
    </div>
  {/snippet}

  {#snippet detailExtras(detail: StageDetailRow)}
    {#if detail.artifact !== null}
      {#if detail.kind === "portfolio"}
        {#if view.portfolioLoading}
          <div class="notice">Reading published bundles…</div>
        {:else if view.portfolioError}
          <div class="notice error" role="alert">{view.portfolioError}</div>
        {:else if view.portfolio}
          <h4>Headline</h4>
          <div class="grid three" data-testid="portfolio-headline">
            <StatTile label="Initial cash" value={headlineValue("initial_cash", formatCurrency)} />
            <StatTile label="Final equity" value={headlineValue("final_equity", formatCurrency)} />
            <StatTile label="Net P&L" value={headlineValue("net_pnl", formatCurrency)} />
            <StatTile label="Max drawdown" value={headlineValue("max_drawdown", formatPercent)} />
            <StatTile label="Exposure" value={headlineValue("exposure", formatDecimal)} />
            <StatTile label="Trades" value={headlineValue("trades", formatInteger)} />
          </div>

          <h4>Metrics</h4>
          <table data-testid="portfolio-metrics">
            <tbody>
              {#each Object.entries(view.portfolio.metrics) as [key, value] (key)}
                {#if key !== "schema"}
                  <tr>
                    <th>{metricText(key)}</th>
                    <td data-field={`metrics.${key}`} data-value={dataValue(value)}>
                      {metricValue(key, value)}
                    </td>
                  </tr>
                {/if}
              {/each}
            </tbody>
          </table>

          <PortfolioEquityChart
            stageRunId={detail.stage_run_id}
            files={detail.artifact.files}
          />

          <h4>Summary</h4>
          <table data-testid="portfolio-summary">
            <tbody>
              {#each view.portfolio.summary as entry (entry.label)}
                <tr>
                  <th>{entry.label}</th>
                  <td data-field={`summary.${entry.label}`} data-value={dataValue(entry.value)}>
                    {entry.value}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>

          <h4>Execution summary</h4>
          <table data-testid="portfolio-execution-summary">
            <tbody>
              {#each view.portfolio.executionSummary as entry (entry.label)}
                <tr>
                  <th>{entry.label}</th>
                  <td data-field={`execution_summary.${entry.label}`} data-value={dataValue(entry.value)}>
                    {entry.value}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>

          <h4>Orders</h4>
          <PortfolioTable
            table={view.portfolio.orders}
            kind="orders"
            testId="portfolio-orders"
            empty="No orders were published."
          />

          <h4>Fills</h4>
          <PortfolioTable
            table={view.portfolio.fills}
            kind="fills"
            testId="portfolio-fills"
            empty="No fills were published."
          />

          <h4>Rejections</h4>
          <PortfolioTable
            table={view.portfolio.rejections}
            kind="rejections"
            testId="portfolio-rejections"
            empty="No rejected orders were published."
          />

          <h4>Trades</h4>
          <PortfolioTable
            table={view.portfolio.trades}
            kind="trades"
            testId="portfolio-trades"
            empty="No closed trades were published."
          />

          <h4>Risk events</h4>
          <PortfolioTable
            table={view.portfolio.riskEvents}
            kind="risk_events"
            testId="portfolio-risk-events"
            empty="No risk events were published."
          />
        {/if}
      {/if}
    {/if}
  {/snippet}
</StagePanel>
