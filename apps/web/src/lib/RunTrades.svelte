<script lang="ts">
  import { call, errorText } from "./api";
  import { optionDefault, optionMax } from "./contractOptions";
  import { saveDownload } from "./download";
  import { VIEWS } from "./generated/contract";
  import { formatField } from "./format";
  import RawJson from "./RawJson.svelte";
  import type { RunMetrics, RunReport, RunTrade, RunTrades } from "./types";

  let { runId }: { runId: string } = $props();

  const DEFAULT_PAGE_SIZE = Number(optionDefault("run.trades", "limit") ?? "100");
  const MAX_PAGE_SIZE = optionMax("run.trades", "limit") ?? 1000;
  /** The trades endpoint caps its row limit; this is the same contract maximum. */
  const MAX_ROWS = MAX_PAGE_SIZE;

  let report = $state<RunTrades | null>(null);
  let metrics = $state<RunMetrics | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let exportError = $state<string | null>(null);
  let exporting = $state(false);
  let loadedId: string | null = null;
  let reportLoaded = false;
  let generation = 0;

  let pageSize = $state<number>(DEFAULT_PAGE_SIZE);
  let page = $state(0);
  let side = $state<"" | "long" | "short">("");
  let reason = $state<"" | "strategy" | "stop" | "target">("");
  let dateFilter = $state("");

  const filtering = $derived(side !== "" || reason !== "" || dateFilter.trim() !== "");
  const pageSizeValue = $derived(
    Number.isFinite(pageSize) && pageSize >= 1
      ? Math.min(MAX_PAGE_SIZE, Math.trunc(pageSize))
      : DEFAULT_PAGE_SIZE,
  );
  const filtered = $derived((report?.trades ?? []).filter((trade) => matches(trade)));
  const sourceRows = $derived(filtering ? filtered : report?.trades ?? []);
  const visibleRows = $derived(
    sourceRows.slice(page * pageSizeValue, page * pageSizeValue + pageSizeValue),
  );
  const availableRows = $derived(
    filtering ? filtered.length : Math.min(report?.total ?? 0, MAX_ROWS),
  );
  const exportTruncated = $derived(report !== null && report.total > MAX_ROWS);
  const pageCount = $derived(
    availableRows === 0 ? 0 : Math.ceil(availableRows / pageSizeValue),
  );

  $effect(() => {
    if (runId === loadedId) {
      return;
    }
    loadedId = runId;
    generation += 1;
    report = null;
    metrics = null;
    reportLoaded = false;
    page = 0;
    pageSize = DEFAULT_PAGE_SIZE;
    side = "";
    reason = "";
    dateFilter = "";
    error = null;
    exportError = null;
    void load(runId, DEFAULT_PAGE_SIZE);
  });

  function requestLimit(): number {
    if (filtering) {
      // There is no offset parameter; a filter reads the whole published page.
      return MAX_ROWS;
    }
    return Math.min(MAX_ROWS, pageSizeValue * (page + 1));
  }

  async function load(id: string, limit: number): Promise<void> {
    const token = ++generation;
    loading = true;
    error = null;
    try {
      const reportRequest = reportLoaded
        ? Promise.resolve(null)
        : call<RunReport>(`/runs/${encodeURIComponent(id)}/report`).catch(() => null);
      const [trades, runReport] = await Promise.all([
        call<RunTrades>(`/runs/${encodeURIComponent(id)}/trades?limit=${limit}`),
        reportRequest,
      ]);
      if (token !== generation || loadedId !== id) {
        return;
      }
      report = trades;
      if (runReport !== null) {
        reportLoaded = true;
        metrics = runReport.available ? runReport.metrics : null;
      }
    } catch (failure) {
      if (token === generation && loadedId === id) {
        error = errorText(failure);
      }
    } finally {
      if (token === generation && loadedId === id) {
        loading = false;
      }
    }
  }

  function reload(): void {
    void load(runId, requestLimit());
  }

  function matches(trade: RunTrade): boolean {
    if (side !== "" && trade.side !== side) {
      return false;
    }
    if (reason !== "" && trade.exit_reason !== reason) {
      return false;
    }
    const needle = dateFilter.trim().toLowerCase();
    if (needle === "") {
      return true;
    }
    return `${trade.entry_time} ${trade.exit_time}`.toLowerCase().includes(needle);
  }

  function applyFilters(): void {
    page = 0;
    reload();
  }

  function clearFilters(): void {
    side = "";
    reason = "";
    dateFilter = "";
    page = 0;
    reload();
  }

  function changePageSize(): void {
    const next = Number(pageSize);
    const normalized = Number.isFinite(next)
      ? Math.max(1, Math.min(MAX_PAGE_SIZE, Math.trunc(next)))
      : DEFAULT_PAGE_SIZE;
    const changed = normalized !== pageSizeValue;
    pageSize = normalized;
    page = 0;
    if (changed) {
      reload();
    }
  }

  /** A valid typed size takes effect before the field loses focus. */
  function changePageSizeInput(): void {
    const next = Number(pageSize);
    if (!Number.isInteger(next) || next < 1 || next > MAX_PAGE_SIZE) {
      return;
    }
    page = 0;
    reload();
  }

  function goPage(next: number): void {
    page = Math.max(0, Math.min(next, Math.max(pageCount - 1, 0)));
    reload();
  }

  function number(value: unknown): string {
    return value === null || value === undefined ? "—" : String(value);
  }

  function cell(name: string, value: unknown): string {
    const field = VIEWS.RunTrade.fields.find((item) => item.name === name);
    return field === undefined ? number(value) : formatField(field, value);
  }

  function metric(name: string, value: unknown): string {
    const field = VIEWS.RunMetrics.fields.find((item) => item.name === name);
    return field === undefined ? number(value) : formatField(field, value);
  }

  function countLabel(name: string, value: unknown, one: string, many: string): string {
    return `${metric(name, value)} ${Number(value) === 1 ? one : many}`;
  }

  /** Split the RFC 3339 presentation into a date and a clock line. */
  function day(value: string): string {
    const text = cell("entry_time", value);
    const at = text.indexOf(" ");
    return at < 0 ? text : text.slice(0, at);
  }

  function clock(value: string): string {
    const text = cell("entry_time", value);
    const at = text.indexOf(" ");
    return at < 0 ? "" : text.slice(at + 1);
  }

  function csvField(value: unknown): string {
    const text = value === null || value === undefined ? "" : String(value);
    return /[",\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
  }

  async function exportCsv(): Promise<void> {
    if (report === null) {
      return;
    }
    if (report.total > MAX_ROWS) {
      exportError = `CSV export is disabled: this run publishes ${report.total} closed trades and the endpoint returns at most ${MAX_ROWS}.`;
      return;
    }
    exporting = true;
    exportError = null;
    try {
      let rows = report.trades;
      const published = Math.min(report.total, MAX_ROWS);
      if (rows.length < published) {
        // Export the published set, not only the page currently on screen.
        const full = await call<RunTrades>(`/runs/${encodeURIComponent(runId)}/trades?limit=${MAX_ROWS}`);
        if (full.available) {
          rows = full.trades;
        }
      }
      if (filtering) {
        rows = rows.filter((trade) => matches(trade));
      }
      const header = [
        "trade_id", "side", "quantity", "entry_bar", "entry_time", "entry_price",
        "exit_bar", "exit_time", "exit_price", "gross_pnl", "execution_fees",
        "commission", "funding", "net_pnl", "return_fraction", "hold_bars", "exit_reason",
      ];
      const body = rows.map((trade) => [
        trade.trade_id,
        trade.side,
        trade.quantity,
        trade.entry_bar,
        trade.entry_time,
        trade.entry_price,
        trade.exit_bar,
        trade.exit_time,
        trade.exit_price,
        trade.gross_pnl,
        trade.execution_fees,
        trade.commission,
        trade.funding,
        trade.net_pnl,
        trade.return_fraction,
        trade.hold_bars,
        trade.exit_reason,
      ].map(csvField).join(","));
      const csv = `${header.join(",")}\n${body.join("\n")}${body.length === 0 ? "" : "\n"}`;
      const blob = new Blob([csv], { type: "text/csv;charset=utf-8" });
      saveDownload(blob, `run-${runId.slice(-12)}-trades.csv`);
    } catch (failure) {
      exportError = failure instanceof Error ? failure.message : String(failure);
    } finally {
      exporting = false;
    }
  }
</script>

<section class="stack" data-testid="run-trades">
  <div class="row">
    <h3>Published trades</h3>
    {#if report}
      <span class="badge {report.available ? "ok" : "warn"}">
        {report.available ? `${report.total} closed trades` : "unavailable"}
      </span>
    {/if}
    <label class="row tight">
      <span class="muted small">Rows per page</span>
      <input
        bind:value={pageSize}
        type="number"
        min="1"
        max={MAX_PAGE_SIZE}
        step="1"
        class="mono page-size"
        data-testid="run-trades-limit"
        oninput={changePageSizeInput}
        onchange={changePageSize}
      />
    </label>
    <button
      type="button"
      onclick={() => void exportCsv()}
      disabled={!report?.available || sourceRows.length === 0 || exporting || exportTruncated}
      data-testid="run-trades-export"
    >
      {exporting ? "Exporting…" : "Export CSV"}
    </button>
  </div>

  <div class="row filters">
    <label class="row tight">
      <span class="muted small">Side</span>
      <select bind:value={side} onchange={applyFilters} data-testid="run-trades-side">
        <option value="">All sides</option>
        <option value="long">Long</option>
        <option value="short">Short</option>
      </select>
    </label>
    <label class="row tight">
      <span class="muted small">Exit reason</span>
      <select bind:value={reason} onchange={applyFilters} data-testid="run-trades-reason">
        <option value="">All reasons</option>
        <option value="strategy">Strategy</option>
        <option value="stop">Stop</option>
        <option value="target">Target</option>
      </select>
    </label>
    <label class="row tight">
      <span class="muted small">Entry or exit date</span>
      <input type="date" bind:value={dateFilter} oninput={applyFilters} data-testid="run-trades-date" />
    </label>
    <button type="button" onclick={clearFilters} disabled={!filtering} data-testid="run-trades-clear">
      Clear filters
    </button>
  </div>

  {#if exportError}
    <div class="notice error" role="alert">{exportError}</div>
  {/if}

  {#if exportTruncated && report?.available}
    <div class="notice warn" role="status" data-testid="run-trades-export-limit">
      CSV export is disabled: this run publishes {report.total} closed trades and
      the trades endpoint returns at most {MAX_ROWS}. Exporting would omit
      {report.total - MAX_ROWS} trades.
    </div>
  {/if}

  {#if error}
    <div class="notice error" role="alert" data-testid="run-trades-error">{error}</div>
  {:else if loading && report === null}
    <div class="notice">Loading published trades…</div>
  {:else if report}
    {#if !report.available}
      <div class="notice" role="status" data-testid="run-trades-note">
        {report.note ?? "This run publishes no trades."}
      </div>
    {:else if report.trades.length === 0}
      <div class="notice">No closed trades were published.</div>
    {:else}
      {#if visibleRows.length === 0 && !loading}
        <div class="notice small" data-testid="run-trades-filter-note">
          No published trade matches these filters.
        </div>
      {/if}
      <table class="trades-table" data-testid="run-trades-table">
        <colgroup>
          <col style="width: 5%" />
          <col style="width: 5%" />
          <col style="width: 5%" />
          <col style="width: 11%" />
          <col style="width: 11%" />
          <col style="width: 8%" />
          <col style="width: 7%" />
          <col style="width: 9%" />
          <col style="width: 7%" />
          <col style="width: 9%" />
          <col style="width: 8%" />
          <col style="width: 5%" />
          <col style="width: 10%" />
        </colgroup>
        <thead>
          <tr>
            <th scope="col">Trade</th>
            <th scope="col">Side</th>
            <th scope="col" class="num">Qty</th>
            <th scope="col">Entry (UTC)</th>
            <th scope="col">Exit (UTC)</th>
            <th scope="col" class="num">Gross</th>
            <th scope="col" class="num">Fees</th>
            <th scope="col" class="num">Commission</th>
            <th scope="col" class="num">Funding</th>
            <th scope="col" class="num">Net</th>
            <th scope="col" class="num">Return</th>
            <th scope="col" class="num">Hold</th>
            <th scope="col">Reason</th>
          </tr>
        </thead>
        <tbody>
          {#each visibleRows as trade (trade.trade_id)}
            <tr>
              <td class="mono" data-field={`trades.${trade.trade_id}.trade_id`} data-value={JSON.stringify(trade.trade_id)}>
                {trade.trade_id}
              </td>
              <td>{trade.side}</td>
              <td class="mono num" data-field={`trades.${trade.trade_id}.quantity`} data-value={JSON.stringify(trade.quantity)}>
                {cell("quantity", trade.quantity)}
              </td>
              <td class="mono date-cell" data-field={`trades.${trade.trade_id}.entry_time`} data-value={JSON.stringify(trade.entry_time)}>
                <span class="stamp-day">{day(trade.entry_time)}</span>{" "}
                <span class="muted small">{clock(trade.entry_time)}</span>
                <span>@ {cell("entry_price", trade.entry_price)}</span>
              </td>
              <td class="mono date-cell" data-field={`trades.${trade.trade_id}.exit_time`} data-value={JSON.stringify(trade.exit_time)}>
                <span class="stamp-day">{day(trade.exit_time)}</span>{" "}
                <span class="muted small">{clock(trade.exit_time)}</span>
                <span>@ {cell("exit_price", trade.exit_price)}</span>
              </td>
              <td class="mono num" data-field={`trades.${trade.trade_id}.gross_pnl`} data-value={JSON.stringify(trade.gross_pnl)}>
                {cell("gross_pnl", trade.gross_pnl)}
              </td>
              <td class="mono num" data-field={`trades.${trade.trade_id}.execution_fees`} data-value={JSON.stringify(trade.execution_fees)}>
                {cell("execution_fees", trade.execution_fees)}
              </td>
              <td class="mono num" data-field={`trades.${trade.trade_id}.commission`} data-value={JSON.stringify(trade.commission)}>
                {cell("commission", trade.commission)}
              </td>
              <td class="mono num" data-field={`trades.${trade.trade_id}.funding`} data-value={JSON.stringify(trade.funding)}>
                {cell("funding", trade.funding)}
              </td>
              <td class="mono num" data-field={`trades.${trade.trade_id}.net_pnl`} data-value={JSON.stringify(trade.net_pnl)}>
                {cell("net_pnl", trade.net_pnl)}
              </td>
              <td class="mono num" data-field={`trades.${trade.trade_id}.return_fraction`} data-value={JSON.stringify(trade.return_fraction)}>
                {cell("return_fraction", trade.return_fraction)}
              </td>
              <td class="mono num" data-field={`trades.${trade.trade_id}.hold_bars`} data-value={JSON.stringify(trade.hold_bars)}>
                {cell("hold_bars", trade.hold_bars)}
              </td>
              <td data-field={`trades.${trade.trade_id}.exit_reason`} data-value={JSON.stringify(trade.exit_reason)}>
                {trade.exit_reason}
              </td>
            </tr>
          {/each}
        </tbody>
        <tfoot>
          {#if metrics}
            <tr>
              <td colspan="9" data-testid="run-trades-totals">
                Published totals · {countLabel("wins", metrics.wins, "win", "wins")} · {countLabel("losses", metrics.losses, "loss", "losses")}
              </td>
              <td class="mono num" data-field="totals.net_pnl" data-value={JSON.stringify(metrics.net_pnl)}>
                {metric("net_pnl", metrics.net_pnl)}
              </td>
              <td colspan="3" class="muted small">
                {metric("trades", metrics.trades)} closed trades
              </td>
            </tr>
          {:else}
            <tr>
              <td colspan="13" class="muted small" data-testid="run-trades-totals-unknown">
                Published totals are unavailable; no total is computed in the browser.
              </td>
            </tr>
          {/if}
        </tfoot>
      </table>

      <div class="row pager">
        <button type="button" onclick={() => goPage(page - 1)} disabled={page === 0 || loading} data-testid="run-trades-previous">
          Previous
        </button>
        <span class="muted small" data-testid="run-trades-page">
          Page {pageCount === 0 ? 0 : page + 1} of {pageCount}
        </span>
        <button type="button" onclick={() => goPage(page + 1)} disabled={page + 1 >= pageCount || loading} data-testid="run-trades-next">
          Next
        </button>
        <span class="muted small" data-testid="run-trades-count">
          {availableRows === 0 ? "No rows" : `${visibleRows.length} shown · ${availableRows}${report.total > availableRows ? ` of ${report.total}` : ""} published`}
          {#if filtering}
            · filtered from {report.trades.length} loaded
          {/if}
        </span>
      </div>

      {#if report.trades.length < report.total}
        <p class="muted small" data-testid="run-trades-limit-note">
          The trades endpoint returns a prefix and has no offset parameter. A
          page change loads a longer prefix, up to {MAX_ROWS} rows; the totals
          above come from the published report, not from the loaded prefix.
        </p>
      {/if}
    {/if}
    <RawJson value={report} label="Raw run trades" testId="run-trades-raw" />
  {/if}
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }
  h3 { margin: 0; }
  .filters { gap: var(--space-2); }
  .filters label { width: auto; }
  .filters select, .filters input { width: auto; min-width: 9rem; }
  .page-size { width: 5rem; }
  table.trades-table {
    table-layout: fixed;
    font-size: var(--text-xs);
  }
  table.trades-table th,
  table.trades-table td {
    padding: var(--space-1) var(--space-2);
    vertical-align: top;
  }
  table.trades-table th {
    white-space: normal;
    overflow-wrap: anywhere;
  }
  table.trades-table td.num {
    white-space: normal;
    overflow-wrap: anywhere;
    font-size: var(--text-xs);
  }
  table.trades-table td.date-cell {
    white-space: normal;
    overflow-wrap: anywhere;
    font-size: var(--text-xs);
  }
  table.trades-table td.date-cell span {
    display: block;
  }
  table.trades-table td[data-field$=".net_pnl"],
  table.trades-table td[data-field$=".return_fraction"],
  table.trades-table td[data-field$=".exit_reason"] {
    font-weight: 650;
    color: var(--text);
  }
  table.trades-table td[data-field$=".side"] {
    text-transform: uppercase;
    font-weight: 650;
  }
  table.trades-table .stamp-day {
    display: block;
  }
  table.trades-table tfoot td {
    border-top: 1px solid var(--line-strong);
    font-weight: 600;
  }
  .pager { gap: var(--space-2); }
</style>
