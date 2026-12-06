<script lang="ts">
  import { onMount } from "svelte";
  import {
    connection,
    refresh as refreshConnection,
  } from "./connection.svelte";
  import { VIEWS } from "./generated/contract";
  import { shortId } from "./runs";
  import {
    canCreate,
    SIMULATION_LIST_LIMIT,
    SIMULATION_STATUSES,
    type SimulationCreate,
    type SimulationStatus,
    type SimulationSummary,
  } from "./simulation";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { create, load, setFilters, simulations } from "./simulation.svelte";
  import { profiles } from "./profiles.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";
  import SimulationRunDetail from "./SimulationRunDetail.svelte";

  const view = $derived(simulations());
  const link = $derived(connection());
  const active = $derived(profiles().active);
  const states = SIMULATION_STATUSES;

  const labels: Labels = {
    sim_id: "Simulation",
    premise: "Premise",
    status: "Status",
    windows: "Windows",
    marks: "Marks",
    bundle: "Bundle",
    marked_windows: "Marked windows",
    archived_at: "Archived",
    allowed_actions: "Allowed actions",
  };

  const formatters: Formatters = {
    sim_id: (value) => shortId(String(value)),
    bundle: (value) => shortId(String(value)),
  };

  let selected = $state<string | null>(null);
  let premise = $state("");
  let bundle = $state("");
  let inputs = $state("");
  let seed = $state(0);
  let criteria = $state("");
  let formError = $state<string | null>(null);
  let scope = <string | null>(null);
  let status = $state<"" | SimulationStatus>("");
  let limit = $state(SIMULATION_LIST_LIMIT);

  function applyFilters(): void {
    setFilters({ ...(status === "" ? {} : { status }), limit });
  }

  // A different profile must not keep the previous profile's open simulation.
  $effect(() => {
    if (scope === null) {
      scope = active;
      return;
    }
    if (scope !== active) {
      scope = active;
      selected = null;
    }
  });

  const routeState = useRecordRoute("simulation", (id) => (selected = id), () => (selected = null));

  onMount(() => {
    void load();
  });

  async function refreshAll(): Promise<void> {
    await refreshConnection();
    await load();
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (view.creating) {
      return;
    }
    const input: SimulationCreate = {
      premise: premise.trim(),
      bundle: bundle.trim(),
      inputs: inputs.trim(),
      seed,
      criteria: criteria.trim(),
    };
    if (!canCreate(input)) {
      formError =
        "A premise, bundle ref, non-negative seed, and criteria are required; inputs are optional.";
      return;
    }
    formError = null;
    const simId = await create(input);
    if (simId !== null) {
      premise = "";
      bundle = "";
      inputs = "";
      seed = 0;
      criteria = "";
      selected = simId;
    }
  }

  function back(): void {
    selected = null;
    void load();
  }
</script>

{#if selected}
  <SimulationRunDetail simId={selected} onBack={back} />
{:else}
  <section class="stack" data-testid="simulation-runs">
    <div class="row">
      <h2>Simulation runs</h2>
      <span class="badge">{view.items.length} total</span>
      <button
        onclick={() => void refreshAll()}
        disabled={view.loading}
        data-testid="simulation-refresh"
      >
        Refresh
      </button>
    </div>

    <div class="row filters">
      <label>
        <span class="muted small">Status</span>
        <select bind:value={status} onchange={applyFilters} aria-label="Simulation status filter">
          <option value="">all</option>
          {#each states as state (state)}<option value={state}>{state}</option>{/each}
        </select>
      </label>
      <label>
        <span class="muted small">Limit</span>
        <input
          bind:value={limit}
          type="number"
          min="1"
          max="200"
          onchange={applyFilters}
          aria-label="Simulation limit"
          class="mono"
          data-field="limit"
          data-value={JSON.stringify(limit)}
        />
      </label>
    </div>

    {#if link.state === "unreachable"}
      <div class="notice error" role="alert" data-testid="simulation-disconnected">
        Disconnected. The simulation list is not shown.
      </div>
      <button onclick={() => void refreshAll()} data-testid="simulation-retry">
        Retry
      </button>
    {:else}
      {#if view.error}
        <div class="notice error" role="alert" data-testid="simulation-error">
          {view.error}
        </div>
      {/if}

      {#if view.loading && view.items.length === 0}
        <div class="notice">Loading simulation runs…</div>
      {:else if view.error === null && view.items.length === 0}
        <div class="notice" data-testid="simulation-empty">No simulation runs.</div>
      {:else if view.items.length > 0}
        <div data-testid="simulation-table" aria-busy={view.loading}>
          <RecordTable
            view={VIEWS.SimulationSummary}
            rows={view.items}
            labels={labels}
            formatters={formatters}
            rowKey={(row) => (row as SimulationSummary).sim_id}
          >
            {#snippet actions(row)}
              {@const item = row as SimulationSummary}
              <button
                aria-label={`Open ${item.sim_id}`}
                onclick={() => routeState.visited(item.sim_id)}
              >
                Open
              </button>
            {/snippet}
          </RecordTable>
        </div>
      {/if}

      <form
        class="stack create"
        onsubmit={(event) => void submit(event)}
        data-testid="simulation-create"
      >
        <div class="row">
          <h3>New simulation</h3>
          <span class="muted small">
            Premise, bundle, seed, and criteria are required; inputs are optional.
            Every value is recorded before the first mark.
          </span>
        </div>

        <div class="form-grid">
          <label>
            <span class="muted small">Premise</span>
            <input
              bind:value={premise}
              placeholder="What pattern are we looking for?"
              data-testid="sim-create-premise"
              data-field="premise"
              data-value={JSON.stringify(premise)}
            />
          </label>
          <label>
            <span class="muted small">Bundle ref</span>
            <input
              bind:value={bundle}
              placeholder="sha256:…"
              spellcheck="false"
              data-testid="sim-create-bundle"
              data-field="bundle"
              data-value={JSON.stringify(bundle)}
            />
          </label>
          <label>
            <span class="muted small">Inputs (optional)</span>
            <input
              bind:value={inputs}
              placeholder="Optional: one or two registered events or readings"
              data-testid="sim-create-inputs"
              data-field="inputs"
              data-value={JSON.stringify(inputs)}
            />
          </label>
          <label>
            <span class="muted small">Seed</span>
            <input
              type="number"
              min="0"
              step="1"
              bind:value={seed}
              data-testid="sim-create-seed"
              data-field="seed"
              data-value={JSON.stringify(seed)}
            />
          </label>
        </div>

        <label>
          <span class="muted small">Criteria</span>
          <textarea
            bind:value={criteria}
            rows="2"
            placeholder="Mark criterion and check thresholds, recorded before the first mark."
            data-testid="sim-create-criteria"
            data-field="criteria"
            data-value={JSON.stringify(criteria)}
          ></textarea>
        </label>

        {#if formError}
          <div class="notice error" role="alert" data-testid="sim-create-error">
            {formError}
          </div>
        {/if}

        <div class="row">
          <button
            type="submit"
            disabled={view.creating}
            data-testid="sim-create-submit"
          >
            {view.creating ? "Creating…" : "Create simulation"}
          </button>
          <span class="muted small">The server assigns the sim id.</span>
        </div>
      </form>
    {/if}
  </section>
{/if}

<style>
  section {
    max-width: 84rem;
    gap: 0.8rem;
  }

  .filters {
    flex-wrap: wrap;
    gap: 0.6rem;
  }

  .filters label {
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }

  .filters select,
  .filters input {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.3rem 0.5rem;
  }

  .filters input {
    width: 5rem;
  }

  .create {
    border-top: 1px solid var(--line);
    padding-top: 0.8rem;
  }

  .form-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.6rem;
  }

  label {
    display: grid;
    gap: 0.25rem;
  }

  input,
  textarea {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.45rem 0.6rem;
    width: 100%;
  }

  textarea {
    resize: vertical;
  }

  @media (max-width: 900px) {
    .form-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
