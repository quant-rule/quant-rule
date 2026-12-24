<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { errorText } from "./api";
  import { formatTimestamp } from "./format";
  import ProgrammeBudget from "./ProgrammeBudget.svelte";
  import ProgrammeCells from "./ProgrammeCells.svelte";
  import ModelPortfolioPanel from "./ModelPortfolioPanel.svelte";
  import ElpmReportPanel from "./ElpmReportPanel.svelte";
  import ProgrammeMethod from "./ProgrammeMethod.svelte";
  import ProgrammePartitions from "./ProgrammePartitions.svelte";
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

  const iterationsUsed = $derived.by(() => {
    if (data === null) {
      return null;
    }
    const value = data.links.iterations_used;
    return typeof value === "number" && Number.isFinite(value) && value >= 0
      ? value
      : null;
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

  function submittedAt(value: string | null | undefined): string {
    return value === null || value === undefined ? "—" : formatTimestamp(value);
  }

  function acceptedAt(value: string | null | undefined): string {
    return value === null || value === undefined ? "—" : formatTimestamp(value);
  }
</script>

<section class="stack" data-testid="programme">
  <div class="row">
    <h2>Programme</h2>
    <PanelGuide panel="programme" />
    <span class="spacer"></span>
    <button class="ghost" onclick={() => void load()} disabled={loading}>Refresh</button>
    {#if data}<span class="badge">{data.status}</span>{/if}
  </div>

  {#if error}
    <p class="notice error" role="alert">{errorText(error)}</p>
  {:else if loading && data === null}
    <p class="muted">Loading the programme…</p>
  {:else if data}
    <div class="card">
      <div class="row">
        <h3>{data.title}</h3>
        <span class="mono muted small">{data.programme_id}</span>
        <span class="badge">{data.tier}</span>
        <span class="spacer"></span>
        <span class="badge">human-owned programme</span>
      </div>
      <p>{data.premise}</p>
      <div class="programme-summary" data-testid="programme-summary">
        <span class="badge neutral">{data.partitions.length} {data.partitions.length === 1 ? "partition" : "partitions"}</span>
        <span class="badge neutral">{data.cells.length} {data.cells.length === 1 ? "cell" : "cells"}</span>
        <span class="badge neutral">{data.links.runs.length} linked {data.links.runs.length === 1 ? "run" : "runs"}</span>
        <span class="badge neutral">{data.links.baselines.length} linked {data.links.baselines.length === 1 ? "baseline" : "baselines"}</span>
        <span class="badge neutral">iteration cap {data.budget.iteration_cap}</span>
      </div>
      <div class="stack tight">
        <h4>Economic rationale</h4>
        <p class="muted">{data.economic_rationale}</p>
      </div>
    </div>

    <div class="grid two">
      <ProgrammeBudget budget={data.budget} iterationsUsed={iterationsUsed} />
      <ProgrammePartitions partitions={data.partitions} />
    </div>

    <ProgrammeCells cells={data.cells} />

    <div class="grid two">
      <section class="card" data-testid="programme-links">
        <div class="row">
          <h3>Linked research</h3>
          <span class="spacer"></span>
          <span class="badge">profile-scoped</span>
        </div>
        {#if data.links.runs.length === 0 && data.links.baselines.length === 0}
          <p class="muted">No improvement run or baseline is linked to this programme for the active profile.</p>
        {:else}
          {#if data.links.runs.length > 0}
            <h4>Improvement runs</h4>
            <div class="table-scroll">
              <table>
                <thead><tr><th>Run</th><th>State</th><th>Submitted (UTC)</th></tr></thead>
                <tbody>
                  {#each data.links.runs as run (run.improvement_id)}
                    <tr>
                      <td><button class="link mono" onclick={() => navigate("research", run.improvement_id)}>{run.improvement_id}</button></td>
                      <td>{run.state}</td>
                      <td class="mono nowrap">{submittedAt(run.submitted_at)}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          {/if}
          {#if data.links.baselines.length > 0}
            <h4>Accepted baselines</h4>
            <div class="table-scroll">
              <table>
                <thead><tr><th>Baseline</th><th>Tier</th><th>Accepted (UTC)</th></tr></thead>
                <tbody>
                  {#each data.links.baselines as baseline (baseline.baseline_id)}
                    <tr>
                      <td class="mono">{baseline.baseline_id}</td>
                      <td>{baseline.tier}</td>
                      <td class="mono nowrap">{acceptedAt(baseline.accepted_on)}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          {/if}
        {/if}
      </section>

      <ProgrammeMethod
        tier={data.tier}
        frozen={data.frozen}
        charter={data.charter}
        adr={data.adr}
      />
    </div>
  {/if}
  <ModelPortfolioPanel />
  <ElpmReportPanel />
</section>

<style>
  section {
    max-width: 86rem;
  }

  .link {
    background: transparent;
    border: 0;
    padding: 0;
    color: var(--accent);
    cursor: pointer;
    text-align: left;
  }

  .ghost {
    background: transparent;
    border-color: var(--line);
  }

  .programme-summary {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }
</style>
