<script lang="ts">
  import { call, errorText } from "./api";
  import { formatDecimal, formatField, formatInteger } from "./format";
  import { VIEWS } from "./generated/contract";
  import { navigate } from "./router.svelte";
  import RawJson from "./RawJson.svelte";
  import type { RunComparison, RunSummary } from "./types";

  let { runId }: { runId: string } = $props();

  let baseline = $state("");
  let comparison = $state<RunComparison | null>(null);
  let loading = $state(false);
  let error = $state<string | null>(null);

  const UNIT_BY_METRIC: Record<string, string> = {
    max_drawdown_duration_bars: "bars",
    average_hold_bars: "bars",
    trades: "count",
    wins: "count",
    losses: "count",
    profit_factor: "ratio",
    halted: "flag",
  };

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

  function field(name: string) {
    return VIEWS.RunMetrics.fields.find((item) => item.name === name);
  }

  /** Format one comparison value through the published metric's own contract. */
  function metric(name: string, value: unknown): string {
    const spec = field(name);
    return spec === undefined ? number(value) : formatField(spec, value);
  }

  /** The unit a published metric is measured in. */
  function unit(name: string): string {
    const named = UNIT_BY_METRIC[name];
    if (named !== undefined) {
      return named;
    }
    const spec = field(name);
    if (spec === undefined) {
      return "number";
    }
    switch (spec.format) {
      case "percent":
        return "percent";
      case "currency":
        return "currency";
      case "bps":
        return "basis points";
      case "r":
        return "R";
      case "duration":
        return "duration";
      default:
        break;
    }
    if (spec.type === "integer") {
      return "count";
    }
    return "ratio";
  }

  /** A delta uses the same published unit as the metric it compares. */
  function delta(name: string, value: unknown): string {
    return metric(name, value);
  }

  /** Whether the candidate improved on the baseline for this metric. */
  function outcome(direction: string, value: unknown): string {
    if (typeof value !== "number" || Number.isNaN(value)) return "—";
    if (value === 0) return "unchanged";
    const better = direction === "lower" ? value < 0 : direction === "higher" ? value > 0 : null;
    if (better === null) return "changed";
    return better ? "better" : "worse";
  }

  function openCandidate(): void {
    navigate("runs", runId);
  }

  function openBaseline(): void {
    const baselineId = comparison?.baseline_run_id;
    if (baselineId !== undefined && baselineId !== "") {
      navigate("runs", baselineId);
    }
  }

  function tone(result: string): string {
    if (result === "better") return "ok";
    if (result === "worse") return "error";
    return "";
  }
</script>

<section class="stack" data-testid="run-compare">
  <div class="row">
    <h3>Run comparison</h3>
    <span class="badge">candidate vs baseline</span>
  </div>
  <div class="notice" data-testid="run-compare-context">
    <strong>Comparability:</strong> Confirm both runs share period, dataset, configuration, model and strategy before reading deltas. Missing context stays explicitly `not published`.
    <div class="row tight">
      <button type="button" class="ghost" onclick={openCandidate}>Open candidate context</button>
      {#if comparison}
        <button type="button" class="ghost" onclick={openBaseline}>Open baseline context</button>
      {/if}
    </div>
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
      <dl class="compare-identities" data-testid="run-compare-identities">
        <div><dt>Candidate run</dt><dd class="mono" data-field="candidate_run_id" data-value={JSON.stringify(comparison.candidate_run_id)}>{comparison.candidate_run_id}</dd></div>
        <div><dt>Baseline run</dt><dd class="mono" data-field="baseline_run_id" data-value={JSON.stringify(comparison.baseline_run_id)}>{comparison.baseline_run_id}</dd></div>
        <div><dt>Candidate status</dt><dd data-field="candidate_status" data-value={JSON.stringify(comparison.candidate_status)}>{comparison.candidate_status}</dd></div>
        <div><dt>Baseline status</dt><dd data-field="baseline_status" data-value={JSON.stringify(comparison.baseline_status)}>{comparison.baseline_status}</dd></div>
      </dl>
      <table data-testid="run-compare-table">
        <caption class="muted small">
          Every value is read through the published metric's own unit. Direction
          is the improvement direction; outcome applies it to the signed delta.
        </caption>
        <thead>
          <tr>
            <th scope="col">Metric</th>
            <th scope="col">Unit</th>
            <th scope="col" class="num">Candidate</th>
            <th scope="col" class="num">Baseline</th>
            <th scope="col" class="num">Delta</th>
            <th scope="col">Direction</th>
            <th scope="col">Outcome</th>
          </tr>
        </thead>
        <tbody>
          {#each comparison.rows as row (row.metric)}
            {@const result = outcome(row.direction, row.delta)}
            <tr>
              <td class="mono">{row.metric}</td>
              <td class="muted small">{unit(row.metric)}</td>
              <td class="mono num" data-field={`rows.${row.metric}.candidate`} data-value={JSON.stringify(row.candidate)}>
                {metric(row.metric, row.candidate)}
              </td>
              <td class="mono num" data-field={`rows.${row.metric}.baseline`} data-value={JSON.stringify(row.baseline)}>
                {metric(row.metric, row.baseline)}
              </td>
              <td class="mono num" data-field={`rows.${row.metric}.delta`} data-value={JSON.stringify(row.delta)}>
                {delta(row.metric, row.delta)}
              </td>
              <td>{row.direction}</td>
              <td>
                <span class="badge {tone(result)}" data-field={`rows.${row.metric}.outcome`} data-value={JSON.stringify(result)}>
                  {result}
                </span>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    <RawJson value={comparison} label="Raw run comparison" testId="run-compare-raw" />
  {/if}
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }
  h3 { margin: 0; }
  .compare-identities {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    gap: 0.4rem 1rem;
    margin: 0;
  }
  .compare-identities div { display: grid; gap: 0.1rem; }
  .compare-identities dt { color: var(--muted); font-size: var(--text-xs); }
  .compare-identities dd { margin: 0; overflow-wrap: anywhere; }
</style>
