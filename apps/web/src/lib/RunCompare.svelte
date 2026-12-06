<script lang="ts">
  import { call, errorText } from "./api";
  import { formatDecimal, formatField, formatInteger } from "./format";
  import { VIEWS } from "./generated/contract";
  import RawJson from "./RawJson.svelte";
  import type { RunComparison, RunSummary } from "./types";

  let { runId }: { runId: string } = $props();

  let baseline = $state("");
  let comparison = $state<RunComparison | null>(null);
  let loading = $state(false);
  let error = $state<string | null>(null);

  async function compare(): Promise<void> {
    const id = baseline.trim();
    if (id === "") {
      error = "A baseline run id is required.";
      return;
    }
    loading = true;
    error = null;
    try {
      comparison = await call<RunComparison>(
        `/runs/${encodeURIComponent(runId)}/compare?baseline=${encodeURIComponent(id)}`,
      );
    } catch (failure) {
      comparison = null;
      error = errorText(failure);
    } finally {
      loading = false;
    }
  }

  async function previous(): Promise<void> {
    loading = true;
    error = null;
    try {
      const rows = await call<RunSummary[]>("/runs?status=succeeded&limit=20");
      const index = rows.findIndex((row) => row.run_id === runId);
      const previous = index >= 0 ? rows[index + 1] : undefined;
      if (previous === undefined) {
        error = "No previous succeeded run is available.";
        return;
      }
      baseline = previous.run_id;
      await compare();
    } catch (failure) {
      error = errorText(failure);
    } finally {
      loading = false;
    }
  }

  function number(value: unknown): string {
    if (value === null || value === undefined) {
      return "—";
    }
    if (typeof value === "number") {
      return Number.isInteger(value) ? formatInteger(value) : formatDecimal(value);
    }
    return String(value);
  }

  /** Format one comparison value through the published metric's own contract. */
  function metric(name: string, value: unknown): string {
    const field = VIEWS.RunMetrics.fields.find((item) => item.name === name);
    return field === undefined ? number(value) : formatField(field, value);
  }

  /** Whether the candidate improved on the baseline for this metric. */
  function outcome(direction: string, delta: unknown): string {
    if (typeof delta !== "number" || Number.isNaN(delta)) return "—";
    if (delta === 0) return "unchanged";
    const better = direction === "lower" ? delta < 0 : direction === "higher" ? delta > 0 : null;
    if (better === null) return "changed";
    return better ? "better" : "worse";
  }
</script>

<section class="stack" data-testid="run-compare">
  <div class="row">
    <h3>Run comparison</h3>
    <span class="badge">candidate vs baseline</span>
  </div>
  <form class="row" onsubmit={(event) => { event.preventDefault(); void compare(); }}>
    <label class="row">
      <span class="muted small">Baseline run id</span>
      <input
        bind:value={baseline}
        placeholder="sha256:…"
        aria-label="Baseline run id"
        data-testid="run-compare-baseline"
        class="mono"
        spellcheck="false"
      />
    </label>
    <button type="submit" disabled={loading} data-testid="run-compare-submit">
      {loading ? "Comparing…" : "Compare"}
    </button>
    <button type="button" disabled={loading} data-testid="run-compare-previous" onclick={() => void previous()}>
      Compare to previous
    </button>
  </form>

  {#if error}
    <div class="notice error" role="alert" data-testid="run-compare-error">{error}</div>
  {:else if comparison}
    {#if !comparison.available}
      <div class="notice" role="status" data-testid="run-compare-note">
        {comparison.note ?? "The comparison is unavailable."}
      </div>
    {:else}
      <div class="table-scroll">
        <table data-testid="run-compare-table">
          <thead>
            <tr><th>Metric</th><th>Candidate</th><th>Baseline</th><th>Delta</th><th>Outcome</th></tr>
          </thead>
          <tbody>
            {#each comparison.rows as row (row.metric)}
              <tr>
                <td>{row.metric}</td>
                <td class="mono" data-field={`rows.${row.metric}.candidate`}>{metric(row.metric, row.candidate)}</td>
                <td class="mono">{metric(row.metric, row.baseline)}</td>
                <td class="mono">{metric(row.metric, row.delta)}</td>
                <td><span class="badge {outcome(row.direction, row.delta) === "better" ? "ok" : outcome(row.direction, row.delta) === "worse" ? "error" : ""}">{outcome(row.direction, row.delta)}</span> <span class="muted small">{row.direction}</span></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
    <RawJson value={comparison} label="Raw run comparison" testId="run-compare-raw" />
  {/if}
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }
  h3 { margin: 0; }
</style>
