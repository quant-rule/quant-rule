<script lang="ts">
  /**
   * The chart legend derived from the published series.
   *
   * Every row is present because the scene carries that series or marker. The
   * shape and the word travel together, so the legend is never a colour-only
   * claim about data the response did not contain.
   */
  import type { LegendEntry } from "./chart/scene";

  let {
    entries,
    title = "Legend",
  }: { entries: readonly LegendEntry[]; title?: string } = $props();

  function glyph(role: string): string {
    switch (role) {
      case "candle-up":
      case "mark-entry":
        return "▲";
      case "candle-down":
      case "mark-exit":
        return "▼";
      case "volume":
        return "▮";
      case "event-divergence":
        return "◆";
      case "event-signal":
        return "➤";
      case "event-level":
        return "●";
      case "level":
        return "┄";
      case "panel":
        return "∿";
      default:
        return "—";
    }
  }
</script>

<div class="legend" aria-label={title} data-testid="chart-legend">
  <span class="legend-title">{title}</span>
  {#if entries.length === 0}
    <span class="muted small">No published series to legend.</span>
  {:else}
    {#each entries as entry (entry.key)}
      <span class="legend-item" data-legend-role={entry.role}>
        <i class="glyph {entry.role}" aria-hidden="true">{glyph(entry.role)}</i>
        <span>{entry.label}</span>
      </span>
    {/each}
  {/if}
</div>

<style>
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 0.55rem 0.9rem;
    align-items: center;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.4rem 0.6rem;
    background: var(--panel);
  }

  .legend-title {
    color: var(--muted);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }

  .legend-item {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    font-size: var(--text-xs);
  }

  .glyph {
    display: inline-grid;
    place-items: center;
    width: 1rem;
    font-style: normal;
    line-height: 1;
    color: var(--muted);
  }

  .glyph.candle-up,
  .glyph.mark-entry {
    color: var(--chart-good);
  }

  .glyph.candle-down,
  .glyph.mark-exit {
    color: var(--chart-bad);
  }

  .glyph.ema-fast {
    color: var(--chart-level);
  }

  .glyph.ema-mid {
    color: var(--chart-signal);
  }

  .glyph.ema-slow {
    color: var(--chart-event);
  }

  .glyph.level {
    color: var(--chart-level);
  }

  .glyph.panel {
    color: var(--chart-axis);
  }

  .glyph.event-level,
  .glyph.event-divergence,
  .glyph.event-signal {
    color: var(--chart-signal);
  }

  .glyph.volume {
    color: var(--chart-axis);
  }
</style>
