<script lang="ts">
  import { actionState } from "./actions";
  import { VIEWS } from "./generated/contract";
  import ActionButton from "./ActionButton.svelte";
  import OptionForm from "./OptionForm.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import type { FormValues } from "./optionForm";
  import { requireCommand } from "./screens";
  import type { SimulationDecisionKind } from "./simulation";
  import { simulationRun, submitDecision } from "./simulationRun.svelte";

  let { simId }: { simId: string } = $props();

  const view = $derived(simulationRun());
  const decideSpec = requireCommand("simulation.decide");
  const decision = $derived(view.run?.decision ?? null);
  const canDecide = $derived(actionState(view.run, "decide") === "enabled");
  const locked = $derived(view.run?.status === "decided" || decision !== null);

  let decisionKind = $state<SimulationDecisionKind>("test");
  let noteValues = $state<FormValues>({ note: "" });
  let noteReset = $state(0);
  let noteError = $state<string | null>(null);

  async function submit(): Promise<void> {
    const note = String(noteValues.note ?? "");
    if (note.trim() === "") {
      noteError = "A decision note is required.";
      return;
    }
    noteError = null;
    if (await submitDecision(simId, decisionKind, note)) {
      noteValues = { note: "" };
      noteReset += 1;
    }
  }
</script>

<section class="decision" data-testid="sim-decision">
  <h3>Decision</h3>

  {#if decision}
    <div class="notice" data-testid="sim-decision-record">
      <RecordDetail view={VIEWS.SimulationDecision} value={decision} />
      <p class="muted small">Marking is closed for this run.</p>
    </div>
  {:else if locked}
    <div class="notice" data-testid="sim-decision-record">
      This run is decided; marking is closed.
    </div>
  {:else if canDecide}
    <div class="stack">
      <fieldset>
        <legend class="muted small">Outcome</legend>
        <div class="row options" data-field="decision" data-value={JSON.stringify(decisionKind)}>
          <label class="row">
            <input
              type="radio"
              bind:group={decisionKind}
              value="test"
              data-testid="sim-decision-test"
            />
            Test
          </label>
          <label class="row">
            <input
              type="radio"
              bind:group={decisionKind}
              value="refine"
              data-testid="sim-decision-refine"
            />
            Refine
          </label>
          <label class="row">
            <input
              type="radio"
              bind:group={decisionKind}
              value="stop"
              data-testid="sim-decision-stop"
            />
            Stop
          </label>
        </div>
      </fieldset>

      <OptionForm
        command={decideSpec}
        only={["note"]}
        bind:value={noteValues}
        labels={{ note: "Note" }}
        placeholders={{ note: "Why this outcome; the candidate rule, if any." }}
        submitLabel={null}
        disabled={view.decisionBusy}
        resetKey={noteReset}
      />

      {#if noteError}
        <div class="notice error" role="alert" data-testid="sim-decision-note-error">
          {noteError}
        </div>
      {/if}

      {#if view.decisionError}
        <div class="notice error" role="alert" data-testid="sim-decision-error">
          {view.decisionError}
        </div>
      {/if}

      <div class="row">
        <ActionButton
          record={view.run}
          action="decide"
          label={view.decisionBusy ? "Recording…" : "Record decision"}
          testId="sim-decision-submit"
          onAction={() => void submit()}
          disabled={view.decisionBusy}
        />
        <span class="muted small">Recording a decision locks marking.</span>
      </div>
    </div>
  {:else}
    <div class="notice" data-testid="sim-decision-record">
      This run is decided; marking is closed.
    </div>
  {/if}
</section>

<style>
  .decision {
    border-top: 1px solid var(--line);
    padding-top: 0.8rem;
  }

  .options {
    flex-wrap: wrap;
  }

  fieldset {
    border: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 0.3rem;
  }

  legend {
    padding: 0;
  }

  input {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.45rem 0.6rem;
  }

  input[type="radio"] {
    width: auto;
    accent-color: var(--accent);
  }
</style>
