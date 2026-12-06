<script lang="ts">
  /**
   * The read-only preflight report.
   *
   * The server returns one check per rule. The table names the human field to
   * fix beside the machine check id, so a failed check is actionable rather
   * than a wall of codes. Nothing here writes a record or allocates an id.
   */
  import {
    formatBps,
    formatEpochSeconds,
    formatInteger,
    formatPercent,
  } from "./format";
  import type { CoverageReport } from "./types";
  import type { ResearchValidation } from "./research";

  let {
    validation,
    validationCurrent,
    preflightError,
    coverage,
    holdout,
    holdoutConfirmed,
    formError,
    onFix,
  }: {
    validation: ResearchValidation | null;
    validationCurrent: boolean;
    preflightError: string | null;
    coverage: CoverageReport | null;
    holdout: boolean;
    holdoutConfirmed: boolean;
    formError: string | null;
    onFix: () => void;
  } = $props();

  const failing = $derived(
    validation === null ? [] : validation.checks.filter((check) => !check.passed),
  );
  const current = $derived(validation !== null && validationCurrent);

  const CHECK_NAMES: Readonly<Record<string, string>> = {
    config: "Configuration",
    coupled: "Coupled pipeline",
    partition: "Partition window",
    manifest: "Manifest",
  };

  const CHECK_FIELDS: Readonly<Record<string, string>> = {
    config: "Config id and Data version",
    coupled: "Config id",
    partition: "Partition and Tier",
    manifest: "Criteria id, Code commit, and Hypothesis",
  };

  function checkName(id: string): string {
    return CHECK_NAMES[id] ?? id.replace(/[-_]/g, " ");
  }

  function checkField(id: string): string {
    return CHECK_FIELDS[id] ?? id.replace(/[-_]/g, " ");
  }

  function window(first: number | null, last: number | null): string {
    if (first === null && last === null) {
      return "—";
    }
    return `${formatEpochSeconds(first)} .. ${formatEpochSeconds(last)}`;
  }

  function dateWindow(first: string | null, last: string | null): string {
    return `${first ?? "—"} .. ${last ?? "—"}`;
  }
</script>

<div class="preflight">
  <div class="row">
    <div>
      <h4>Preflight</h4>
      <p class="muted small">
        A read-only dry-run: no id is allocated, no record is written, and no
        dataset reference is registered.
      </p>
    </div>
    <span class="spacer"></span>
    {#if validation}
      <span class="badge {validation.valid && current ? "ok" : "error"}">
        {validation.valid && current ? "ready" : "blocked"}
      </span>
    {/if}
  </div>

  {#if preflightError}
    <div class="notice error" role="alert">
      <p>{preflightError}</p>
      <button type="button" class="ghost" onclick={onFix}>Fix in pre-register</button>
    </div>
  {/if}
  {#if formError}
    <p class="notice error" role="alert">{formError}</p>
  {/if}

  {#if validation === null}
    {#if preflightError === null}
      <p class="muted small">
        Run the preflight to see every rule. It validates the same manifest,
        config, partition, and green criteria that create will use.
      </p>
    {/if}
  {:else}
    {#if !current}
      <p class="notice warn" role="status">
        Inputs changed since this preflight; validate again.
      </p>
    {/if}

    <dl class="facts">
      <div><dt>Tier</dt><dd>{validation.tier}</dd></div>
      <div><dt>Partition</dt><dd>{validation.partition}</dd></div>
      <div><dt>Holdout access</dt><dd>{validation.holdout_access}</dd></div>
      <div><dt>Config window</dt><dd class="mono">{dateWindow(validation.config_from, validation.config_to)}</dd></div>
      <div><dt>Dataset window</dt><dd class="mono">{window(validation.dataset_first_bar, validation.dataset_last_bar)}</dd></div>
      <div><dt>Fee rate</dt><dd class="mono">{formatPercent(validation.fee_rate)}</dd></div>
      <div><dt>Slippage</dt><dd class="mono">{formatBps(validation.slippage_bps)}</dd></div>
    </dl>

    {#if failing.length > 0}
      <div class="notice error fix" role="alert">
        <strong>Fix before pre-registering:</strong>
        <ul>
          {#each failing as check (check.id)}
            <li>
              <span>{checkField(check.id)}</span>
              {#if check.message}<span class="muted small"> — {check.message}</span>{/if}
            </li>
          {/each}
        </ul>
        <button type="button" class="ghost" onclick={onFix}>Fix in pre-register</button>
      </div>
    {/if}

    <div class="table-scroll">
      <table data-testid="research-preflight-checks">
        <thead>
          <tr><th>Check</th><th>Result</th><th>Detail</th><th>Field to fix</th></tr>
        </thead>
        <tbody>
          {#each validation.checks as check (check.id)}
            <tr>
              <td>
                <span>{checkName(check.id)}</span>
                <span class="visually-hidden" aria-hidden="true"> {check.id}</span>
              </td>
              <td>
                <span class="badge {check.passed ? "ok" : "error"}">
                  {check.passed ? "pass" : "fail"}
                </span>
              </td>
              <td>{check.message ?? "—"}</td>
              <td>{check.passed ? "—" : checkField(check.id)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

    {#if validation.valid && current}
      <p class="notice ok" role="status">Every preflight check passed.</p>
    {/if}

    {#if coverage}
      <h4>Coverage</h4>
      {#if coverage.holdout_covered}
        <p class="notice warn" role="status">
          This dataset overlaps the portfolio holdout (2025).
        </p>
      {/if}
      {#if coverage.excluded_2023}
        <p class="notice warn" role="status">
          This dataset overlaps the excluded 2023 window.
        </p>
      {/if}
      <div class="table-scroll">
        <table data-testid="research-coverage">
          <thead>
            <tr><th>Timeframe</th><th>Bars</th><th>Coverage</th><th>Gaps</th></tr>
          </thead>
          <tbody>
            {#each coverage.timeframes as frame (frame.timeframe)}
              <tr>
                <td>{frame.timeframe}</td>
                <td class="mono">{formatInteger(frame.bars)}</td>
                <td class="mono">{formatPercent(frame.coverage_share)}</td>
                <td class="mono">{formatInteger(frame.gaps)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}

  {#if holdout && !holdoutConfirmed}
    <p class="notice warn" role="status">
      This partition opens the one-shot 2025 portfolio holdout. Confirm the
      one-shot portfolio holdout in the pre-register step before validating.
    </p>
  {/if}
</div>

<style>
  .preflight {
    display: grid;
    gap: var(--space-2);
    border-top: 1px solid var(--line);
    padding-top: var(--space-3);
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    gap: var(--space-2);
    margin: 0;
  }

  .facts > div {
    display: grid;
    gap: 2px;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: var(--space-2);
  }

  dt {
    color: var(--muted);
    font-size: var(--text-xs);
  }

  dd {
    margin: 0;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  .fix ul {
    margin: var(--space-1) 0;
    padding-left: var(--space-4);
  }

  .fix li {
    margin-bottom: var(--space-1);
  }
</style>
