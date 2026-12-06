<script lang="ts">
  import { call, errorText } from "./api";
  import { VIEWS } from "./generated/contract";
  import { formatDecimal, formatField, formatInteger } from "./format";
  import RawJson from "./RawJson.svelte";
  import type { RunEquity } from "./types";

  let { runId }: { runId: string } = $props();

  let report = $state<RunEquity | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let loadedId: string | null = null;

  $effect(() => {
    if (runId === loadedId) {
      return;
    }
    loadedId = runId;
    report = null;
    error = null;
    loading = true;
    void (async () => {
      try {
        const value = await call<RunEquity>(`/runs/${encodeURIComponent(runId)}/equity`);
        if (loadedId === runId) {
          report = value;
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
  });

  function number(value: unknown): string {
    if (value === null || value === undefined) {
      return "—";
    }
    if (typeof value === "number") {
      return Number.isInteger(value) ? formatInteger(value) : formatDecimal(value);
    }
    return String(value);
  }

  function cell(name: string, value: unknown): string {
    const field = VIEWS.RunEquityPoint.fields.find((item) => item.name === name);
    return field === undefined ? number(value) : formatField(field, value);
  }
</script>

<section class="stack" data-testid="run-equity">
  <div class="row">
    <h3>Equity and drawdown</h3>
    {#if report}
      <span class="badge {report.available ? "ok" : "warn"}">
        {report.available ? `${report.points.length} points` : "unavailable"}
      </span>
    {/if}
  </div>

  {#if error}
    <div class="notice error" role="alert" data-testid="run-equity-error">{error}</div>
  {:else if loading && report === null}
    <div class="notice">Loading the published equity…</div>
  {:else if report}
    {#if !report.available}
      <div class="notice" role="status" data-testid="run-equity-note">
        {report.note ?? "This run publishes no equity points."}
      </div>
    {:else if report.points.length === 0}
      <div class="notice">No equity points were published.</div>
    {:else}
      <div class="table-scroll">
        <table data-testid="run-equity-table">
          <thead>
            <tr><th>Date</th><th>Cash</th><th>Position</th><th>Equity</th><th>Peak</th><th>Drawdown</th></tr>
          </thead>
          <tbody>
            {#each report.points as point, index (point.date + index)}
              <tr>
                <td class="mono" data-field={`points.${index}.date`}>{point.date}</td>
                <td class="mono">{cell("cash", point.cash)}</td>
                <td class="mono">{cell("position_value", point.position_value)}</td>
                <td class="mono">{cell("equity", point.equity)}</td>
                <td class="mono">{cell("peak_equity", point.peak_equity)}</td>
                <td class="mono">{cell("drawdown", point.drawdown)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
    <RawJson value={report} label="Raw run equity" testId="run-equity-raw" />
  {/if}
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }
  h3 { margin: 0; }
</style>
