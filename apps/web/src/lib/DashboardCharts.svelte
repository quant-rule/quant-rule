<script lang="ts">
  /**
   * The dashboard's trade-distribution and benchmark charts.
   *
   * The chart bytes come from the canonical server export; the browser only
   * fetches and displays them. A chart the run cannot support keeps the
   * manifest's stable reason instead of an empty box.
   */
  import { call, errorText, fetchBytes } from "./api";
  import { CHART_DOCS } from "./docs";
  import type { RunChartManifest } from "./types";

  let { runId }: { runId: string } = $props();

  const IDS = ["equity", "trade_pnl", "trade_return", "benchmark"] as const;
  let manifest = $state<RunChartManifest | null>(null);
  let urls = $state<Record<string, string>>({});
  let imageErrors = $state<Record<string, string>>({});
  let error = $state<string | null>(null);
  let generation = 0;

  $effect(() => {
    const id = runId;
    const at = ++generation;
    manifest = null;
    error = null;
    urls = {};
    imageErrors = {};
    const created: Record<string, string> = {};
    const failed: Record<string, string> = {};
    void (async () => {
      try {
        const value = await call<RunChartManifest>(`/runs/${encodeURIComponent(id)}/charts`);
        if (at !== generation) return;
        manifest = value;
        for (const chart of value.charts) {
          if (!IDS.includes(chart.id as (typeof IDS)[number]) || !chart.available) continue;
          try {
            const bytes = await fetchBytes(
              `/runs/${encodeURIComponent(id)}/charts/${chart.id}`,
            );
            if (at !== generation) return;
            created[chart.id] = URL.createObjectURL(new Blob([bytes], { type: "image/svg+xml" }));
          } catch (failure) {
            if (at !== generation) return;
            failed[chart.id] = errorText(failure);
          }
        }
        if (at === generation) {
          urls = created;
          imageErrors = failed;
        }
      } catch (failure) {
        if (at === generation) error = errorText(failure);
      }
    })();
    return () => {
      generation += 1;
      for (const url of Object.values(created)) URL.revokeObjectURL(url);
    };
  });

  function doc(id: string) {
    return CHART_DOCS.find((chart) => chart.id === id);
  }

  function chart(id: (typeof IDS)[number]) {
    return manifest?.charts.find((item) => item.id === id);
  }
</script>

<section class="card" data-testid="dashboard-distributions">
  <div class="row">
    <div class="stack tight">
      <h3>Equity, trade distribution, and benchmark</h3>
      <p class="muted small">The same canonical SVGs as the Charts tab: published equity with its running peak and normalized benchmark, net P&L and return distributions per closed trade, and the execution-timeframe benchmark. Presentation only.</p>
    </div>
    <span class="spacer"></span>
    <span class="badge evaluation">presentation · not evidence</span>
  </div>
  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {:else if manifest === null}
    <div class="notice">Loading the distribution charts…</div>
  {:else}
    <div class="grid charts">
      {#each IDS as id (id)}
        {@const ref = chart(id)}
        <article class="chart-card" data-testid={`dashboard-chart-${id}`}>
          <div class="row">
            <strong>{doc(id)?.title ?? id}</strong>
            <span class="spacer"></span>
            {#if ref?.available}<span class="badge ok">available</span>{:else}<span class="badge neutral">{ref?.reason ?? "unavailable"}</span>{/if}
          </div>
          {#if ref?.available && urls[id]}
            <img src={urls[id]} alt={`${doc(id)?.title ?? id} for run ${runId}`} loading="lazy" />
          {:else if ref?.available && imageErrors[id]}
            <div class="notice error small" role="alert">{imageErrors[id]}</div>
          {:else}
            <div class="notice small">{ref?.reason ?? "No published data for this chart."}</div>
          {/if}
          <p class="muted small">{doc(id)?.definition ?? "Deterministic chart export."}</p>
        </article>
      {/each}
    </div>
  {/if}
</section>

<style>
  .charts { grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr)); align-items: start; }
  .chart-card { gap: 0.5rem; min-width: 0; overflow-x: auto; }
  .chart-card img { display: block; width: 100%; height: auto; border: 1px solid var(--line); background: var(--chart-surface); }
  @media (max-width: 760px) {
    .chart-card img { min-width: 32rem; }
  }
</style>
