<script lang="ts">
  import { call, errorText } from "./api";
  import RawJson from "./RawJson.svelte";
  import ReportEmailAction from "./ReportEmailAction.svelte";
  import { VIEWS } from "./generated/contract";
  import { metricLabel } from "./docs";
  import { formatDecimal, formatField, formatInteger } from "./format";
  import { downloadReport } from "./reportExport";
  import DocumentExportAction from "./DocumentExportAction.svelte";
  import type { EvidenceDigest } from "./documentExport";
  import { printDocument } from "./printDocument";
  import { shortId } from "./runs";
  import type { RunReport } from "./types";

  let {
    runId,
    imageDigest,
    imageDigestUnavailable,
  }: {
    runId: string;
    imageDigest: string | null;
    imageDigestUnavailable: string | null;
  } = $props();

  type MetricKey = keyof NonNullable<RunReport["metrics"]>;

  let report = $state<RunReport | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let loadedId: string | null = null;
  let exportError = $state<string | null>(null);

  const metricRows: [MetricKey, string][] = [
    ["initial_cash", metricLabel("initial_cash", "Initial cash")],
    ["final_equity", metricLabel("final_equity", "Final equity")],
    ["total_return", metricLabel("total_return", "Total return")],
    ["realized_pnl", metricLabel("realized_pnl", "Realized P&L")],
    ["unrealized_pnl", metricLabel("unrealized_pnl", "Unrealized P&L")],
    ["gross_pnl", metricLabel("gross_pnl", "Gross P&L")],
    ["net_pnl", metricLabel("net_pnl", "Net P&L")],
    ["execution_fees", metricLabel("execution_fees", "Execution fees")],
    ["commission", metricLabel("commission", "Commission")],
    ["funding_paid", metricLabel("funding_paid", "Funding paid")],
    ["funding_received", metricLabel("funding_received", "Funding received")],
    ["max_drawdown", metricLabel("max_drawdown", "Maximum drawdown")],
    ["max_drawdown_duration_bars", metricLabel("max_drawdown_duration_bars", "Maximum drawdown duration (bars)")],
    ["trades", metricLabel("trades", "Closed trades")],
    ["wins", metricLabel("wins", "Wins")],
    ["losses", metricLabel("losses", "Losses")],
    ["win_rate", metricLabel("win_rate", "Win rate")],
    ["profit_factor", metricLabel("profit_factor", "Profit factor")],
    ["average_trade", metricLabel("average_trade", "Average trade")],
    ["average_hold_bars", metricLabel("average_hold_bars", "Average hold (bars)")],
    ["exposure", metricLabel("exposure", "Exposure")],
    ["halted", metricLabel("halted", "Drawdown halt latched")],
  ];

  /** The published cost assumptions read beside the P&L, not recomputed. */
  const costRows: [MetricKey, string][] = [
    ["execution_fees", metricLabel("execution_fees", "Execution fees")],
    ["commission", metricLabel("commission", "Commission")],
    ["funding_paid", metricLabel("funding_paid", "Funding paid")],
    ["funding_received", metricLabel("funding_received", "Funding received")],
  ];

  const MONTHS = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun",
    "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
  ] as const;

  const monthly = $derived(report?.metrics?.monthly_returns ?? []);
  const years = $derived([...new Set(monthly.map((item) => item.year))].sort((left, right) => left - right));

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
    if (typeof value === "number") {
      return Number.isInteger(value) ? formatInteger(value) : formatDecimal(value);
    }
    return String(value);
  }

  function metric(key: string, value: unknown): string {
    const field = VIEWS.RunMetrics.fields.find((item) => item.name === key);
    return field === undefined ? number(value) : formatField(field, value);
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

  function reportEvidence(report: RunReport): EvidenceDigest[] {
    return [
      {
        label: "Canonical run digest — published evidence, unchanged",
        value: report.digest,
        note: "The run record remains canonical.",
      },
    ];
  }

  function monthlyValue(value: unknown): string {
    const field = VIEWS.MonthlyReturn.fields.find((item) => item.name === "return_fraction");
    return field === undefined ? number(value) : formatField(field, value);
  }

  function digest(value: string | null): string {
    return value === null ? "none" : shortId(value);
  }

  /** One published month, or undefined when the month has no row at all. */
  function monthEntry(year: number, month: number) {
    return monthly.find((item) => item.year === year && item.month === month);
  }

  function pad2(value: number): string {
    return String(value).padStart(2, "0");
  }

  /** The published months, for the heatmap's accessible caption. */
  function publishedMonths(): string {
    return monthly
      .map((item) => `${item.year}-${pad2(item.month)}`)
      .join(", ");
  }

  /**
   * The heat opacity is a presentation mapping of the published return, not a
   * second measurement: a larger published move paints a stronger cell.
   */
  function heatOpacity(value: number): string {
    const magnitude = Math.min(1, Math.abs(value) / 0.1);
    return (0.14 + magnitude * 0.5).toFixed(2);
  }
</script>

<section class="stack" data-testid="run-report">
  <div class="row">
    <h3>Portfolio report</h3>
    {#if report}
      <span class="badge {report.available ? "ok" : "warn"}" data-testid="run-report-available">
        {report.available ? "published metrics" : "unavailable"}
      </span>
    {/if}
  </div>
  {#if report}
    <div class="action-groups" data-testid="run-report-export">
      <div class="action-group">
        <span class="action-group-label">Export</span>
        <div class="row action-row">
          <DocumentExportAction
            kind="run_report"
            sourceId={report.run_id}
            testId="run-report-pdf"
            errorTestId="run-report-pdf-error"
            evidence={reportEvidence(report)}
          />
          <button
            type="button"
            data-testid="run-report-print"
            onclick={() => printDocument()}
          >Print</button>
          <button type="button" onclick={() => exportReport("markdown")} disabled={!report.available}>Markdown</button>
          <button type="button" onclick={() => exportReport("csv")} disabled={!report.available}>CSV</button>
        </div>
        <p class="muted xs">
          Download PDF verifies the server-generated document before saving. Print opens your browser print dialog and is not the verified PDF.
        </p>
      </div>
      <div class="action-group share-group">
        <span class="action-group-label">Share</span>
        <ReportEmailAction
          runId={runId}
          disabledReason={report === null
            ? "Wait for the report to load."
            : !report.available
              ? "The run has no published report."
              : null}
        />
      </div>
    </div>
  {/if}
  {#if exportError}
    <div class="notice error" role="alert">{exportError}</div>
  {/if}

  {#if report}
    <div class="print-only print-header" data-testid="run-report-print-header">
      <h1>QuantRule run report</h1>
      <p class="mono">Run {report.run_id}</p>
      <p class="mono">Canonical digest {report.digest ?? "none"}</p>
      <p
        class="mono"
        data-field="report.image_digest"
        data-value={JSON.stringify(imageDigest)}
      >Image digest {imageDigest ?? imageDigestUnavailable ?? "unavailable"}</p>
      <p>Printed from the published report. No value is recomputed.</p>
      <p>Canonical record remains the evidence; this printout is a presentation copy.</p>
    </div>
  {/if}

  {#if error}
    <div class="notice error" role="alert" data-testid="run-report-error">{error}</div>
  {:else if loading && report === null}
    <div class="notice">Loading the published report…</div>
  {:else if report}
    <div class="report-lead" data-testid="run-report-lead">
      <span class="badge {report.available ? "ok" : "warn"}">{report.status}</span>
      <span class="mono small">Run {shortId(report.run_id)}</span>
      <span class="mono small">Digest {digest(report.digest)}</span>
      {#if !report.available}
        <span class="muted small">Limitations are stated before any detail below.</span>
      {:else}
        <span class="muted small">Published results, costs and assumptions lead; provenance follows the heatmap.</span>
      {/if}
    </div>

    {#if !report.available}
      <div class="notice" role="status" data-testid="run-report-note">
        {report.note ?? "This run publishes no portfolio metrics."}
      </div>
    {:else if report.metrics}
      <div class="report-grid">
        <div class="stack">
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
        </div>

        <aside class="card cost-card" data-testid="run-report-costs" aria-label="Published cost assumptions">
          <div class="stack tight">
            <h4>Cost assumptions</h4>
            <p class="muted small">
              Published by the portfolio ledger. Net P&L already includes these
              costs; the client adds nothing to them.
            </p>
          </div>
          <table>
            <thead>
              <tr><th>Cost</th><th class="num">Amount (currency)</th></tr>
            </thead>
            <tbody>
              {#each costRows as [key, label] (key)}
                {@const value = report.metrics?.[key]}
                <tr>
                  <th>{label}</th>
                  <td class="mono num" data-field={`costs.${key}`} data-value={JSON.stringify(value ?? null)}>
                    {metric(String(key), value)}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </aside>
      </div>

      <h4>Monthly returns</h4>
      {#if monthly.length === 0}
        <p class="muted small" data-testid="run-report-monthly-empty">No monthly return was published.</p>
      {:else}
        <div class="heatmap-wrap">
          <table class="heatmap" data-testid="run-report-monthly">
            <caption class="muted small">
              Published monthly return by calendar month. A green cell is a
              gain and a red cell is a loss; a blank cell has no published
              return. A stronger fill is a larger published move.
              <span class="visually-hidden">Published months: {publishedMonths()}.</span>
            </caption>
            <thead>
              <tr>
                <th scope="col">Year</th>
                {#each MONTHS as label (label)}
                  <th scope="col" class="num">{label}</th>
                {/each}
              </tr>
            </thead>
            <tbody>
              {#each years as year (year)}
                <tr>
                  <th scope="row">{year}</th>
                  {#each MONTHS as _label, index (index)}
                    {@const entry = monthEntry(year, index + 1)}
                    {#if entry === undefined}
                      <td class="blank" aria-label={`${year}-${pad2(index + 1)} no published return`}></td>
                    {:else}
                      {@const value = entry.return_fraction}
                      <td
                        class="heat"
                        aria-label={`${year}-${pad2(index + 1)} ${value === null ? "no published return" : monthlyValue(value)}`}
                        data-field={`monthly_returns.${year}-${index + 1}`}
                        data-value={JSON.stringify(value)}
                      >
                        {#if value !== null && value !== 0}
                          <span
                            class="fill"
                            class:good={value > 0}
                            class:bad={value < 0}
                            style:opacity={heatOpacity(value)}
                          ></span>
                        {/if}
                        {#if value !== null}
                          <span class="heat-value">{monthlyValue(value)}</span>
                        {/if}
                      </td>
                    {/if}
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    {/if}

    <h4>Provenance</h4>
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
  .report-lead {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.35rem 0.75rem;
    border: 1px solid var(--line);
    background: var(--surface-raised);
    padding: var(--space-2) var(--space-3);
  }
  .report-grid {
    display: grid;
    gap: var(--space-4);
    grid-template-columns: minmax(0, 2fr) minmax(16rem, 1fr);
    align-items: start;
  }
  @media (max-width: 60rem) {
    .report-grid {
      grid-template-columns: 1fr;
    }
  }
  .cost-card {
    position: sticky;
    top: var(--space-3);
  }
  .heatmap-wrap {
    max-width: 100%;
  }
  table.heatmap {
    table-layout: fixed;
  }
  table.heatmap th[scope="row"] {
    width: 4.5rem;
    color: var(--muted);
    font-family: var(--mono);
  }
  table.heatmap td {
    position: relative;
    padding: var(--space-1);
    text-align: center;
    height: 2.1rem;
  }
  .heat-value {
    position: relative;
    z-index: 1;
    font-family: var(--mono);
    font-size: var(--text-xs);
    white-space: nowrap;
  }
  .fill {
    position: absolute;
    inset: 2px;
    border-radius: var(--radius-1);
  }
  .fill.good {
    background: var(--chart-good);
  }
  .fill.bad {
    background: var(--chart-bad);
  }
</style>
