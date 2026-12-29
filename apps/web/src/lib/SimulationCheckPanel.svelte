<script lang="ts">
  /**
   * The simulation check.
   *
   * The service publishes a three-word verdict and the threshold table. The
   * browser renders both, names the check window, and explains every verdict
   * word. It never prints a bare boolean as the verdict.
   */
  import { actionState } from "./actions";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import { formatPercent } from "./format";
  import { VIEWS } from "./generated/contract";
  import RecordDetail from "./RecordDetail.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { checkFailureText } from "./simulation";
  import type { SimulationVerdict } from "./simulation";
  import { runCheck, simulationRun } from "./simulationRun.svelte";

  let { simId }: { simId: string } = $props();

  const view = $derived(simulationRun());
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const canCheck = $derived(
    actionState(view.run, "check") === "enabled" && mutable,
  );

  interface VerdictMeaning {
    verdict: SimulationVerdict;
    meaning: string;
    thresholdText: string;
  }

  const VERDICTS: readonly VerdictMeaning[] = [
    {
      verdict: "survives",
      meaning:
        "The measured edge cleared every pre-registered threshold on this check window. That is a candidate for a separate validation, not evidence.",
      thresholdText: "All pre-registered thresholds met.",
    },
    {
      verdict: "no_pattern",
      meaning:
        "The measured edge did not clear one or more pre-registered thresholds. The premise is not supported on this check window.",
      thresholdText: "One or more pre-registered thresholds not met.",
    },
    {
      verdict: "underpowered",
      meaning:
        "Too few events or too small a control set to judge. This is neither a pass nor a failure; it asks for more events before a claim.",
      thresholdText: "Thresholds not judged: the sample is underpowered.",
    },
  ];

  const labels: Labels = {
    inputs_digest: "Inputs digest",
    event: "Event",
    event_code: "Event code",
    from: "From",
    to: "To",
    cost_bps: "Cost (bps)",
    control_mode: "Control mode",
    events: "Filtered events",
    mean_net: "Mean net",
    hit_rate: "Hit rate",
    control: "Control events",
    control_mean_net: "Control mean",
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
    "filtered.mean_net": "Filtered mean",
    "filtered.hit_rate": "Filtered hit rate",
    "filtered.positive_half_years": "Filtered positive half-years",
    "control.n": "Control events",
    "control.mean_net": "Control mean",
    "control.hit_rate": "Control hit rate",
    "control.positive_half_years": "Control positive half-years",
    underpowered: "Underpowered",
  };

  // The top-level `control` field is a count; the side view's `control` is a
  // nested stats object, so the side detail overrides that one label.
  const sideLabels: Labels = { ...labels, control: "Control" };

  const formatters: Formatters = {
    mean_net: formatPercent,
    hit_rate: formatPercent,
    control_mean_net: formatPercent,
    control_hit_rate: formatPercent,
    passed: (value) => (value ? "Thresholds met." : "Thresholds not met."),
    underpowered: (value) => (value ? "Underpowered" : "Powered"),
    "sides.filtered.mean_net": formatPercent,
    "sides.filtered.hit_rate": formatPercent,
    "sides.control.mean_net": formatPercent,
    "sides.control.hit_rate": formatPercent,
    "sides.filter": (value) => JSON.stringify(value),
    "filtered.mean_net": formatPercent,
    "filtered.hit_rate": formatPercent,
    "control.mean_net": formatPercent,
    "control.hit_rate": formatPercent,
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

  function meaningOf(verdict: string): VerdictMeaning {
    return (
      VERDICTS.find((item) => item.verdict === verdict) ?? {
        verdict: "no_pattern",
        meaning: "The service returned a verdict word outside the declared vocabulary.",
        thresholdText: "Thresholds not interpreted.",
      }
    );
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
      <div class="verdict-card" data-testid="sim-check-verdict-card">
        <div class="row" data-testid="sim-check-verdict-row">
          <span
            class="badge {verdictBadge(view.checkResult.verdict)}"
            data-testid="sim-check-verdict"
          >
            {view.checkResult.verdict}
          </span>
          <span class="muted small" data-testid="sim-check-window">
            Check window {view.checkResult.from} → {view.checkResult.to} UTC
          </span>
        </div>
        <p data-testid="sim-check-verdict-meaning">
          {meaningOf(view.checkResult.verdict).meaning}
        </p>
        <p class="muted small" data-testid="sim-check-passed">
          {meaningOf(view.checkResult.verdict).thresholdText}
        </p>
        <p class="muted small">
          The event is {view.checkResult.event} over {view.checkResult.events}
          filtered events at {view.checkResult.cost_bps} bps round-trip cost.
        </p>
      </div>

      <div class="verdict-legend" data-testid="sim-check-verdict-legend">
        <span class="muted small">Verdict legend</span>
        {#each VERDICTS as item (item.verdict)}
          <div
            class="legend-row"
            class:current={view.checkResult.verdict === item.verdict}
            aria-current={view.checkResult.verdict === item.verdict ? "page" : undefined}
            data-testid={`sim-check-verdict-legend-${item.verdict}`}
          >
            <span class="badge {verdictBadge(item.verdict)}">{item.verdict}</span>
            <span class="muted small">{item.meaning}</span>
          </div>
        {/each}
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
          {#each view.checkResult.failures as failure (`${failure.code}:${failure.side ?? ""}`)}
            <li>{checkFailureText(failure, view.checkResult.thresholds)}</li>
          {/each}
        </ul>
      {/if}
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
    display: grid;
    gap: 0.6rem;
  }

  .verdict-card {
    border: 1px solid var(--line);
    border-left: 4px solid var(--accent-2);
    border-radius: var(--radius-2);
    background: var(--panel);
    padding: 0.6rem 0.75rem;
    display: grid;
    gap: 0.35rem;
  }

  .verdict-card p {
    margin: 0;
  }

  .verdict-legend {
    display: grid;
    gap: 0.35rem;
  }

  .legend-row {
    display: flex;
    gap: 0.5rem;
    align-items: baseline;
    padding: 0.2rem 0.35rem;
    border-radius: var(--radius-2);
  }

  .legend-row.current {
    background: var(--surface-raised);
    outline: 1px solid var(--line-strong);
  }

  .side {
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.5rem 0.65rem;
    margin-top: 0.5rem;
  }
</style>
