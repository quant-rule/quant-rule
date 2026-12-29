<script lang="ts">
  /**
   * The ELPM diagnostic reporting panel.
   *
   * It renders the shared server response without recomputing allocation,
   * leverage transforms, grid lookup, coverage, or aggregation. It is
   * diagnostic only; no strategy selector exposes ELPM.
   */
  import { errorText } from "./api";
  import { connection } from "./connection.svelte";
  import { connectionUsable } from "./connection";
  import {
    ELPM_DISTRIBUTION_COVERAGE,
    ELPM_SIDES,
    ELPM_UNAVAILABLE_REASONS,
    codeLabel,
  } from "./labels.generated";
  import { fetchElpmReport, type ElpmReportView } from "./models";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";

  let dataVersion = $state("");
  let configId = $state("");
  let timeframe = $state("1h");
  let bar = $state("");
  let report = $state<ElpmReportView | null>(null);
  let error = $state<string | null>(null);
  let loading = $state(false);
  let seenScope = "";
  let generation = 0;
  const link = $derived(connection());
  const readable = $derived(connectionUsable(link.state));

  // A profile switch or a lost gateway clears the panel and drops any report
  // read that started under the previous scope.
  $effect(() => {
    const profile = profiles().active;
    const revision = scopeRevision();
    const state = connection().state;
    const key = `${profile}:${revision}:${state}`;
    if (key === seenScope) {
      return;
    }
    seenScope = key;
    generation += 1;
    dataVersion = "";
    configId = "";
    timeframe = "1h";
    bar = "";
    report = null;
    error = null;
    loading = false;
  });

  async function load(): Promise<void> {
    if (!connectionUsable(connection().state)) {
      return;
    }
    const requestedProfile = profiles().active;
    const requestedRevision = scopeRevision();
    const at = ++generation;
    const current = () =>
      at === generation &&
      requestedProfile === profiles().active &&
      requestedRevision === scopeRevision() &&
      connectionUsable(connection().state);
    const data = dataVersion.trim();
    const config = configId.trim();
    const tf = timeframe.trim();
    if (data === "" || config === "" || tf === "") {
      error = "config.invalid: enter data_version, config_id, and timeframe";
      return;
    }
    let parsedBar: number | null = null;
    if (bar.trim() !== "") {
      const value = Number(bar);
      if (!Number.isInteger(value) || value < 0) {
        error = "config.invalid: bar must be a non-negative integer";
        return;
      }
      parsedBar = value;
    }
    loading = true;
    error = null;
    try {
      const next = await fetchElpmReport(data, config, tf, parsedBar);
      if (!current()) {
        return;
      }
      report = next;
    } catch (failure) {
      if (!current()) {
        return;
      }
      report = null;
      error = errorText(failure);
    } finally {
      if (current()) {
        loading = false;
      }
    }
  }

  function coverageLabel(code: number | null): string {
    return codeLabel(ELPM_DISTRIBUTION_COVERAGE, code);
  }

  function sideLabel(code: number): string {
    return codeLabel(ELPM_SIDES, code);
  }

  function reasonLabel(code: number | null): string {
    return codeLabel(ELPM_UNAVAILABLE_REASONS, code);
  }
</script>

<section class="stack" data-testid="elpm-report">
  <div class="row">
    <h3>ELPM diagnostic report</h3>
    <span class="badge">diagnostic only</span>
  </div>
  <p class="muted small">
    Read one shared server report for a stored dataset, v5 model config, timeframe, and bar.
    No claim or baseline is accepted; ELPM is not strategy-selectable.
  </p>
  <div class="row">
    <input type="text" placeholder="data_version" bind:value={dataVersion} aria-label="Data version" />
    <input type="text" placeholder="config_id" bind:value={configId} aria-label="Config id" />
    <input type="text" placeholder="timeframe" bind:value={timeframe} aria-label="Timeframe" />
    <input type="text" placeholder="bar (optional)" bind:value={bar} aria-label="Bar index" />
    <button onclick={() => void load()} disabled={loading || !readable}>Read ELPM report</button>
  </div>
  {#if error}
    <p class="notice error" role="alert">{error}</p>
  {:else if report}
    <p class="small mono">
      {report.model_version} · {report.timeframe} · bar {report.as_of_bar_index} · timestamp {report.as_of_timestamp}
    </p>
    <p class="small">
      available: {report.available ? "yes" : "no"} · coverage: {coverageLabel(report.distribution_coverage_code)}
      · reason: {reasonLabel(report.unavailable_reason_code)} · reference close: {report.reference_close ?? "—"}
      · window: {report.window_start_bar_index ?? "—"}..{report.window_end_bar_index ?? "—"}
      · lookback: {report.lookback}
    </p>
    <p class="small mono">
      grid k={report.grid.k_min}..{report.grid.k_max} · anchor={report.grid.anchor}
      · multiplier={report.grid.multiplier} · price_scale={report.grid.price_scale}
      · mass_scale={report.grid.mass_scale} · bins={report.grid.bin_count}
      · hash={report.grid.grid_hash}
    </p>
    {#if !report.available}
      <div class="notice" data-testid="elpm-unavailable">
        No data for this bar: the report is unavailable rather than zero.
      </div>
    {:else}
      <h4>Out-of-range accounting</h4>
      <div class="table-wrap">
        <table>
          <thead><tr><th>field</th><th>mass_units</th></tr></thead>
          <tbody>
            {#each report.out_of_range as field (field.name)}
              <tr><td class="mono">{field.name}</td><td class="mono">{field.mass_units ?? "—"}</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
      <h4>In-grid distribution</h4>
      {#if report.distribution.length === 0}
        <div class="notice">No in-grid distribution rows for this bar.</div>
      {:else}
        <div class="table-wrap">
          <table>
            <thead><tr><th>side</th><th>scenario</th><th>bin</th><th>mass_units</th></tr></thead>
            <tbody>
              {#each report.distribution as row (`${row.side_code}:${row.leverage_scenario_id}:${row.price_bin_index}`)}
                <tr>
                  <td>{sideLabel(row.side_code)}</td>
                  <td>{row.leverage_scenario_id}</td>
                  <td class="mono">{row.price_bin_index}</td>
                  <td class="mono">{row.pressure_mass_units}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
      <details>
        <summary>Fixed band readings</summary>
        <div class="table-wrap">
          <table>
            <thead><tr><th>field</th><th>mass_units</th></tr></thead>
            <tbody>
              {#each report.readings as field (field.name)}
                <tr><td class="mono">{field.name}</td><td class="mono">{field.mass_units ?? "—"}</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      </details>
    {/if}
  {:else}
    <div class="notice">Enter a dataset, config, and timeframe to read an ELPM report.</div>
  {/if}
</section>
