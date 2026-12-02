<script lang="ts">
  import { actionState } from "./actions";
  import { VIEWS } from "./generated/contract";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { runCheck, simulationRun } from "./simulationRun.svelte";

  let { simId }: { simId: string } = $props();

  const view = $derived(simulationRun());
  const canCheck = $derived(actionState(view.run, "check") === "enabled");

  const labels: Labels = {
    inputs_digest: "Inputs digest",
    event: "Event",
    event_code: "Event code",
    from: "From",
    to: "To",
    cost_bps: "Cost (bps)",
    control_mode: "Control mode",
    events: "Filtered events",
    mean_net: "Mean net (R)",
    hit_rate: "Hit rate",
    control: "Control events",
    control_mean_net: "Control mean (R)",
    control_hit_rate: "Control hit rate",
    positive_half_years: "Positive half-years",
    passed: "Passed",
    failures: "Failures",
    verdict: "Verdict",
    thresholds: "Thresholds",
    "thresholds.min_events": "Minimum events",
    "thresholds.min_positive_half_years": "Minimum positive half-years",
    sides: "Sides",
    "sides.side": "Side",
    "sides.filter": "Filter",
    "sides.filtered": "Filtered",
    "sides.control": "Control",
    "sides.underpowered": "Underpowered",
    "sides.verdict": "Verdict",
    side: "Side",
    filter: "Filter",
    filtered: "Filtered",
    "filtered.n": "Filtered events",
    "filtered.mean_net": "Filtered mean (R)",
    "filtered.hit_rate": "Filtered hit rate",
    "filtered.positive_half_years": "Filtered positive half-years",
    "control.n": "Control events",
    "control.mean_net": "Control mean (R)",
    "control.hit_rate": "Control hit rate",
    "control.positive_half_years": "Control positive half-years",
    underpowered: "Underpowered",
  };

  // The top-level `control` field is a count; the side view's `control` is a
  // nested stats object, so the side detail overrides that one label.
  const sideLabels: Labels = { ...labels, control: "Control" };

  function percent(value: unknown): string {
    return typeof value === "number" ? `${(value * 100).toFixed(2)}%` : "none";
  }

  function decimal(value: unknown): string {
    return typeof value === "number" ? value.toFixed(4) : "none";
  }

  const formatters: Formatters = {
    mean_net: decimal,
    hit_rate: percent,
    control_mean_net: decimal,
    control_hit_rate: percent,
    "sides.filtered.mean_net": decimal,
    "sides.filtered.hit_rate": percent,
    "sides.control.mean_net": decimal,
    "sides.control.hit_rate": percent,
    "sides.filter": (value) => JSON.stringify(value),
    "filtered.mean_net": decimal,
    "filtered.hit_rate": percent,
    "control.mean_net": decimal,
    "control.hit_rate": percent,
    filter: (value) => JSON.stringify(value),
  };

  function verdictBadge(verdict: string): string {
    switch (verdict) {
      case "survives":
        return "ok";
      case "underpowered":
        return "warn";
      default:
        return "error";
    }
  }
</script>

<section class="check" data-testid="sim-check">
  <div class="row">
    <h3>Check</h3>
    <button
      onclick={() => void runCheck(simId)}
      disabled={view.checkBusy || !canCheck}
      data-action="check"
      data-allowed={canCheck}
      data-testid="sim-check-run"
    >
      {view.checkBusy ? "Checking…" : "Run check"}
    </button>
    <span class="muted small">
      The check is available before and after a decision; a decided run reads
      the stored verdict.
    </span>
  </div>

  {#if view.checkError}
    <div class="notice error" role="alert" data-testid="sim-check-error">
      {view.checkError}
    </div>
  {:else if view.checkBusy}
    <div class="notice" data-testid="sim-check-busy">Running the check…</div>
  {:else if view.checkResult}
    <div data-testid="sim-check-stored">
      <div class="row verdict" data-testid="sim-check-verdict-row">
        <span
          class="badge {verdictBadge(view.checkResult.verdict)}"
          data-testid="sim-check-verdict"
        >
          {view.checkResult.verdict}
        </span>
        <span
          class="muted small"
          data-testid="sim-check-passed"
        >
          passed: {view.checkResult.passed ? "true" : "false"}
        </span>
      </div>

      <div data-testid="sim-check-table">
        <RecordDetail
          view={VIEWS.SimulationCheck}
          value={view.checkResult}
          labels={labels}
          formatters={formatters}
        />
      </div>

      <div data-testid="sim-check-sides">
        {#if (view.checkResult.sides ?? []).length === 0}
          <p class="muted small">No side verdicts.</p>
        {:else}
          {#each view.checkResult.sides ?? [] as side (side.side)}
            <div class="side" data-testid={`sim-check-side-${side.side}`}>
              <div class="row">
                <strong>{side.side}</strong>
                <span class="badge {verdictBadge(side.verdict)}" data-testid={`sim-check-side-verdict-${side.side}`}>
                  {side.verdict}
                </span>
              </div>
              <RecordDetail
                view={VIEWS.CheckSide}
                value={side}
                labels={sideLabels}
                formatters={formatters}
              />
            </div>
          {/each}
        {/if}
      </div>

      {#if view.checkResult.failures.length > 0}
        <ul data-testid="sim-check-failures">
          {#each view.checkResult.failures as failure (failure)}
            <li>{failure}</li>
          {/each}
        </ul>
      {/if}

      <RawJson value={view.checkResult} label="Raw check" testId="sim-check-raw" />
    </div>
  {:else}
    <div class="notice" data-testid="sim-check-empty">
      No check yet. The check runs on a later, unmarked window.
    </div>
  {/if}
</section>

<style>
  .check {
    border-top: 1px solid var(--line);
    padding-top: 0.8rem;
  }

  .verdict {
    align-items: center;
  }

  .side {
    border: 1px solid var(--line);
    border-radius: 10px;
    padding: 0.5rem 0.65rem;
    margin-top: 0.5rem;
  }
</style>
