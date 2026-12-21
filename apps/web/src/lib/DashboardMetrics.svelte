<script lang="ts">
  /**
   * The twelve headline metrics, grouped for research reading.
   *
   * The metrics and definitions come from the published analysis and the
   * generated metric dictionary. Definitions are native disclosures so they
   * stay keyboard accessible and never replace the value or its reason.
   */
  import { METRIC_GROUPS, formatMetric, metricById, metricTone } from "./dashboard";
  import { metricDoc } from "./docs";
  import type { RunAnalysis } from "./types";

  let { analysis }: { analysis: RunAnalysis } = $props();
</script>

<section class="metric-groups card" data-testid="dashboard-kpis" aria-labelledby="dashboard-metrics-title">
  <div class="row">
    <h3 id="dashboard-metrics-title">Metric groups</h3>
    <span class="spacer"></span>
    <span class="badge evaluation">derived · not evidence</span>
  </div>
  <div class="groups">
    {#each METRIC_GROUPS as group (group.id)}
      <section class="metric-group" aria-labelledby={`metric-group-${group.id}`} data-testid={`dashboard-group-${group.id}`}>
        <h4 id={`metric-group-${group.id}`}>{group.title}</h4>
        <div class="metric-list">
          {#each group.ids as id (id)}
            {@const item = metricById(analysis, id)}
            {@const doc = metricDoc(id)}
            <div class="metric-row" data-metric-id={id} data-testid={`dashboard-metric-${id}`}>
              <div class="row metric-head">
                <span class="metric-label">{doc.label}</span>
                <span class="spacer"></span>
                <strong class="mono metric-value {metricTone(id, item)}">{formatMetric(item)}</strong>
              </div>
              <div class="row tight metric-meta">
                {#if item?.status === "available"}
                  <span class="badge neutral">{item.source}</span>
                {:else}
                  <span class="badge neutral">{item?.status ?? "unavailable"}</span>
                {/if}
                {#if item?.status !== "available"}
                  <span class="muted small" data-testid={`dashboard-metric-reason-${id}`}>
                    {item?.reason ?? "no reason published"}
                  </span>
                {/if}
              </div>
              <details class="definition">
                <summary>Definition</summary>
                <p class="small">{doc.definition}</p>
                <p class="mono xs">{doc.formula}</p>
                <p class="muted xs">
                  {doc.unit} · direction {doc.direction} · source {doc.source} · {doc.availability}
                </p>
              </details>
            </div>
          {/each}
        </div>
      </section>
    {/each}
  </div>
</section>

<style>
  .metric-groups { gap: var(--space-2); }
  .groups {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--space-3);
    align-items: start;
  }
  .metric-group {
    display: grid;
    gap: var(--space-1);
    min-width: 0;
  }
  .metric-group h4 {
    margin: 0;
    font-size: var(--text-xs);
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
  .metric-list { display: grid; gap: var(--space-2); }
  .metric-row {
    border-top: 1px solid var(--line);
    padding-top: var(--space-2);
    display: grid;
    gap: 0.15rem;
    min-width: 0;
  }
  .metric-head { gap: var(--space-2); align-items: baseline; }
  .metric-label { font-size: var(--text-sm); }
  .metric-value { font-size: var(--text-lg); font-variant-numeric: tabular-nums; }
  .metric-value.positive { color: var(--positive); }
  .metric-value.negative { color: var(--negative); }
  .metric-value.caution { color: var(--caution); }
  .metric-value.evaluation { color: var(--evaluation); }
  .metric-value.info { color: var(--info); }
  .metric-meta { gap: var(--space-1); }
  .definition summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-xs);
    width: fit-content;
  }
  .definition p { margin: 0.2rem 0 0; }
  @media (max-width: 1100px) {
    .groups { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
  @media (max-width: 560px) {
    .groups { grid-template-columns: 1fr; }
  }
</style>
