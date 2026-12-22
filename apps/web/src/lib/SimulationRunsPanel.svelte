<script lang="ts">
  import CommandPreview from "./CommandPreview.svelte";
  import PanelGuide from "./PanelGuide.svelte";
  import { requireCommand } from "./screens";
  import { onMount } from "svelte";
  import {
    connection,
    refresh as refreshConnection,
  } from "./connection.svelte";
  import { formatEpochSeconds, formatTimestamp } from "./format";
  import { VIEWS, type ViewSpec } from "./generated/contract";
  import { shortId } from "./runs";
  import {
    canCreate,
    SIMULATION_LIST_LIMIT,
    SIMULATION_STATUSES,
    type SimulationCreate,
    type SimulationDecision,
    type SimulationStatus,
    type SimulationSummary,
  } from "./simulation";
  import {
    emptySimulationCriteria,
    simulationCriteriaInvalid,
    simulationCriteriaText,
    type SimulationCriteriaForm,
  } from "./simulationCriteria";
  import { scopeRevision } from "./profileScope.svelte";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { create, load, setFilters, simulations } from "./simulation.svelte";
  import { profiles } from "./profiles.svelte";
  import RecordPicker from "./RecordPicker.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";
  import SimulationCriteriaEditor from "./SimulationCriteriaEditor.svelte";
  import SimulationRunDetail from "./SimulationRunDetail.svelte";

  const view = $derived(simulations());
  const link = $derived(connection());
  const active = $derived(profiles().active);
  const states = SIMULATION_STATUSES;

  const labels: Labels = {
    sim_id: "Simulation",
    premise: "Premise",
    status: "Status",
    decision: "Decision",
    windows: "Windows",
    marks: "Marks",
    bundle: "Bundle",
    marked_windows: "Marked windows",
    created_at: "Created (UTC)",
    archived_at: "Archived",
    allowed_actions: "Allowed actions",
  };

  const formatters: Formatters = {
    sim_id: (value) => shortId(String(value)),
    bundle: (value) => shortId(String(value)),
    decision: (value) => {
      if (value === null || value === undefined) {
        return "—";
      }
      if (typeof value === "object" && "decision" in value) {
        return String((value as SimulationDecision).decision);
      }
      return String(value);
    },
    created_at: (value) =>
      typeof value === "number" ? formatEpochSeconds(value) : formatTimestamp(value),
  };

  // The list shows every generated summary field plus the decision and
  // creation columns. The generated summary declares neither of the latter,
  // so the screen-local view adds them from the published detail fields.
  const decisionField = {
    name: "decision",
    type: "string",
    nullable: true,
    values: [],
    format: null,
    direction: null,
    item_view: null,
    view: null,
  } as const;
  const createdField = {
    name: "created_at",
    type: "string",
    nullable: true,
    values: [],
    format: "rfc3339",
    direction: null,
    item_view: null,
    view: null,
  } as const;
  const summaryView: ViewSpec = {
    ...VIEWS.SimulationSummary,
    fields: [
      ...VIEWS.SimulationSummary.fields,
      decisionField,
      createdField,
    ],
  };

  let selected = $state<string | null>(null);
  let premiseInput = $state<HTMLInputElement | null>(null);
  let premise = $state("");
  let bundle = $state("");
  let inputs = $state("");
  let seed = $state(0);
  let criteriaForm = $state<SimulationCriteriaForm>(emptySimulationCriteria());
  const createSpec = requireCommand("simulation.create");
  const previewValues = $derived({
    premise: premise.trim(),
    bundle: bundle.trim(),
    inputs: inputs.trim(),
    seed: String(seed),
    criteria: simulationCriteriaText(criteriaForm).text ?? "",
  });
  let formError = $state<string | null>(null);
  let status = $state<"" | SimulationStatus>("");
  let limit = $state(SIMULATION_LIST_LIMIT);
  let seenRevision = $state(scopeRevision());
  let seenActive = $state(profiles().active);

  function applyFilters(): void {
    setFilters({ ...(status === "" ? {} : { status }), limit });
  }

  function clearForm(): void {
    premise = "";
    bundle = "";
    inputs = "";
    seed = 0;
    criteriaForm = emptySimulationCriteria();
  }

  /**
   * Keep the bundle field's test and data seams on the real combobox input.
   *
   * The reference picker owns the input; this action labels the input it
   * renders rather than wrapping a second, typed digest field around it.
   */
  function tagBundleInput(node: HTMLElement): void {
    const input = node.querySelector<HTMLInputElement>("input");
    input?.setAttribute("data-testid", "sim-create-bundle");
    input?.setAttribute("data-field", "bundle");
  }

  // A different profile (or a lost gateway scope) must not keep an open run or
  // a half-typed premise that would be submitted under another profile.
  $effect(() => {
    const revision = scopeRevision();
    const profile = profiles().active;
    if (revision === seenRevision && profile === seenActive) {
      return;
    }
    seenRevision = revision;
    seenActive = profile;
    selected = null;
    status = "";
    limit = SIMULATION_LIST_LIMIT;
    clearForm();
    formError = null;
  });

  const routeState = useRecordRoute("simulation", (id) => (selected = id), () => (selected = null));

  onMount(() => {
    void load();
  });

  async function refreshAll(): Promise<void> {
    await refreshConnection();
    await load();
  }

  function focusCreate(): void {
    premiseInput?.focus();
    premiseInput?.scrollIntoView({ block: "center", behavior: "smooth" });
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (view.creating) {
      return;
    }
    if (scopeRevision() !== seenRevision || profiles().active !== seenActive) {
      seenRevision = scopeRevision();
      seenActive = profiles().active;
      clearForm();
      formError =
        "The profile changed while the form was open. The form was cleared; review the premise and submit again.";
      return;
    }
    const criteria = simulationCriteriaText(criteriaForm);
    if (criteria.error !== null || simulationCriteriaInvalid(criteriaForm)) {
      formError = criteria.error ?? "The criteria values are incomplete.";
      return;
    }
    const input: SimulationCreate = {
      premise: premise.trim(),
      bundle: bundle.trim(),
      inputs: inputs.trim(),
      seed,
      criteria: criteria.text,
    };
    if (!canCreate(input)) {
      formError =
        "A premise, bundle, non-negative seed, and criteria are required; inputs are optional.";
      return;
    }
    formError = null;
    const simId = await create(input);
    if (simId !== null) {
      clearForm();
      selected = simId;
    }
  }
</script>

{#if selected}
  {#key selected}
    <SimulationRunDetail simId={selected} onBack={() => {
      selected = null;
      void load();
    }} />
  {/key}
{:else}
  <section class="stack" data-testid="simulation-runs">
    <div class="row">
      <h2>Simulation runs</h2>
      <PanelGuide panel="simulation" />
      <span class="badge">{view.items.length} total</span>
      <span class="muted small">Profile: {active}</span>
      <span class="muted small" data-testid="simulation-plane">
        Research plane; never evidence.
      </span>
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
        <div class="empty-state">
          <p data-testid="simulation-empty">No simulation runs.</p>
          <p class="muted small">
            A simulation is a chart-first research run. It is never evidence:
            it has no run id, no canonical digest, and no queue message.
          </p>
          <button type="button" onclick={focusCreate} data-testid="simulation-empty-action">
            Create the first simulation
          </button>
        </div>
      {:else if view.items.length > 0}
        <div data-testid="simulation-table" aria-busy={view.loading}>
          <RecordTable
            view={summaryView}
            rows={view.items}
            labels={labels}
            formatters={formatters}
            rowKey={(row) => (row as SimulationSummary).sim_id}
            empty="No simulation runs."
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
              bind:this={premiseInput}
              bind:value={premise}
              placeholder="What pattern are we looking for?"
              data-testid="sim-create-premise"
              data-field="premise"
              data-value={JSON.stringify(premise)}
            />
          </label>
          <div class="field" use:tagBundleInput>
            <RecordPicker
              lookup="simulation-bundle"
              name="bundle"
              label="Bundle"
              value={bundle}
              onchange={(next) => {
                bundle = next;
                formError = null;
              }}
            />
            <output
              class="mono small selected-bundle"
              data-testid="sim-create-bundle-selected"
              title={bundle}
            >
              {bundle === "" ? "No bundle selected." : shortId(bundle)}
            </output>
            <span class="muted small">
              Pick a simulation bundle published by a succeeded model stage; the
              digest is never typed.
            </span>
          </div>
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

        <SimulationCriteriaEditor bind:form={criteriaForm} />

        <CommandPreview command={createSpec} values={previewValues} collapsible />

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
    border-radius: var(--radius-2);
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

  label,
  .field {
    display: grid;
    gap: 0.25rem;
  }

  input {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.45rem 0.6rem;
    width: 100%;
  }

  .selected-bundle {
    color: var(--muted);
  }

  .empty-state {
    border: 1px dashed var(--line);
    border-radius: var(--radius-2);
    padding: 1rem;
    display: grid;
    gap: 0.4rem;
    justify-items: start;
  }

  .empty-state p {
    margin: 0;
  }

  @media (max-width: 900px) {
    .form-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
