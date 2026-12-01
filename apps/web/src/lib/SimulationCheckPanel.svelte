<script lang="ts">
  import { runCheck, simulationRun } from "./simulationRun.svelte";

  let { simId }: { simId: string } = $props();

  const view = $derived(simulationRun());
  const FAILURE_TEXT: Readonly<Record<string, string>> = {
    too_few_events: "too few filtered events",
    mean_not_positive: "the filtered mean is not positive",
    hit_rate_low: "the filtered hit rate is too low",
    control_mean_not_beaten: "the control mean is not beaten",
    control_hit_rate_not_beaten: "the control hit rate is not beaten",
    unstable: "the direction does not hold across sub-periods",
  };

  function percent(value: number | null): string {
    return value == null ? "none" : `${(value * 100).toFixed(2)}%`;
  }

  function decimal(value: number | null): string {
    return value == null ? "none" : value.toFixed(4);
  }

  function filterText(filter: Record<string, unknown> | undefined): string {
    return filter == null || Object.keys(filter).length === 0
      ? "none"
      : JSON.stringify(filter);
  }

  function failureText(code: string): string {
    return FAILURE_TEXT[code] ?? code;
  }

  /**
   * An underpowered check is a warning, not a failure: the server has not yet
   * collected enough events to judge the pattern. Only `no_pattern` is red.
   */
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
      disabled={view.checkBusy}
      data-testid="sim-check-run"
    >
      {view.checkBusy ? "Checking…" : "Run check"}
    </button>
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
          data-field="verdict"
          data-value={JSON.stringify(view.checkResult.verdict)}
        >
          {view.checkResult.verdict}
        </span>
        <span
          class="muted small"
          data-testid="sim-check-passed"
          data-field="passed"
          data-value={JSON.stringify(view.checkResult.passed)}
        >
          passed: {view.checkResult.passed ? "true" : "false"}
        </span>
      </div>
    </div>
    <table data-testid="sim-check-table">
      <tbody>
        <tr><th>Event</th><td>{view.checkResult.event} ({view.checkResult.event_code})</td></tr>
        <tr><th>Window</th><td>{view.checkResult.from} → {view.checkResult.to}</td></tr>
        <tr><th>Cost (bps)</th><td>{view.checkResult.cost_bps}</td></tr>
        <tr><th>Control mode</th><td>{view.checkResult.control_mode}</td></tr>
        <tr><th>Filtered events</th><td>{view.checkResult.events}</td></tr>
        <tr><th>Mean net (R)</th><td>{decimal(view.checkResult.mean_net)}</td></tr>
        <tr><th>Hit rate</th><td>{percent(view.checkResult.hit_rate)}</td></tr>
        <tr><th>Control events</th><td>{view.checkResult.control}</td></tr>
        <tr>
          <th>Control mean (R)</th>
          <td>{decimal(view.checkResult.control_mean_net)}</td>
        </tr>
        <tr>
          <th>Control hit rate</th>
          <td>{percent(view.checkResult.control_hit_rate)}</td>
        </tr>
        <tr>
          <th>Positive half-years</th>
          <td>{view.checkResult.positive_half_years ?? "none"}</td>
        </tr>
      </tbody>
    </table>
    {#if view.checkResult.sides?.length}
      <table data-testid="sim-check-sides">
        <thead>
          <tr><th>Side</th><th>Verdict</th><th>Filter</th></tr>
        </thead>
        <tbody>
          {#each view.checkResult.sides as side (side.side)}
            <tr>
              <td>{side.side}</td>
              <td>{side.verdict}</td>
              <td class="mono">{filterText(side.filter)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    {#if view.checkResult.failures.length > 0}
      <ul
        data-testid="sim-check-failures"
        data-field="failures"
        data-value={JSON.stringify(view.checkResult.failures)}
      >
        {#each view.checkResult.failures as failure (failure)}
          <li>{failureText(failure)}</li>
        {/each}
      </ul>
    {/if}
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
</style>
