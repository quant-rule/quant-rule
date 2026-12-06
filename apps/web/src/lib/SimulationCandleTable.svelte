<script lang="ts">
  /**
   * The per-candle table and JSON download.
   *
   * The table is the human view of the same series the shell prints. The
   * context rows are read-only and show the absolute bar identity; the marking
   * rows show the window bar the mark command accepts. The JSON download is the
   * series itself, so the browser and the shell expose the same numbers.
   */
  import { formatDecimal, formatTimestamp } from "./format";
  import type { ChartSeries } from "./chart/types";

  let { series }: { series: ChartSeries } = $props();

  function barText(candle: ChartSeries["candles"][number]): string {
    return candle.window_bar === null ? String(candle.absolute_bar) : String(candle.window_bar);
  }

  function number(value: number | null | undefined): string {
    return value === null || value === undefined || !Number.isFinite(value)
      ? "—"
      : formatDecimal(value);
  }

  function timeText(value: string): string {
    return value.trim() === "" ? "—" : formatTimestamp(value);
  }

  function downloadJson(): void {
    const text = JSON.stringify(series, null, 2);
    const blob = new Blob([text], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = `simulation-${series.sim_id}-window-${series.chart}-candles.json`;
    anchor.click();
    URL.revokeObjectURL(url);
  }
</script>

<details class="candle-block" data-testid="simulation-candles" open>
  <summary>
    Candle data · {series.candles.length} rows · TF {series.timeframe_secs}s
  </summary>
  <div class="row">
    <span class="muted small">
      Marking {series.marking_start}..{series.marking_end}
      {#if series.context_start !== null && series.context_end !== null}
        · context {series.context_start}..{series.context_end}
      {/if}
    </span>
    <button type="button" onclick={downloadJson} data-testid="candle-json">
      Download candle JSON
    </button>
  </div>
  <div class="table-wrap">
    <table class="candle-table">
      <thead>
        <tr>
          <th>bar</th>
          <th>absolute</th>
          <th>time</th>
          <th>context</th>
          <th>markable</th>
          <th>open</th>
          <th>high</th>
          <th>low</th>
          <th>close</th>
          <th>volume</th>
          <th>ema fast</th>
          <th>ema mid</th>
          <th>ema slow</th>
          <th>panel</th>
        </tr>
      </thead>
      <tbody>
        {#each series.candles as candle, index (candle.absolute_bar)}
          <tr class:context={candle.context} data-absolute-bar={candle.absolute_bar}>
            <td class="mono" data-field="bar">{barText(candle)}</td>
            <td class="mono">{candle.absolute_bar}</td>
            <td class="mono">{timeText(candle.time)}</td>
            <td>{candle.context ? "yes" : "no"}</td>
            <td>{candle.markable ? "yes" : "no"}</td>
            <td class="mono">{number(candle.open)}</td>
            <td class="mono">{number(candle.high)}</td>
            <td class="mono">{number(candle.low)}</td>
            <td class="mono">{number(candle.close)}</td>
            <td class="mono">{number(candle.volume)}</td>
            <td class="mono">{number(series.ema_fast[index])}</td>
            <td class="mono">{number(series.ema_mid[index])}</td>
            <td class="mono">{number(series.ema_slow[index])}</td>
            <td class="mono">{number(series.panel.values[index])}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</details>

<style>
  .candle-block {
    border-top: 1px solid var(--line);
    padding-top: var(--space-2);
  }
  .table-wrap {
    max-height: 24rem;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
  }
  .candle-table {
    border-collapse: collapse;
    width: 100%;
    font-size: var(--text-xs);
  }
  .candle-table th,
  .candle-table td {
    padding: 2px 6px;
    white-space: nowrap;
    text-align: right;
    border-bottom: 1px solid var(--line);
  }
  .candle-table th {
    position: sticky;
    top: 0;
    background: var(--panel);
    color: var(--muted);
  }
  tr.context {
    color: var(--muted);
    background: var(--chart-band);
  }
</style>
