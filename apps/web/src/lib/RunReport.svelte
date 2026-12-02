<script lang="ts">
  import { call, errorText } from "./api";
  import RawJson from "./RawJson.svelte";
  import { VIEWS } from "./generated/contract";
  import { formatNumber } from "./recordView";
  import { downloadReport } from "./reportExport";
  import { shortId } from "./runs";
  import type { RunReport } from "./types";

  let { runId }: { runId: string } = $props();

  let report = $state<RunReport | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let loadedId: string | null = null;
  let exportError = $state<string | null>(null);

  const metricRows: [keyof NonNullable<RunReport["metrics"]>, string][] = [
    ["initial_cash", "Initial cash"],
    ["final_equity", "Final equity"],
    ["total_return", "Total return"],
    ["realized_pnl", "Realized P&L"],
    ["unrealized_pnl", "Unrealized P&L"],
    ["gross_pnl", "Gross P&L"],
    ["net_pnl", "Net P&L"],
    ["execution_fees", "Execution fees"],
    ["commission", "Commission"],
    ["funding_paid", "Funding paid"],
    ["funding_received", "Funding received"],
    ["max_drawdown", "Maximum drawdown"],
    ["max_drawdown_duration_bars", "Maximum drawdown duration (bars)"],
    ["trades", "Closed trades"],
    ["wins", "Wins"],
    ["losses", "Losses"],
    ["win_rate", "Win rate"],
    ["profit_factor", "Profit factor"],
    ["average_trade", "Average trade"],
    ["average_hold_bars", "Average hold (bars)"],
    ["exposure", "Exposure"],
    ["halted", "Drawdown halt latched"],
  ];

  $effect(() => {
    if (runId === loadedId) {
      return;
    }
    loadedId = runId;
    report = null;
    error = null;
    loading = true;
    void (async () => {
      try {
        const value = await call<RunReport>(`/runs/${encodeURIComponent(runId)}/report`);
        if (loadedId === runId) {
          report = value;
          loading = false;
        }
      } catch (failure) {
        if (loadedId === runId) {
          error = errorText(failure);
          loading = false;
        }
      }
    })();
  });

  function number(value: unknown): string {
    if (value === null || value === undefined) {
      return "—";
    }
    return typeof value === "number" ? value.toFixed(6) : String(value);
  }

  function metric(key: string, value: unknown): string {
    const field = VIEWS.RunMetrics.fields.find((item) => item.name === key);
    return formatNumber(field?.format ?? null, value) ?? number(value);
  }

  function exportReport(format: "markdown" | "csv"): void {
    if (report === null) {
      return;
    }
    exportError = null;
    try {
      downloadReport(report, format);
    } catch (failure) {
      exportError = failure instanceof Error ? failure.message : String(failure);
    }
  }

  function monthly(value: unknown): string {
    const field = VIEWS.MonthlyReturn.fields.find((item) => item.name === "return_fraction");
    return formatNumber(field?.format ?? null, value) ?? number(value);
  }

  function digest(value: string | null): string {
    return value === null ? "none" : shortId(value);
  }
</script>

<section class="stack" data-testid="run-report">
  <div class="row">
    <h3>Portfolio report</h3>
    {#if report}
      <span class="badge {report.available ? "ok" : "warn"}" data-testid="run-report-available">
        {report.available ? "published metrics" : "unavailable"}
      </span>
      <span class="row" data-testid="run-report-export">
        <button type="button" onclick={() => exportReport("markdown")} disabled={!report.available}>Markdown</button>
        <button type="button" onclick={() => exportReport("csv")} disabled={!report.available}>CSV</button>
      </span>
    {/if}
  </div>
  {#if exportError}
    <div class="notice error" role="alert">{exportError}</div>
  {/if}

  {#if error}
    <div class="notice error" role="alert" data-testid="run-report-error">{error}</div>
  {:else if loading && report === null}
    <div class="notice">Loading the published report…</div>
  {:else if report}
    <table class="meta">
      <tbody>
        <tr><th>Run</th><td class="mono">{report.run_id}</td></tr>
        <tr><th>Status</th><td>{report.status}</td></tr>
        <tr><th>Data version</th><td class="mono">{digest(report.data_version)}</td></tr>
        <tr><th>Config hash</th><td class="mono">{digest(report.config_hash)}</td></tr>
        <tr><th>Frozen model artifact</th><td class="mono">{digest(report.model_artifact_id)}</td></tr>
        <tr><th>Canonical digest</th><td class="mono">{digest(report.digest)}</td></tr>
      </tbody>
    </table>

    {#if !report.available}
      <div class="notice" role="status" data-testid="run-report-note">
        {report.note ?? "This run publishes no portfolio metrics."}
      </div>
    {:else if report.metrics}
      <h4>Metrics</h4>
      <table data-testid="run-report-metrics">
        <tbody>
          {#each metricRows as [key, label] (key)}
            {@const value = report.metrics?.[key]}
            <tr>
              <th>{label}</th>
              <td class="mono" data-field={`metrics.${key}`} data-value={JSON.stringify(value ?? null)}>
                {metric(String(key), value)}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>

      <h4>Monthly returns</h4>
      {#if report.metrics.monthly_returns.length === 0}
        <p class="muted small">No monthly return was published.</p>
      {:else}
        <table data-testid="run-report-monthly">
          <thead>
            <tr><th>Month</th><th>Return (fraction)</th></tr>
          </thead>
          <tbody>
            {#each report.metrics.monthly_returns as month (month.year * 100 + month.month)}
              <tr>
                <td>{month.year}-{String(month.month).padStart(2, "0")}</td>
                <td
                  class="mono"
                  data-field={`monthly_returns.${month.year}-${month.month}`}
                  data-value={JSON.stringify(month.return_fraction)}
                >
                  {monthly(month.return_fraction)}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    {/if}

    <RawJson value={report} label="Raw run report" testId="run-report-raw" />
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }
  h3,
  h4 {
    margin: 0;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th,
  td {
    text-align: left;
    padding: 0.35rem 0.5rem;
    border-bottom: 1px solid var(--line);
    vertical-align: top;
  }
  th {
    color: var(--muted);
    font-weight: 500;
    white-space: nowrap;
  }
</style>
