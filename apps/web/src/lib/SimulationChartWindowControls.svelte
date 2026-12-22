<script lang="ts">
  /**
   * The simulation chart's candle/context display-window controls.
   *
   * The local inputs follow the series window; applying them validates whole
   * numbers before calling the parent's display-window callback.
   */
  import type { ChartSeries } from "./chart/types";

  let {
    series,
    onApplyWindow,
    downloadError = $bindable<string | null>(null),
  }: {
    series: ChartSeries;
    onApplyWindow?: (candles: number, contextBars: number) => void;
    downloadError?: string | null;
  } = $props();

  let candlesInput = $state(0);
  let contextInput = $state(0);
  let seenSeries = $state<string | null>(null);

  const markingCount = $derived(
    series.candles.filter((candle) => candle.markable).length,
  );

  $effect(() => {
    const key = `${series.chart}:${series.candles.length}:${series.context_bars}`;
    if (key === seenSeries) {
      return;
    }
    seenSeries = key;
    candlesInput = markingCount;
    contextInput = series.context_bars;
  });

  function applyWindow(): void {
    if (onApplyWindow === undefined) {
      return;
    }
    const rawCandles = Number(candlesInput);
    const rawContext = Number(contextInput);
    if (!Number.isFinite(rawCandles) || !Number.isFinite(rawContext)) {
      downloadError = "Candles and context must be whole numbers.";
      return;
    }
    const candles = Math.max(1, Math.min(series.window_bars, Math.trunc(rawCandles)));
    const context = Math.max(0, Math.trunc(rawContext));
    downloadError = null;
    onApplyWindow(candles, context);
  }
</script>

<div class="row" data-testid="sim-display-controls">
  <label>
    <span class="muted small">Candles</span>
    <input
      type="number"
      min="1"
      max={series.window_bars}
      bind:value={candlesInput}
      aria-label="Marking candles to display"
      data-field="candles"
    />
  </label>
  <label>
    <span class="muted small">Context</span>
    <input
      type="number"
      min="0"
      max="10000"
      bind:value={contextInput}
      aria-label="Context bars per side"
      data-field="context_bars"
    />
  </label>
  <button type="button" onclick={applyWindow} data-testid="sim-apply-window">
    Apply
  </button>
  <span class="muted small">
    Marking {series.marking_start}..{series.marking_end}
    {#if series.context_start !== null && series.context_end !== null}
      · context {series.context_start}..{series.context_end}
    {/if}
  </span>
</div>
