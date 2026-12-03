<script lang="ts">
  import { errorText } from "./api";
  import { fetchProgramme, type Programme } from "./programme";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { navigate } from "./router.svelte";

  let data = $state<Programme | null>(null);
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
      const next = await fetchProgramme();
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
</script>

<section class="stack" data-testid="programme">
  <div class="row">
    <h2>Programme</h2>
    <button class="ghost" onclick={() => void load()} disabled={loading}>Refresh</button>
    {#if data}<span class="badge">{data.status}</span>{/if}
  </div>

  {#if error}
    <p class="error" role="alert">{errorText(error)}</p>
  {:else if loading && data === null}
    <p class="muted">Loading the programme…</p>
  {:else if data}
    <div class="card">
      <div class="row">
        <h3>{data.title}</h3>
        <span class="mono muted small">{data.programme_id}</span>
        <span class="badge">{data.tier}</span>
      </div>
      <p>{data.premise}</p>
      <p class="muted">{data.economic_rationale}</p>
      <p class="muted small">Frozen: {data.frozen.join(", ")}</p>
    </div>

    <div class="grid">
      <section class="card" data-testid="programme-budget">
        <h3>Budget and holdout</h3>
        <p>Parallel cells: <strong>{data.budget.max_parallel_cells}</strong></p>
        <p>Iteration cap: <strong>{data.budget.iteration_cap}</strong></p>
        <p>Holdout: <span class="badge" class:ok={data.budget.holdout === "final"}>{data.budget.holdout}</span></p>
      </section>

      <section class="card" data-testid="programme-partitions">
        <h3>Partitions</h3>
        <table>
          <thead><tr><th>Partition</th><th>Window</th><th>Use</th></tr></thead>
          <tbody>
            {#each data.partitions as partition (partition.name)}
              <tr><td>{partition.name}</td><td class="mono">{partition.from}..{partition.to}</td><td>{partition.use}</td></tr>
            {/each}
          </tbody>
        </table>
      </section>
    </div>

    <section class="card" data-testid="programme-cells">
      <h3>Pre-registered cells</h3>
      <table>
        <thead><tr><th>Cell</th><th>Hypothesis</th><th>Family</th><th>Primary</th></tr></thead>
        <tbody>
          {#each data.cells as cell (cell.cell_id)}
            <tr><td class="mono">{cell.cell_id}</td><td>{cell.hypothesis}</td><td>{cell.family}</td><td>{cell.primary ? "yes" : "no"}</td></tr>
          {/each}
        </tbody>
      </table>
    </section>

    <div class="grid">
      <section class="card" data-testid="programme-links">
        <h3>Linked research</h3>
        {#if data.links.runs.length === 0 && data.links.baselines.length === 0}
          <p class="muted">No improvement run or baseline is linked to this programme for the active profile.</p>
        {:else}
          {#if data.links.runs.length > 0}
            <h4>Improvement runs</h4>
            <table>
              <thead><tr><th>Run</th><th>State</th><th>Submitted</th></tr></thead>
              <tbody>
                {#each data.links.runs as run (run.improvement_id)}
                  <tr>
                    <td><button class="link mono" onclick={() => navigate("research", run.improvement_id)}>{run.improvement_id}</button></td>
                    <td>{run.state}</td>
                    <td class="mono">{run.submitted_at ?? "—"}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {/if}
          {#if data.links.baselines.length > 0}
            <h4>Accepted baselines</h4>
            <table>
              <thead><tr><th>Baseline</th><th>Tier</th><th>Accepted</th></tr></thead>
              <tbody>
                {#each data.links.baselines as baseline (baseline.baseline_id)}
                  <tr><td class="mono">{baseline.baseline_id}</td><td>{baseline.tier}</td><td class="mono">{baseline.accepted_on}</td></tr>
                {/each}
              </tbody>
            </table>
          {/if}
        {/if}
      </section>

      <section class="card">
        <h3>Charter</h3>
        <p class="mono small">{data.charter}</p>
        <p class="mono small">{data.adr}</p>
        <p class="muted small">The Markdown charter is human-owned; this screen shows the machine-readable record, not a parsed copy.</p>
      </section>
    </div>
  {/if}
</section>

<style>
  .stack { display: grid; gap: 1rem; }
  .row { display: flex; gap: 0.6rem; align-items: center; flex-wrap: wrap; }
  h2, h3, h4 { margin: 0; }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; }
  .error { color: #ff8a80; }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 1rem; display: grid; gap: 0.5rem; }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(320px, 1fr)); gap: 1rem; }
  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; padding: 0.35rem 0.45rem; border-bottom: 1px solid var(--line); vertical-align: top; }
  th { color: var(--muted); font-weight: 500; font-size: 0.78rem; }
  .mono { font-family: ui-monospace, SFMono-Regular, monospace; overflow-wrap: anywhere; }
  .link { background: transparent; border: 0; padding: 0; color: var(--accent); cursor: pointer; text-align: left; }
  .badge { border: 1px solid var(--line); border-radius: 999px; padding: 0.1rem 0.45rem; font-size: 0.78rem; }
  .badge.ok { color: #7ee2a8; border-color: #7ee2a8; }
  .ghost { background: transparent; border-color: var(--line); }
</style>
