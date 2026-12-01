<script lang="ts">
  import { call, errorText } from "./api";
  import { VIEWS } from "./generated/contract";
  import { formatNumber } from "./recordView";
  import RawJson from "./RawJson.svelte";
  import type { RunTrades } from "./types";

  let { runId }: { runId: string } = $props();

  let report = $state<RunTrades | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let loadedId: string | null = null;
  let limit = $state(100);

  async function load(id: string, rows: number): Promise<void> {
    loading = true;
    error = null;
    try {
      const value = await call<RunTrades>(
        `/runs/${encodeURIComponent(id)}/trades?limit=${rows}`,
      );
      if (loadedId === id) {
        report = value;
      }
    } catch (failure) {
      if (loadedId === id) {
        error = errorText(failure);
      }
    } finally {
      if (loadedId === id) {
        loading = false;
      }
    }
  }

  $effect(() => {
    if (runId === loadedId) {
      return;
    }
    loadedId = runId;
    report = null;
    limit = 100;
    void load(runId, 100);
  });

  function number(value: unknown): string {
    if (value === null || value === undefined) {
      return "—";
    }
    return typeof value === "number" ? value.toFixed(6) : String(value);
  }

  function cell(name: string, value: unknown): string {
    const field = VIEWS.RunTrade.fields.find((item) => item.name === name);
    return formatNumber(field?.format ?? null, value) ?? number(value);
  }

  function reload(): void {
    void load(runId, limit);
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
    <label class="row">
      <span class="muted small">Limit</span>
      <input
        bind:value={limit}
        type="number"
        min="1"
        max="1000"
        data-testid="run-trades-limit"
        onchange={reload}
        class="mono"
      />
    </label>
  </div>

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
      <div class="table-scroll">
        <table data-testid="run-trades-table">
          <thead>
            <tr>
              <th>Trade</th><th>Side</th><th>Qty</th><th>Entry</th><th>Exit</th>
              <th>Gross</th><th>Fees</th><th>Commission</th><th>Funding</th><th>Net</th><th>Return</th><th>Hold</th><th>Reason</th>
            </tr>
          </thead>
          <tbody>
            {#each report.trades as trade (trade.trade_id)}
              <tr>
                <td class="mono" data-field={`trades.${trade.trade_id}.trade_id`}>{trade.trade_id}</td>
                <td>{trade.side}</td>
                <td class="mono">{cell("quantity", trade.quantity)}</td>
                <td class="mono">{trade.entry_time} @ {cell("entry_price", trade.entry_price)}</td>
                <td class="mono">{trade.exit_time} @ {cell("exit_price", trade.exit_price)}</td>
                <td class="mono">{cell("gross_pnl", trade.gross_pnl)}</td>
                <td class="mono">{cell("execution_fees", trade.execution_fees)}</td>
                <td class="mono">{cell("commission", trade.commission)}</td>
                <td class="mono">{cell("funding", trade.funding)}</td>
                <td class="mono">{cell("net_pnl", trade.net_pnl)}</td>
                <td class="mono">{cell("return_fraction", trade.return_fraction)}</td>
                <td class="mono">{trade.hold_bars}</td>
                <td>{trade.exit_reason}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      {#if report.trades.length < report.total}
        <p class="muted small">
          Showing {report.trades.length} of {report.total}; raise the limit to read more.
        </p>
      {/if}
    {/if}
    <RawJson value={report} label="Raw run trades" testId="run-trades-raw" />
  {/if}
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }
  h3 { margin: 0; }
  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; padding: 0.35rem 0.5rem; border-bottom: 1px solid var(--line); vertical-align: top; }
  th { color: var(--muted); font-weight: 500; white-space: nowrap; }
</style>
