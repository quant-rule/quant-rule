<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  /**
   * The trader landing screen.
   *
   * It answers one question — what is worth opening now — with the published
   * counts, the published result metrics, the decisions waiting for a human,
   * the accepted baselines, and the freshest data. Every row opens the record
   * it names, and the client aggregates nothing: the counts and metrics come
   * from the server read model.
   */
  import { call, errorText } from "./api";
  import DataTable from "./DataTable.svelte";
  import { formatDecimal, formatPercent } from "./format";
  import { VIEWS } from "./generated/contract";
  import { fetchOverview, type Overview } from "./overview";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { navigate } from "./router.svelte";
  import { barTime, elapsed, shortId, submitted } from "./runs";
  import ResearchDesk from "./ResearchDesk.svelte";
  import StatTile from "./StatTile.svelte";
  import type { RunEquity } from "./types";

  let data = $state<Overview | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let loadedProfile = $state<string | null>(null);
  let seenRevision = $state(scopeRevision());
  let readGeneration = 0;
  let spark = $state<number[]>([]);
  const active = $derived(profiles().active);

  const nextAction = $derived.by(() => {
    if (data === null) return null;
    const failed = [
      ...data.active_runs,
      ...data.recent_results,
    ].filter((run) => run.status === "failed").length;
    if (failed > 0) {
      return {
        tone: "error" as const,
        text: `${failed} failed ${failed === 1 ? "backtest needs" : "backtests need"} attention before new work.`,
        action: "Review backtests",
        go: () => navigate("runs"),
      };
    }
    if (data.counts.pending_decisions > 0) {
      return {
        tone: "info" as const,
        text: `${data.counts.pending_decisions} research ${data.counts.pending_decisions === 1 ? "decision waits" : "decisions wait"} for a human.`,
        action: "Review decisions",
        go: () => navigate("research"),
      };
    }
    if (data.counts.active_runs > 0) {
      return {
        tone: "info" as const,
        text: `${data.counts.active_runs} ${data.counts.active_runs === 1 ? "backtest is" : "backtests are"} running.`,
        action: "Open backtests",
        go: () => navigate("runs"),
      };
    }
    if (data.counts.recent_results > 0) {
      return {
        tone: "ok" as const,
        text: "No work is waiting. The latest published result is below.",
        action: "Compare results",
        go: () => navigate("runs"),
      };
    }
    return {
      tone: "neutral" as const,
      text: "Nothing has run yet. Upload candles, then submit a configuration.",
      action: "Upload a dataset",
      go: () => navigate("datasets"),
    };
  });

  $effect(() => {
    const profile = active;
    const revision = scopeRevision();
    const profileChanged = profile !== loadedProfile;
    if (!profileChanged && revision === seenRevision) {
      return;
    }
    loadedProfile = profile;
    seenRevision = revision;
    readGeneration += 1;
    data = null;
    spark = [];
    error = null;
    loading = false;
    void load();
  });

  async function load(): Promise<void> {
    const at = readGeneration;
    loading = true;
    error = null;
    try {
      const next = await fetchOverview();
      if (at !== readGeneration) {
        return;
      }
      data = next;
      void loadSpark(next, at);
    } catch (failure) {
      if (at !== readGeneration) {
        return;
      }
      data = null;
      error = errorText(failure);
    } finally {
      if (at === readGeneration) {
        loading = false;
      }
    }
  }

  /** One published equity series for the newest result, drawn as a sparkline. */
  async function loadSpark(next: Overview, at: number): Promise<void> {
    const newest = next.recent_results[0];
    if (newest === undefined) {
      spark = [];
      return;
    }
    try {
      const equity = await call<RunEquity>(`/runs/${encodeURIComponent(newest.run_id)}/equity`);
      if (at === readGeneration && equity.available) {
        spark = equity.points.map((point) => point.equity);
      }
    } catch {
      // A sparkline is decoration; a missing series must not fail the screen.
      spark = [];
    }
  }

  function sparkPath(values: readonly number[]): string {
    if (values.length < 2) return "";
    const min = Math.min(...values);
    const max = Math.max(...values);
    const span = max - min === 0 ? 1 : max - min;
    return values
      .map((value, index) => {
        const x = (index / (values.length - 1)) * 100;
        const y = 30 - ((value - min) / span) * 26;
        return `${index === 0 ? "M" : "L"}${x.toFixed(2)},${y.toFixed(2)}`;
      })
      .join(" ");
  }

  const resultLabels = {
    run_id: "Run",
    status: "Status",
    total_return: "Return",
    max_drawdown: "Max drawdown",
    trades: "Trades",
    profit_factor: "Profit factor",
    elapsed_ms: "Duration",
    submitted_at: "Submitted",
    config_id: "Config",
    digest: "Digest",
  };

  const resultFormatters = {
    run_id: (value: unknown) => shortId(String(value)),
    digest: (value: unknown) =>
      value === null || value === undefined ? "none" : shortId(String(value)),
    total_return: (value: unknown) => formatPercent(value),
    max_drawdown: (value: unknown) => formatPercent(value),
    profit_factor: (value: unknown) =>
      value === null || value === undefined ? "—" : formatDecimal(value, 2),
    elapsed_ms: (value: unknown) => elapsed(value as number | null),
    submitted_at: (value: unknown) => submitted(String(value)),
  };
</script>

<section class="stack" data-testid="overview">
  <div class="row">
    <h2>Overview</h2>
    <PanelGuide panel="overview" />
    <button class="ghost" onclick={() => void load()} disabled={loading}>Refresh</button>
    {#if data}<span class="badge">{data.counts.datasets} datasets</span>{/if}
  </div>
  <p class="muted">
    What to work on now: active backtests, recent results, decisions waiting for
    a human, the accepted baselines, and the freshest data.
  </p>

  {#if error}
    <p class="notice error" role="alert">{errorText(error)}</p>
  {/if}
  {#if loading && data === null}
    <p class="muted">Loading the overview…</p>
  {/if}

  {#if data}
    {#if nextAction}
      <div class="card next" class:ok={nextAction.tone === "ok"} class:error={nextAction.tone === "error"} data-testid="overview-next-action">
        <div class="row">
          <span>{nextAction.text}</span>
          <span class="spacer"></span>
          <button class="primary" onclick={nextAction.go}>{nextAction.action}</button>
        </div>
      </div>
    {/if}

    <ResearchDesk {data} />

    <div class="grid five">
      <StatTile label="active backtests" value={String(data.counts.active_runs)} onclick={() => navigate("runs")} />
      <StatTile label="recent results" value={String(data.counts.recent_results)} tone="ok" onclick={() => navigate("runs")} />
      <StatTile label="pending decisions" value={String(data.counts.pending_decisions)} tone={data.counts.pending_decisions > 0 ? "warn" : "neutral"} onclick={() => navigate("research")} />
      <StatTile label="accepted baselines" value={String(data.counts.baselines)} onclick={() => navigate("research")} />
      <StatTile label="datasets" value={String(data.counts.datasets)} onclick={() => navigate("datasets")} />
    </div>

    <section class="card" data-testid="overview-results">
      <div class="section-head">
        <h3>Recent results</h3>
        <span class="spacer"></span>
        {#if spark.length > 1}
          <svg class="spark" viewBox="0 0 100 32" role="img" aria-label="Published equity of the newest result">
            <path d={sparkPath(spark)} fill="none" stroke="var(--chart-equity)" stroke-width="1.5" />
          </svg>
        {/if}
      </div>
      <DataTable
        view={VIEWS.OverviewRun}
        rows={data.recent_results}
        labels={resultLabels}
        formatters={resultFormatters}
        rowKey={(row) => (row as { run_id: string }).run_id}
        visibleColumns={["run_id", "status", "total_return", "max_drawdown", "trades", "profit_factor", "elapsed_ms", "submitted_at"]}
        empty="No succeeded backtest yet."
      >
        {#snippet actions(row)}
          <button class="link" aria-label="Open run" onclick={() => navigate("runs", (row as { run_id: string }).run_id)}>Open</button>
        {/snippet}
      </DataTable>
    </section>

    <div class="grid">
      <section class="card" data-testid="overview-active">
        <h3>Active backtests</h3>
        <DataTable
          view={VIEWS.OverviewRun}
          rows={data.active_runs}
          labels={resultLabels}
          formatters={resultFormatters}
          rowKey={(row) => (row as { run_id: string }).run_id}
          visibleColumns={["run_id", "status", "config_id", "submitted_at"]}
          empty="No queued or running backtests."
        >
          {#snippet actions(row)}
            <button class="link" aria-label="Open run" onclick={() => navigate("runs", (row as { run_id: string }).run_id)}>Open</button>
          {/snippet}
        </DataTable>
      </section>

      <section class="card" data-testid="overview-decisions">
        <h3>Pending decisions</h3>
        <DataTable
          view={VIEWS.OverviewResearch}
          rows={data.pending_decisions}
          rowKey={(row) => (row as { improvement_id: string }).improvement_id}
          empty="No research record waits for a decision."
        >
          {#snippet actions(row)}
            <button class="link" aria-label="Open improvement run" onclick={() => navigate("research", (row as { improvement_id: string }).improvement_id)}>Open</button>
          {/snippet}
        </DataTable>
      </section>

      <section class="card" data-testid="overview-baselines">
        <h3>Accepted baselines</h3>
        <DataTable
          view={VIEWS.BaselineRecord}
          rows={data.baselines}
          rowKey={(row) => (row as { baseline_id: string }).baseline_id}
          empty="No accepted baseline yet."
        >
          {#snippet actions(row)}
            <button class="link" aria-label="Open research" onclick={() => navigate("research", undefined, new URLSearchParams({ baseline: (row as { baseline_id: string }).baseline_id }))}>Open</button>
          {/snippet}
        </DataTable>
      </section>

      <section class="card wide" data-testid="overview-data">
        <h3>Data freshness</h3>
        <DataTable
          view={VIEWS.OverviewDataset}
          rows={data.latest_datasets}
          formatters={{
            data_version: (value: unknown) => shortId(String(value)),
            first_bar: (value: unknown) => barTime(Number(value)),
            last_bar: (value: unknown) => barTime(Number(value)),
          }}
          rowKey={(row) => (row as { data_version: string }).data_version}
          empty="No dataset yet."
        >
          {#snippet actions(row)}
            <button class="link" aria-label="Open dataset" onclick={() => navigate("datasets", (row as { data_version: string }).data_version)}>Open</button>
          {/snippet}
        </DataTable>
      </section>
    </div>
  {/if}
</section>

<style>
  .grid.five {
    grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
  }

  .next { border-left: 3px solid var(--info); }
  .next.ok { border-left-color: var(--ok); }
  .next.error { border-left-color: var(--error); }

  .spark {
    width: 10rem;
    height: 2rem;
    background: var(--chart-surface);
    border: 1px solid var(--line);
  }

  .wide { grid-column: 1 / -1; }
</style>
