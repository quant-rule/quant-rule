<script lang="ts">
  import { call, errorText } from "./api";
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
    return typeof value === "number" ? value.toFixed(6) : String(value);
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
            <tr><th>Metric</th><th>Candidate</th><th>Baseline</th><th>Delta</th><th>Direction</th></tr>
          </thead>
          <tbody>
            {#each comparison.rows as row (row.metric)}
              <tr>
                <td>{row.metric}</td>
                <td class="mono" data-field={`rows.${row.metric}.candidate`}>{number(row.candidate)}</td>
                <td class="mono">{number(row.baseline)}</td>
                <td class="mono">{number(row.delta)}</td>
                <td>{row.direction}</td>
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
  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; padding: 0.35rem 0.5rem; border-bottom: 1px solid var(--line); vertical-align: top; }
  th { color: var(--muted); font-weight: 500; white-space: nowrap; }
</style>
