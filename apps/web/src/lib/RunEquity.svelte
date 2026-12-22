<script lang="ts">
  import { call, errorText } from "./api";
  import { VIEWS } from "./generated/contract";
  import { formatField } from "./format";
  import RawJson from "./RawJson.svelte";
  import RunChart from "./RunChart.svelte";
  import type { RunEquity } from "./types";

  let { runId }: { runId: string } = $props();

  const MAX_PAGE_SIZE = 250;

  let report = $state<RunEquity | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let loadedId: string | null = null;
  let pageSize = $state<number>(25);
  let page = $state(0);

  const total = $derived(report?.points.length ?? 0);
  const pageSizeValue = $derived(
    Number.isFinite(pageSize) && pageSize >= 1
      ? Math.min(MAX_PAGE_SIZE, Math.trunc(pageSize))
      : 25,
  );
  const pageCount = $derived(total === 0 ? 0 : Math.ceil(total / pageSizeValue));
  const visible = $derived(
    (report?.points ?? [])
      .slice(page * pageSizeValue, page * pageSizeValue + pageSizeValue)
      .map((point, index) => ({ point, index: page * pageSizeValue + index })),
  );

  $effect(() => {
    if (runId === loadedId) {
      return;
    }
    loadedId = runId;
    report = null;
    error = null;
    loading = true;
    page = 0;
    pageSize = 25;
    void (async () => {
      try {
        const value = await call<RunEquity>(`/runs/${encodeURIComponent(runId)}/equity`);
        if (loadedId === runId) {
          report = value;
        }
      } catch (failure) {
        if (loadedId === runId) {
          error = errorText(failure);
        }
      } finally {
        if (loadedId === runId) {
          loading = false;
        }
      }
    })();
  });

  function number(value: unknown): string {
    return value === null || value === undefined ? "—" : String(value);
  }

  function cell(name: string, value: unknown): string {
    const field = VIEWS.RunEquityPoint.fields.find((item) => item.name === name);
    return field === undefined ? number(value) : formatField(field, value);
  }

  function changePageSize(): void {
    const next = Number(pageSize);
    pageSize = Number.isFinite(next)
      ? Math.max(1, Math.min(MAX_PAGE_SIZE, Math.trunc(next)))
      : 25;
    page = 0;
  }

  /** A valid typed size takes effect before the field loses focus. */
  function changePageSizeInput(): void {
    const next = Number(pageSize);
    if (!Number.isInteger(next) || next < 1 || next > MAX_PAGE_SIZE) {
      return;
    }
    page = 0;
  }

  function goPage(next: number): void {
    page = Math.max(0, Math.min(next, Math.max(pageCount - 1, 0)));
  }
</script>

<section class="stack" data-testid="run-equity">
  <div class="row">
    <h3>Published equity</h3>
    {#if report}
      <span class="badge {report.available ? "ok" : "warn"}">
        {report.available ? `${report.points.length} points` : "unavailable"}
      </span>
    {/if}
    {#if report?.available && report.points.length > 0}
      <label class="row tight">
        <span class="muted small">Rows per page</span>
        <input
          bind:value={pageSize}
          type="number"
          min="1"
          max="250"
          step="1"
          class="mono page-size"
          data-testid="run-equity-limit"
          oninput={changePageSizeInput}
          onchange={changePageSize}
        />
      </label>
    {/if}
  </div>

  {#if error}
    <div class="notice error" role="alert" data-testid="run-equity-error">{error}</div>
  {:else if loading && report === null}
    <div class="notice">Loading the published equity…</div>
  {:else if report}
    {#if !report.available}
      <div class="notice" role="status" data-testid="run-equity-note">
        {report.note ?? "This run publishes no equity points."}
      </div>
    {:else if report.points.length === 0}
      <div class="notice">No equity points were published.</div>
    {:else}
      <div class="notice" data-testid="run-equity-summary">
        Published series: {report.points.length} points · {report.points[0]?.date ?? "—"} → {report.points[report.points.length - 1]?.date ?? "—"}. Equity, peak and drawdown are published values; drawdown is displayed as a fraction.
      </div>
      <div class="equity-layout">
        <div class="stack">
          <table class="equity-table" data-testid="run-equity-table">
            <thead>
              <tr>
                <th scope="col">Date (UTC)</th>
                <th scope="col" class="num">Cash</th>
                <th scope="col" class="num">Position</th>
                <th scope="col" class="num">Equity</th>
                <th scope="col" class="num">Peak</th>
                <th scope="col" class="num">Drawdown</th>
              </tr>
            </thead>
            <tbody>
              {#each visible as { point, index } (point.date + index)}
                <tr>
                  <td class="mono" data-field={`points.${index}.date`} data-value={JSON.stringify(point.date)}>{point.date}</td>
                  <td class="mono num" data-field={`points.${index}.cash`} data-value={JSON.stringify(point.cash)}>{cell("cash", point.cash)}</td>
                  <td class="mono num" data-field={`points.${index}.position_value`} data-value={JSON.stringify(point.position_value)}>{cell("position_value", point.position_value)}</td>
                  <td class="mono num" data-field={`points.${index}.equity`} data-value={JSON.stringify(point.equity)}>{cell("equity", point.equity)}</td>
                  <td class="mono num" data-field={`points.${index}.peak_equity`} data-value={JSON.stringify(point.peak_equity)}>{cell("peak_equity", point.peak_equity)}</td>
                  <td class="mono num" data-field={`points.${index}.drawdown`} data-value={JSON.stringify(point.drawdown)}>{cell("drawdown", point.drawdown)}</td>
                </tr>
              {/each}
            </tbody>
          </table>

          <div class="row pager">
            <button type="button" onclick={() => goPage(page - 1)} disabled={page === 0} data-testid="run-equity-previous">
              Previous
            </button>
            <span class="muted small" data-testid="run-equity-page">Page {pageCount === 0 ? 0 : page + 1} of {pageCount}</span>
            <button type="button" onclick={() => goPage(page + 1)} disabled={page + 1 >= pageCount} data-testid="run-equity-next">
              Next
            </button>
            <span class="muted small">{visible.length} shown · {total} published</span>
          </div>
        </div>

        <RunChart {runId} />
      </div>
    {/if}
    <RawJson value={report} label="Raw run equity" testId="run-equity-raw" />
  {/if}
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }
  h3 { margin: 0; }
  .equity-layout {
    display: grid;
    gap: var(--space-4);
    grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.1fr);
    align-items: start;
  }
  @media (max-width: 70rem) {
    .equity-layout { grid-template-columns: 1fr; }
  }
  table.equity-table { font-size: var(--text-xs); }
  table.equity-table th, table.equity-table td { padding: var(--space-1) var(--space-2); }
  .page-size { width: 5rem; }
  .pager { gap: var(--space-2); }
</style>
