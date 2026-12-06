<script lang="ts">
  /**
   * Two published runs side by side.
   *
   * The server computes every candidate, baseline, and delta value and declares
   * which direction is better. The screen only names the winner from those
   * published numbers; it never computes a metric or a delta of its own.
   */
  import { formatDecimal, formatField } from "./format";
  import { VIEWS } from "./generated/contract";
  import type { RunComparison, RunComparisonRow } from "./types";
  import { shortId } from "./runs";
  import StatusBadge from "./StatusBadge.svelte";

  let { comparison }: { comparison: RunComparison } = $props();

  function metricField(metric: string) {
    return VIEWS.RunMetrics.fields.find((field) => field.name === metric) ?? null;
  }

  function metricValue(metric: string, value: number | null): string {
    if (value === null) {
      return "—";
    }
    const field = metricField(metric);
    return field === null ? formatDecimal(value) : formatField(field, value);
  }

  function winner(row: RunComparisonRow): string {
    if (
      row.candidate === null ||
      row.baseline === null ||
      row.delta === null ||
      row.direction === "neutral"
    ) {
      return "—";
    }
    if (row.candidate === row.baseline) {
      return "tie";
    }
    const candidateBetter =
      row.direction === "lower"
        ? row.candidate < row.baseline
        : row.candidate > row.baseline;
    return candidateBetter ? "candidate" : "baseline";
  }

  function tone(name: string): "ok" | "warn" | "neutral" {
    if (name === "candidate") return "ok";
    if (name === "baseline") return "warn";
    return "neutral";
  }
</script>

<div class="stack" data-testid="run-bulk-compare">
  <div class="row">
    <strong>Candidate</strong>
    <span class="mono" title={comparison.candidate_run_id}>{shortId(comparison.candidate_run_id)}</span>
    <StatusBadge status={comparison.candidate_status} />
    <span class="muted">vs</span>
    <strong>Baseline</strong>
    <span class="mono" title={comparison.baseline_run_id}>{shortId(comparison.baseline_run_id)}</span>
    <StatusBadge status={comparison.baseline_status} />
  </div>

  {#if !comparison.available}
    <div class="notice" role="status">{comparison.note ?? "The comparison is unavailable."}</div>
  {:else}
    <p class="muted small">
      The winner is the run with the better published value for each metric's
      declared direction. A tie or a neutral direction names no winner.
    </p>
    <div class="table-scroll">
      <table>
        <thead>
          <tr>
            <th>Metric</th>
            <th>Candidate</th>
            <th>Baseline</th>
            <th>Delta</th>
            <th>Better</th>
            <th>Winner</th>
          </tr>
        </thead>
        <tbody>
          {#each comparison.rows as row (row.metric)}
            {@const best = winner(row)}
            <tr>
              <td data-field="metric" data-value={JSON.stringify(row.metric)}>{row.metric}</td>
              <td class="mono" data-field={`rows.${row.metric}.candidate`} data-value={JSON.stringify(row.candidate)}>
                <span data-field="candidate" data-value={JSON.stringify(row.candidate)}>
                  {metricValue(row.metric, row.candidate)}
                </span>
              </td>
              <td class="mono" data-field={`rows.${row.metric}.baseline`} data-value={JSON.stringify(row.baseline)}>
                <span data-field="baseline" data-value={JSON.stringify(row.baseline)}>
                  {metricValue(row.metric, row.baseline)}
                </span>
              </td>
              <td class="mono" data-field={`rows.${row.metric}.delta`} data-value={JSON.stringify(row.delta)}>
                <span data-field="delta" data-value={JSON.stringify(row.delta)}>
                  {metricValue(row.metric, row.delta)}
                </span>
              </td>
              <td data-field="direction" data-value={JSON.stringify(row.direction)}>{row.direction}</td>
              <td data-field="winner" data-value={JSON.stringify(best)}>
                {#if best === "—"}
                  <span class="muted">{best}</span>
                {:else}
                  <StatusBadge status={best} tone={tone(best)} />
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>
