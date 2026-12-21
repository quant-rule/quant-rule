<script lang="ts">
  import { call, errorText } from "./api";
  import {
    CHART_HEIGHT,
    CHART_LEFT_INSET,
    CHART_VIEW_HEIGHT,
    CHART_VIEW_WIDTH,
    CHART_WIDTH,
    chartGeometry,
    downloadChart,
  } from "./chart";
  import { formatField } from "./format";
  import { VIEWS } from "./generated/contract";
  import type { RunEquity, RunTrade, RunTrades } from "./types";

  let { runId }: { runId: string } = $props();

  let equity = $state<RunEquity | null>(null);
  let trades = $state<RunTrades | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let selected = $state<RunTrade | null>(null);
  let svg = $state<SVGSVGElement | null>(null);
  let loadedId: string | null = null;
  let tradeError = $state(false);

  /** The shared left/right inset of both plot panels. */
  const PAD = 24;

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
    tradeError = false;
    loading = true;
    void (async () => {
      try {
        const series = await call<RunEquity>(`/runs/${encodeURIComponent(runId)}/equity`);
        if (loadedId === runId) {
          equity = series;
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
    void (async () => {
      try {
        // The server caps a trades read at 1000 rows; markers therefore cover
        // every row the endpoint can publish, in published order.
        const rows = await call<RunTrades>(`/runs/${encodeURIComponent(runId)}/trades?limit=1000`);
        if (loadedId === runId) {
          trades = rows;
        }
      } catch {
        // A missing trades read must not hide the published equity line; the
        // markers are an overlay, not the measurement.
        if (loadedId === runId) {
          tradeError = true;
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

  /** Format one published trade field through its generated contract. */
  function cell(name: string, value: unknown): string {
    const field = VIEWS.RunTrade.fields.find((item) => item.name === name);
    return field === undefined ? String(value ?? "—") : formatField(field, value);
  }
</script>

<section class="stack" data-testid="run-chart">
  <div class="row">
    <h3>Equity and drawdown</h3>
    {#if equity}
      <span class="badge" class:ok={geometry.points.length > 0}>
        {geometry.points.length} points · {geometry.markers.length} markers
      </span>
    {/if}
    <button type="button" data-testid="run-chart-export" onclick={exportChart} disabled={geometry.points.length === 0}>
      Export SVG
    </button>
  </div>
  <p class="muted small">
    Two panels, two scales: equity is read against its own currency axis and
    drawdown against its own percent axis. The date axis is UTC. Trade markers
    use the nearest published point; entry and exit are the published trade
    bars, not a recomputation.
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
        viewBox={`0 0 ${CHART_VIEW_WIDTH} ${CHART_VIEW_HEIGHT}`}
        role="img"
        aria-labelledby="run-chart-title run-chart-description"
        data-testid="run-chart-svg"
      >
        <title id="run-chart-title">Published equity and drawdown with trade markers</title>
        <desc id="run-chart-description">
          The upper panel plots equity against a currency axis; the lower panel plots
          drawdown against a percent axis. Both share a UTC date axis. Entry and exit
          markers are keyboard focusable in date order.
        </desc>

        <text class="chart-title" x="24" y="22" data-testid="run-chart-title">Equity and drawdown</text>
        <text class="axis-note" x="24" y="40">Date (UTC) · equity in account currency · drawdown in percent</text>

        <g class="legend" transform="translate(24, 62)" data-testid="run-chart-legend">
          <line class="swatch equity" x1="0" y1="0" x2="18" y2="0" />
          <text x="24" y="4">Equity</text>
          <line class="swatch drawdown" x1="92" y1="0" x2="110" y2="0" />
          <text x="116" y="4">Drawdown</text>
          <circle class="dot entry" cx="202" cy="0" r="4" />
          <text x="211" y="4">Entry</text>
          <circle class="dot exit" cx="268" cy="0" r="4" />
          <text x="277" y="4">Exit</text>
        </g>

        <g transform={`translate(${CHART_LEFT_INSET}, 78)`} data-testid="run-chart-equity-panel">
          <text class="unit" x={PAD} y="12">Equity (currency)</text>
          {#each geometry.equityTicks as tick (tick.key)}
            <line class="grid" x1={PAD} x2={CHART_WIDTH - PAD} y1={tick.y} y2={tick.y} />
            <text class="tick" x={PAD - 4} y={tick.y + 3} text-anchor="end">{tick.label}</text>
          {/each}
          <line class="axis" x1={PAD} y1="24" x2={PAD} y2="236" />
          <line class="axis" x1={PAD} y1="236" x2={CHART_WIDTH - PAD} y2="236" />
          {#each geometry.dateTicks as tick (tick.key)}
            <line class="grid vertical" x1={tick.x} x2={tick.x} y1="24" y2="236" />
            <text class="tick" x={tick.x} y="254" text-anchor="middle">{tick.label}</text>
          {/each}
          <path class="equity" data-testid="run-chart-equity" d={geometry.equityPath} />
          {#each geometry.markers as marker (marker.key)}
            <circle
              class:entry={marker.kind === "entry"}
              class:exit={marker.kind === "exit"}
              cx={marker.x}
              cy={marker.y}
              r="5"
              tabindex="0"
              role="button"
              aria-label={marker.label}
              data-testid={`run-chart-marker-${marker.key}`}
              onclick={() => pick(marker.trade)}
              onkeydown={(event) => key(event, marker.trade)}
            >
              <title>{marker.label}</title>
            </circle>
          {/each}
        </g>

        <g
          transform={`translate(${CHART_LEFT_INSET}, ${78 + CHART_HEIGHT + 10})`}
          data-testid="run-chart-drawdown-panel"
        >
          <text class="unit" x={PAD} y="12">Drawdown (percent)</text>
          {#each geometry.drawdownTicks as tick (tick.key)}
            <line class="grid" x1={PAD} x2={CHART_WIDTH - PAD} y1={tick.y} y2={tick.y} />
            <text class="tick" x={PAD - 4} y={tick.y + 3} text-anchor="end">{tick.label}</text>
          {/each}
          <line class="axis" x1={PAD} y1="24" x2={PAD} y2="108" />
          <line class="axis" x1={PAD} y1="108" x2={CHART_WIDTH - PAD} y2="108" />
          {#each geometry.dateTicks as tick (tick.key)}
            <line class="grid vertical" x1={tick.x} x2={tick.x} y1="24" y2="108" />
            <text class="tick" x={tick.x} y="126" text-anchor="middle">{tick.label}</text>
          {/each}
          <path class="drawdown" data-testid="run-chart-drawdown" d={geometry.drawdownPath} />
        </g>

        <text class="footer" x="24" y={CHART_VIEW_HEIGHT - 14}>
          Source: the run's published equity and trade records · x axis UTC · published series only
        </text>
      </svg>
    </div>

    {#if tradeError}
      <div class="notice small" data-testid="run-chart-trades-note">
        Trade markers could not be read; the equity and drawdown panels are unaffected.
      </div>
    {:else if trades !== null && !trades.available}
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
          {cell("entry_time", selected.entry_time)} @ {cell("entry_price", selected.entry_price)} →
          {cell("exit_time", selected.exit_time)} @ {cell("exit_price", selected.exit_price)}
        </p>
        <p class="small">
          net {cell("net_pnl", selected.net_pnl)} · fees {cell("execution_fees", selected.execution_fees)} ·
          commission {cell("commission", selected.commission)} · funding {cell("funding", selected.funding)} ·
          hold {cell("hold_bars", selected.hold_bars)} bars · reason {selected.exit_reason}
        </p>
      </div>
    {/if}
  {/if}
</section>

<style>
  h3, h4 { margin: 0; }
  .notice.error { border-left-color: var(--error); color: var(--error-text); }
  .chart { display: grid; gap: 0.4rem; overflow-x: auto; }
  svg {
    width: 100%;
    height: auto;
    background: var(--chart-surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
  }
  @media (max-width: 760px) {
    svg { min-width: 40rem; }
  }
  .chart-title { fill: var(--chart-text); font-size: 16px; font-weight: 650; }
  .axis-note { fill: var(--chart-muted); font-size: 12px; }
  .unit { fill: var(--chart-muted); font-size: 12px; text-transform: uppercase; letter-spacing: 0.05em; }
  .grid { stroke: var(--chart-grid); stroke-width: 1; }
  .grid.vertical { stroke-dasharray: 2 4; }
  .axis { stroke: var(--chart-axis); stroke-width: 1; }
  .tick { fill: var(--chart-axis); font-size: 11px; font-family: var(--mono); }
  .footer { fill: var(--chart-faint); font-size: 10px; }
  .equity { fill: none; stroke: var(--chart-equity); stroke-width: 2; }
  .drawdown { fill: none; stroke: var(--chart-drawdown); stroke-width: 1.5; }
  .legend { color: var(--chart-muted); font-size: 12px; }
  .legend text { fill: var(--chart-muted); }
  .swatch { stroke-width: 2; }
  .swatch.equity { stroke: var(--chart-equity); }
  .swatch.drawdown { stroke: var(--chart-drawdown); }
  .dot.entry { fill: var(--chart-entry); }
  .dot.exit { fill: var(--chart-exit); }
  circle { cursor: pointer; }
  circle.entry { fill: var(--chart-entry); stroke: var(--chart-surface); stroke-width: 1; }
  circle.exit { fill: var(--chart-exit); stroke: var(--chart-surface); stroke-width: 1; }
  circle:focus { outline: none; }
  circle:focus-visible { outline: none; stroke: var(--focus); stroke-width: 3; }
  .badge.ok { color: var(--ok-text); border-color: var(--ok); }
</style>
