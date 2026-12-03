<script lang="ts">
  import { errorText } from "./api";
  import { fetchOverview, type Overview, type OverviewRun } from "./overview";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { navigate } from "./router.svelte";
  import { barTime, elapsed, shortId, submitted } from "./runs";

  let data = $state<Overview | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let loadedProfile = $state<string | null>(null);
  let seenRevision = $state(scopeRevision());
  let readGeneration = 0;
  const active = $derived(profiles().active);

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

  function openRun(run: OverviewRun): void {
    navigate("runs", run.run_id);
  }
</script>

<section class="stack" data-testid="overview">
  <div class="row">
    <h2>Overview</h2>
    <button class="ghost" onclick={() => void load()} disabled={loading}>Refresh</button>
    {#if data}<span class="badge">{data.counts.datasets} datasets</span>{/if}
  </div>
  <p class="muted">
    What to work on now: active backtests, recent results, decisions waiting for
    a human, the accepted baselines, and the freshest data.
  </p>

  {#if error}
    <p class="error" role="alert">{errorText(error)}</p>
  {/if}
  {#if loading && data === null}
    <p class="muted">Loading the overview…</p>
  {/if}

  {#if data}
    <div class="counts">
      <button class="card metric" onclick={() => navigate("runs")}>
        <span class="number">{data.counts.active_runs}</span>
        <span class="muted small">active backtests</span>
      </button>
      <button class="card metric" onclick={() => navigate("runs")}>
        <span class="number">{data.counts.recent_results}</span>
        <span class="muted small">recent results</span>
      </button>
      <button class="card metric" onclick={() => navigate("research")}>
        <span class="number">{data.counts.pending_decisions}</span>
        <span class="muted small">pending decisions</span>
      </button>
      <button class="card metric" onclick={() => navigate("research")}>
        <span class="number">{data.counts.baselines}</span>
        <span class="muted small">accepted baselines</span>
      </button>
      <button class="card metric" onclick={() => navigate("datasets")}>
        <span class="number">{data.counts.datasets}</span>
        <span class="muted small">datasets</span>
      </button>
    </div>

    <div class="grid">
      <section class="card" data-testid="overview-active">
        <h3>Active backtests</h3>
        {#if data.active_runs.length === 0}
          <p class="muted">No queued or running backtests.</p>
        {:else}
          <table>
            <thead><tr><th>Run</th><th>Status</th><th>Config</th><th>Submitted</th></tr></thead>
            <tbody>
              {#each data.active_runs as run (run.run_id)}
                <tr>
                  <td><button class="link mono" onclick={() => openRun(run)}>{shortId(run.run_id)}</button></td>
                  <td><span class="badge">{run.status}</span></td>
                  <td class="mono">{run.config_id}</td>
                  <td class="mono">{submitted(run.submitted_at)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </section>

      <section class="card" data-testid="overview-results">
        <h3>Recent results</h3>
        {#if data.recent_results.length === 0}
          <p class="muted">No succeeded backtest yet.</p>
        {:else}
          <table>
            <thead><tr><th>Run</th><th>Status</th><th>Config</th><th>Duration</th></tr></thead>
            <tbody>
              {#each data.recent_results as run (run.run_id)}
                <tr>
                  <td><button class="link mono" onclick={() => openRun(run)}>{shortId(run.run_id)}</button></td>
                  <td><span class="badge ok">{run.status}</span></td>
                  <td class="mono">{run.config_id}</td>
                  <td class="mono">{elapsed(run.elapsed_ms)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </section>

      <section class="card" data-testid="overview-decisions">
        <h3>Pending decisions</h3>
        {#if data.pending_decisions.length === 0}
          <p class="muted">No research record waits for a decision.</p>
        {:else}
          <table>
            <thead><tr><th>Improvement</th><th>Tier</th><th>Submitted</th></tr></thead>
            <tbody>
              {#each data.pending_decisions as row (row.improvement_id)}
                <tr>
                  <td><button class="link mono" onclick={() => navigate("research", row.improvement_id)}>{row.improvement_id}</button></td>
                  <td>{row.tier}</td>
                  <td class="mono">{row.submitted_at === null ? "—" : submitted(row.submitted_at)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </section>

      <section class="card" data-testid="overview-baselines">
        <h3>Accepted baselines</h3>
        {#if data.baselines.length === 0}
          <p class="muted">No accepted baseline yet.</p>
        {:else}
          <table>
            <thead><tr><th>Baseline</th><th>Tier</th><th>Accepted</th></tr></thead>
            <tbody>
              {#each data.baselines as baseline (baseline.baseline_id)}
                <tr>
                  <td><button class="link mono" onclick={() => navigate("research")}>{baseline.baseline_id}</button></td>
                  <td>{baseline.tier}</td>
                  <td class="mono">{baseline.accepted_on}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </section>

      <section class="card wide" data-testid="overview-data">
        <h3>Data freshness</h3>
        {#if data.latest_datasets.length === 0}
          <p class="muted">No dataset yet.</p>
        {:else}
          <table>
            <thead><tr><th>Dataset</th><th>Name</th><th>Candles</th><th>First bar</th><th>Last bar</th></tr></thead>
            <tbody>
              {#each data.latest_datasets as dataset (dataset.data_version)}
                <tr>
                  <td><button class="link mono" onclick={() => navigate("datasets", dataset.data_version)}>{shortId(dataset.data_version)}</button></td>
                  <td>{dataset.name}</td>
                  <td class="mono">{dataset.candles}</td>
                  <td class="mono">{barTime(dataset.first_bar)}</td>
                  <td class="mono">{barTime(dataset.last_bar)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </section>
    </div>
  {/if}
</section>

<style>
  .stack { display: grid; gap: 1rem; }
  .row { display: flex; gap: 0.75rem; align-items: center; flex-wrap: wrap; }
  h2, h3 { margin: 0; }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; }
  .error { color: #ff8a80; }
  .counts { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 0.75rem; }
  .metric { display: grid; gap: 0.25rem; text-align: left; padding: 0.9rem; }
  .number { font-size: 1.6rem; font-weight: 700; color: var(--accent); }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 1rem; }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 1rem; display: grid; gap: 0.5rem; }
  .wide { grid-column: 1 / -1; }
  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; padding: 0.35rem 0.45rem; border-bottom: 1px solid var(--line); vertical-align: top; }
  th { color: var(--muted); font-weight: 500; font-size: 0.78rem; white-space: nowrap; }
  .mono { font-family: ui-monospace, SFMono-Regular, monospace; overflow-wrap: anywhere; }
  .link { background: transparent; border: 0; padding: 0; color: var(--accent); cursor: pointer; text-align: left; }
  .badge { border: 1px solid var(--line); border-radius: 999px; padding: 0.1rem 0.45rem; font-size: 0.78rem; }
  .badge.ok { color: #7ee2a8; border-color: #7ee2a8; }
  .ghost { background: transparent; border-color: var(--line); }
</style>
