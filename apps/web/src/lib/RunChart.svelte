<script lang="ts">
  import { call, errorText } from "./api";
  import { CHART_HEIGHT, CHART_WIDTH, chartGeometry, downloadChart } from "./chart";
  import type { RunEquity, RunTrade, RunTrades } from "./types";

  let { runId }: { runId: string } = $props();

  let equity = $state<RunEquity | null>(null);
  let trades = $state<RunTrades | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let selected = $state<RunTrade | null>(null);
  let svg = $state<SVGSVGElement | null>(null);
  let loadedId: string | null = null;

  const geometry = $derived(chartGeometry(equity?.points ?? [], trades?.trades ?? []));

  $effect(() => {
    if (runId === loadedId) {
      return;
    }
    loadedId = runId;
    equity = null;
    trades = null;
    selected = null;
    error = null;
    loading = true;
    void (async () => {
      try {
        const [series, rows] = await Promise.all([
          call<RunEquity>(`/runs/${encodeURIComponent(runId)}/equity`),
          call<RunTrades>(`/runs/${encodeURIComponent(runId)}/trades?limit=100`),
        ]);
        if (loadedId !== runId) {
          return;
        }
        equity = series;
        trades = rows;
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

  function pick(trade: RunTrade): void {
    selected = trade;
  }

  function key(event: KeyboardEvent, trade: RunTrade): void {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      pick(trade);
    }
  }

  function exportChart(): void {
    if (svg !== null) {
      downloadChart(svg, runId);
    }
  }
</script>

<section class="stack" data-testid="run-chart">
  <div class="row">
    <h3>Equity and drawdown</h3>
    {#if equity}
      <span class="badge" class:ok={geometry.points.length > 0}>
        {geometry.points.length} points
      </span>
    {/if}
    <button type="button" data-testid="run-chart-export" onclick={exportChart} disabled={geometry.points.length === 0}>
      Export SVG
    </button>
  </div>
  <p class="muted small">
    Deterministic SVG from the published equity series; trade markers use the
    nearest published point. Entry and exit are the published trade bars, not a
    recomputation.
  </p>

  {#if error}
    <div class="notice error" role="alert" data-testid="run-chart-error">{error}</div>
  {:else if loading && equity === null}
    <div class="notice">Loading the published equity series…</div>
  {:else if equity === null || !equity.available || geometry.points.length === 0}
    <div class="notice" data-testid="run-chart-note">
      {equity?.note ?? "The run publishes no equity series."}
    </div>
  {:else}
    <div class="chart">
      <svg
        bind:this={svg}
        viewBox={`0 0 ${CHART_WIDTH} ${CHART_HEIGHT}`}
        role="img"
        aria-label="Published equity and drawdown with trade markers"
        data-testid="run-chart-svg"
      >
        <line class="axis" x1="24" y1={CHART_HEIGHT - 24} x2={CHART_WIDTH - 24} y2={CHART_HEIGHT - 24} />
        <path class="drawdown" d={geometry.drawdownPath} />
        <path class="equity" data-testid="run-chart-equity" d={geometry.equityPath} />
        {#each geometry.markers as marker (marker.key)}
          <circle
            class:entry={marker.kind === "entry"}
            class:exit={marker.kind === "exit"}
            cx={marker.x}
            cy={marker.y}
            r="4.5"
            tabindex="0"
            role="button"
            aria-label={`Trade ${marker.tradeId} ${marker.kind}`}
            data-testid={`run-chart-marker-${marker.key}`}
            onclick={() => pick(marker.trade)}
            onkeydown={(event) => key(event, marker.trade)}
          />
        {/each}
        <text class="label" x="24" y="18">{geometry.maxEquity.toFixed(2)}</text>
        <text class="label" x="24" y={CHART_HEIGHT - 30}>{geometry.minEquity.toFixed(2)}</text>
      </svg>
      <div class="legend">
        <span><i class="line equity"></i> equity</span>
        <span><i class="line drawdown"></i> drawdown</span>
        <span><i class="dot entry"></i> entry</span>
        <span><i class="dot exit"></i> exit</span>
      </div>
    </div>

    {#if trades !== null && !trades.available}
      <div class="notice small" data-testid="run-chart-trades-note">
        {trades.note ?? "The run publishes no trades; the equity line is unaffected."}
      </div>
    {/if}

    {#if selected}
      <div class="card" data-testid="run-chart-trade-detail">
        <div class="row">
          <h4>Trade {selected.trade_id}</h4>
          <span class="badge">{selected.side}</span>
          <span class="muted small">entry bar {selected.entry_bar} · exit bar {selected.exit_bar}</span>
        </div>
        <p class="mono small">
          {selected.entry_time} @ {selected.entry_price} → {selected.exit_time} @ {selected.exit_price}
        </p>
        <p class="small">
          net {selected.net_pnl} · fees {selected.execution_fees} · commission {selected.commission} ·
          funding {selected.funding} · hold {selected.hold_bars} bars · reason {selected.exit_reason}
        </p>
      </div>
    {/if}
  {/if}
</section>

<style>
  .stack { display: grid; gap: 0.6rem; }
  .row { display: flex; gap: 0.6rem; align-items: center; flex-wrap: wrap; }
  h3, h4 { margin: 0; }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; }
  .notice { padding: 0.5rem 0.7rem; border-left: 3px solid var(--accent); background: #0d1219; border-radius: 6px; }
  .notice.error { border-left-color: #ff8a80; color: #ff8a80; }
  .chart { display: grid; gap: 0.4rem; }
  svg { width: 100%; height: auto; background: #0d1219; border: 1px solid var(--line); border-radius: 10px; }
  .axis { stroke: var(--line); stroke-width: 1; }
  .equity { fill: none; stroke: var(--accent); stroke-width: 2; }
  .drawdown { fill: none; stroke: #ff8a80; stroke-width: 1.2; stroke-dasharray: 4 4; }
  .label { fill: var(--muted); font-size: 11px; font-family: ui-monospace, SFMono-Regular, monospace; }
  circle { cursor: pointer; }
  circle.entry { fill: #7ee2a8; stroke: #0d1219; stroke-width: 1; }
  circle.exit { fill: #ffb74d; stroke: #0d1219; stroke-width: 1; }
  circle:focus { outline: none; stroke: var(--accent); stroke-width: 2; }
  .legend { display: flex; gap: 0.8rem; flex-wrap: wrap; color: var(--muted); font-size: 0.78rem; }
  .line { display: inline-block; width: 1.2rem; height: 0.15rem; margin-right: 0.25rem; vertical-align: middle; }
  .line.equity { background: var(--accent); }
  .line.drawdown { background: #ff8a80; }
  .dot { display: inline-block; width: 0.5rem; height: 0.5rem; border-radius: 50%; margin-right: 0.25rem; vertical-align: middle; }
  .dot.entry { background: #7ee2a8; }
  .dot.exit { background: #ffb74d; }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 10px; padding: 0.7rem; display: grid; gap: 0.4rem; }
  .mono { font-family: ui-monospace, SFMono-Regular, monospace; overflow-wrap: anywhere; }
  .badge { border: 1px solid var(--line); border-radius: 999px; padding: 0.1rem 0.45rem; font-size: 0.78rem; }
  .badge.ok { color: #7ee2a8; border-color: #7ee2a8; }
</style>
