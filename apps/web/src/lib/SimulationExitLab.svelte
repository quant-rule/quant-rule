<script lang="ts">
  /**
   * The exit lab.
   *
   * The lab compares five fixed exit rules over the human's entry marks and
   * repeats the comparison over the run's recorded check event. The numbers are the
   * server's descriptive statistics; the screen formats them and never
   * recomputes a return, a hit rate, or a captured share.
   */
  import { errorText } from "./api";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import { formatDecimal, formatInteger, formatPercent, formatTimestamp } from "./format";
  import {
    runExitLab,
    type ExitLab,
    type ExitLabConfig,
    type ExitLabRow,
  } from "./simulation";

  let { simId }: { simId: string } = $props();
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));

  const DEFAULTS: ExitLabConfig = {
    horizon_bars: 60,
    target_atr: 2,
    stop_atr: 1,
    partial_atr: 1,
    cost_bps: 6,
  };

  let config = $state<ExitLabConfig>({ ...DEFAULTS });
  let lab = $state<ExitLab | null>(null);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let advanced = $state(false);

  async function run(): Promise<void> {
    if (!mutable) {
      return;
    }
    loading = true;
    error = null;
    try {
      lab = await runExitLab(simId, config);
    } catch (failure) {
      lab = null;
      error = errorText(failure);
    } finally {
      loading = false;
    }
  }

  interface LabTable {
    name: string;
    key: "label" | "check";
    empty: string;
    rows: ExitLabRow[];
  }

  function tables(result: ExitLab): LabTable[] {
    return [
      {
        name: "Label",
        key: "label",
        empty: "No human entry mark falls in this run. Mark at least one entry.",
        rows: result.label_table,
      },
      {
        name: "Check",
        key: "check",
        empty: "The run has no check event in its recorded check window.",
        rows: result.check_table,
      },
    ];
  }

  function count(table: readonly ExitLabRow[]): string {
    return `${table.length} ${table.length === 1 ? "row" : "rows"}`;
  }
</script>

<section class="stack" data-testid="simulation-exit-lab">
  <div class="row">
    <h3>Exit lab</h3>
    <span class="badge">descriptive · not evidence</span>
    <span class="spacer"></span>
    <button type="button" data-testid="simulation-exit-lab-run" disabled={loading || !mutable} onclick={() => void run()}>
      {loading ? "Comparing…" : "Run exit lab"}
    </button>
  </div>

  <p class="muted small">
    The label set is your entry marks; the check set is the run's recorded check
    event. Five fixed rules are compared over the same entries: a fixed 2R
    bracket, an EMA20 trail, a swing trail, a time exit, and a partial 1R. A
    positive exit on a negative entry set is not an edge.
  </p>

  <div class="row end">
    <label class="row tight">
      <span class="muted xs">Horizon (bars)</span>
      <input
        type="number"
        min="1"
        max="10000"
        bind:value={config.horizon_bars}
        aria-label="Exit lab horizon bars"
        data-field="horizon_bars"
        data-value={JSON.stringify(config.horizon_bars)}
      />
    </label>
    <label class="row tight">
      <span class="muted xs">Cost (bps)</span>
      <input
        type="number"
        min="0"
        step="0.1"
        bind:value={config.cost_bps}
        aria-label="Exit lab cost basis points"
        data-field="cost_bps"
        data-value={JSON.stringify(config.cost_bps)}
      />
    </label>
    <button type="button" class="ghost xs" aria-expanded={advanced} onclick={() => (advanced = !advanced)}>
      {advanced ? "Hide bracket" : "Bracket settings"}
    </button>
  </div>

  {#if advanced}
    <div class="row end">
      <label class="row tight">
        <span class="muted xs">Target (ATR)</span>
        <input
          type="number"
          min="0.0001"
          step="0.1"
          bind:value={config.target_atr}
          aria-label="Exit lab target ATR"
          data-field="target_atr"
          data-value={JSON.stringify(config.target_atr)}
        />
      </label>
      <label class="row tight">
        <span class="muted xs">Stop (ATR)</span>
        <input
          type="number"
          min="0.0001"
          step="0.1"
          bind:value={config.stop_atr}
          aria-label="Exit lab stop ATR"
          data-field="stop_atr"
          data-value={JSON.stringify(config.stop_atr)}
        />
      </label>
      <label class="row tight">
        <span class="muted xs">Partial (ATR)</span>
        <input
          type="number"
          min="0.0001"
          step="0.1"
          bind:value={config.partial_atr}
          aria-label="Exit lab partial ATR"
          data-field="partial_atr"
          data-value={JSON.stringify(config.partial_atr)}
        />
      </label>
    </div>
  {/if}

  {#if error}
    <div class="notice error" role="alert" data-testid="simulation-exit-lab-error">{error}</div>
  {/if}

  {#if lab}
    <div class="meta" data-testid="simulation-exit-lab-meta">
      <span>Label window {formatTimestamp(lab.label_window.from)} … {formatTimestamp(lab.label_window.to)}</span>
      <span>Check window {formatTimestamp(lab.check_window.from)} … {formatTimestamp(lab.check_window.to)}</span>
      <span>{formatInteger(lab.horizon_bars)} bars · {formatDecimal(lab.cost_bps)} bps</span>
      <span>label {formatInteger(lab.label_entries)} entries · check {formatInteger(lab.check_entries)} entries</span>
    </div>

    {#each tables(lab) as table (table.key)}
      <h4>{table.name} set · {count(table.rows)}</h4>
      {#if table.rows.length === 0}
        <p class="muted small">{table.empty}</p>
      {:else}
        <div class="table-scroll">
          <table data-testid={`simulation-exit-lab-${table.key}`}>
            <thead>
              <tr>
                <th>Side</th>
                <th>Rule</th>
                <th class="num">Entries</th>
                <th class="num">Mean return</th>
                <th class="num">Hit rate</th>
                <th class="num">Mean captured</th>
              </tr>
            </thead>
            <tbody>
              {#each table.rows as row (`${row.set}-${row.side}-${row.rule}`)}
                <tr>
                  <td>{row.side}</td>
                  <td>{row.rule}</td>
                  <td class="num">{formatInteger(row.n)}</td>
                  <td class="num">{formatPercent(row.mean_return)}</td>
                  <td class="num">{formatPercent(row.hit_rate)}</td>
                  <td class="num">
                    {row.mean_captured === null ? "—" : formatDecimal(row.mean_captured)}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    {/each}

    <p class="muted xs">{lab.claim}</p>
  {/if}
</section>

<style>
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-4);
    color: var(--muted);
    font-size: var(--text-sm);
  }
</style>
