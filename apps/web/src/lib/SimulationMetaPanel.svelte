<script lang="ts">
  /**
   * The indicator-at-marks meta panel.
   *
   * The panel is the browser view of the same evaluation the `simulation meta`
   * command prints. It is descriptive and hindsight-labeled; no row is a
   * strategy input and no numeric value is recomputed here.
   */
  import { errorText } from "./api";
  import { formatDecimal, formatPercent, formatTimestamp } from "./format";
  import {
    ATR_BUCKETS,
    EMA_STACK_STATES,
    RSI_ZONES,
    codeLabel,
  } from "./labels.generated";
  import {
    fetchMeta,
    type SimulationMeta,
    type SimulationMetaCell,
    type SimulationMetaRow,
    type SimulationMetaStats,
  } from "./simulation";

  let {
    simId,
    revision = 0,
    onJump,
  }: {
    simId: string;
    revision?: number;
    onJump?: (chart: number, bar: number) => void;
  } = $props();

  let origin = $state<"human" | "all">("human");
  let result = $state<SimulationMeta | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let request = 0;

  async function load(): Promise<void> {
    const at = (request += 1);
    loading = true;
    error = null;
    try {
      const next = await fetchMeta(simId, origin);
      if (at === request) {
        result = next;
      }
    } catch (failure) {
      if (at === request) {
        error = errorText(failure);
      }
    } finally {
      if (at === request) {
        loading = false;
      }
    }
  }

  $effect(() => {
    void simId;
    void origin;
    void revision;
    void load();
  });

  function number(value: number | null | undefined): string {
    return value === null || value === undefined || !Number.isFinite(value)
      ? "—"
      : formatDecimal(value);
  }

  function fraction(value: number | null | undefined): string {
    return value === null || value === undefined || !Number.isFinite(value)
      ? "—"
      : formatPercent(value);
  }

  function cellText(cell: SimulationMetaCell): string {
    return `${cell.side} · ${codeLabel(EMA_STACK_STATES, cell.ema_stack)} · ${codeLabel(ATR_BUCKETS, cell.atr_bucket)} · n=${cell.n}`;
  }

  function statsText(stats: SimulationMetaStats): string {
    return `n=${stats.n} mean_net=${fraction(stats.mean_net)} hit_rate=${fraction(stats.hit_rate)} positive_half_years=${number(stats.positive_half_years)}`;
  }

  function jump(row: SimulationMetaRow): void {
    if (row.chart_index === null || row.chart_index === undefined) {
      return;
    }
    if (row.window_bar === null || row.window_bar === undefined) {
      return;
    }
    onJump?.(row.chart_index, row.window_bar);
  }
</script>

<section class="stack meta-panel" data-testid="simulation-meta">
  <div class="row">
    <h3>Indicator at marks</h3>
    {#if result}
      <span class="badge" data-testid="meta-timeframe">TF {result.timeframe_secs}s</span>
      <span class="badge">{result.horizon_bars}-bar forward path</span>
      <span class="badge" data-testid="meta-unmatched">{result.unmatched} unmatched</span>
    {/if}
    <span class="spacer"></span>
    <label>
      <span class="muted small">Origin</span>
      <select bind:value={origin} aria-label="Meta origin">
        <option value="human">human</option>
        <option value="all">all</option>
      </select>
    </label>
  </div>

  {#if loading}
    <div class="notice">Loading meta evaluation…</div>
  {:else if error}
    <div class="notice error" role="alert" data-testid="meta-error">{error}</div>
  {:else if result}
    <p class="muted small" data-testid="meta-claim">
      {result.claim}
    </p>
    <p class="muted small mono">
      label {formatTimestamp(result.label_window.from)}..{formatTimestamp(result.label_window.to)}
      · check {formatTimestamp(result.check_window.from)}..{formatTimestamp(result.check_window.to)}
    </p>

    <div class="notice" data-testid="meta-candidate">
      {#if result.candidate}
        Candidate: {cellText(result.candidate)} · mean {fraction(result.candidate.mean_return)} · hit {fraction(result.candidate.hit_rate)}
      {:else}
        Candidate: none (the cells are underpowered at {result.min_cell} marks).
      {/if}
    </div>

    {#if result.check}
      <div class="table-wrap" data-testid="meta-check">
        <table class="meta-table">
          <thead>
            <tr><th>check</th><th>verdict</th><th>underpowered</th><th>filtered</th><th>control</th></tr>
          </thead>
          <tbody>
            <tr>
              <td>{cellText(result.check.cell)}</td>
              <td>{result.check.verdict}</td>
              <td>{result.check.underpowered ? "yes" : "no"}</td>
              <td class="mono">{statsText(result.check.filtered)}</td>
              <td class="mono">{statsText(result.check.control)}</td>
            </tr>
          </tbody>
        </table>
      </div>
    {/if}

    <h4>Rows</h4>
    {#if result.rows.length === 0}
      <div class="notice" data-testid="meta-no-rows">No entry marks in the label window.</div>
    {:else}
      <div class="table-wrap">
        <table class="meta-table" data-testid="meta-rows">
          <thead>
            <tr>
              <th>chart</th><th>bar</th><th>time</th><th>side</th><th>quality</th>
              <th>return</th><th>MFE</th><th>MAE</th><th>EMA stack</th><th>RSI zone</th>
              <th>ATR bucket</th><th></th>
            </tr>
          </thead>
          <tbody>
            {#each result.rows as row, index (row.marked_time_utc + row.bar + index)}
              <tr data-testid={`meta-row-${index}`}>
                <td class="mono">{row.chart}</td>
                <td class="mono">{row.window_bar ?? row.bar}</td>
                <td class="mono">{formatTimestamp(row.marked_time_utc)}</td>
                <td>{row.side}</td>
                <td>{row.quality}</td>
                <td class="mono">{fraction(row.return_50)}</td>
                <td class="mono">{number(row.mfe_50)}</td>
                <td class="mono">{number(row.mae_50)}</td>
                <td>{codeLabel(EMA_STACK_STATES, row.ema_stack)}</td>
                <td>{codeLabel(RSI_ZONES, row.rsi_zone)}</td>
                <td>{codeLabel(ATR_BUCKETS, row.atr_bucket)}</td>
                <td>
                  {#if row.chart_index !== null && row.chart_index !== undefined && row.window_bar !== null && row.window_bar !== undefined}
                    <button type="button" onclick={() => jump(row)} data-testid={`meta-jump-${index}`}>
                      Jump
                    </button>
                  {/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}

    <h4>Cells</h4>
    {#if result.cells.length === 0}
      <div class="notice">No context cells; there are no labelled entries.</div>
    {:else}
      <div class="table-wrap">
        <table class="meta-table" data-testid="meta-cells">
          <thead>
            <tr><th>cell</th><th>n</th><th>mean return</th><th>hit rate</th><th>MFE</th><th>MAE</th></tr>
          </thead>
          <tbody>
            {#each result.cells as cell, index (cell.side + cell.ema_stack + cell.atr_bucket + index)}
              <tr>
                <td>{cellText(cell)}</td>
                <td class="mono">{cell.n}</td>
                <td class="mono">{fraction(cell.mean_return)}</td>
                <td class="mono">{fraction(cell.hit_rate)}</td>
                <td class="mono">{number(cell.mean_mfe)}</td>
                <td class="mono">{number(cell.mean_mae)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {:else}
    <div class="notice">The meta evaluation is unavailable.</div>
  {/if}
</section>

<style>
  .meta-panel {
    border-top: 1px solid var(--line);
    padding-top: var(--space-2);
  }
  .table-wrap {
    max-height: 22rem;
    overflow: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
  }
  .meta-table {
    border-collapse: collapse;
    width: 100%;
    font-size: var(--text-xs);
  }
  .meta-table th,
  .meta-table td {
    padding: 2px 6px;
    text-align: right;
    white-space: nowrap;
    border-bottom: 1px solid var(--line);
  }
  .meta-table th {
    position: sticky;
    top: 0;
    background: var(--panel);
    color: var(--muted);
  }
</style>
