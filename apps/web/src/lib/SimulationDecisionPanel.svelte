<script lang="ts">
  import { actionState } from "./actions";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import { VIEWS } from "./generated/contract";
  import ActionButton from "./ActionButton.svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import OptionForm from "./OptionForm.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import type { FormValues } from "./optionForm";
  import { requireCommand } from "./screens";
  import type { SimulationDecisionKind } from "./simulation";
  import { simulationRun, submitDecision } from "./simulationRun.svelte";

  let { simId }: { simId: string } = $props();

  const view = $derived(simulationRun());
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const decideSpec = requireCommand("simulation.decide");
  const decision = $derived(view.run?.decision ?? null);
  const canDecide = $derived(
    actionState(view.run, "decide") === "enabled" && mutable,
  );
  const locked = $derived(view.run?.status === "decided" || decision !== null);

  interface Outcome {
    kind: SimulationDecisionKind;
    label: string;
    consequence: string;
  }

  const OUTCOMES: readonly Outcome[] = [
    {
      kind: "test",
      label: "Test",
      consequence:
        "Promote the premise to a Strategy Research test candidate. Marking closes; this run stays a simulation and is never evidence.",
    },
    {
      kind: "refine",
      label: "Refine",
      consequence:
        "Keep the loop open with a narrower premise. Marking closes here; record a new simulation to try the refinement.",
    },
    {
      kind: "stop",
      label: "Stop",
      consequence:
        "End the hypothesis. Marking closes; the run stays as a record that the pattern did not earn a test.",
    },
  ];

  let decisionKind = $state<SimulationDecisionKind>("test");
  let noteValues = $state<FormValues>({ note: "" });
  let noteReset = $state(0);
  let confirming = $state(false);

  const selectedOutcome = $derived(
    OUTCOMES.find((outcome) => outcome.kind === decisionKind) ?? OUTCOMES[0],
  );

  function requestConfirm(): void {
    confirming = true;
  }

  async function record(): Promise<void> {
    if (!mutable) {
      return;
    }
    const note = String(noteValues.note ?? "");
    if (await submitDecision(simId, decisionKind, note)) {
      noteValues = { note: "" };
      noteReset += 1;
      confirming = false;
    }
  }
</script>

<section class="decision" data-testid="sim-decision">
  <h3>Decision</h3>

  {#if decision}
    <div class="notice" data-testid="sim-decision-record">
      <RecordDetail view={VIEWS.SimulationDecision} value={decision} />
      <p class="muted small">
        Marking is closed for this run. The decision is a human judgment on a
        research-plane record, not evidence.
      </p>
    </div>
  {:else if locked}
    <div class="notice" data-testid="sim-decision-record">
      This run is decided; marking is closed.
    </div>
  {:else if canDecide}
    <div class="stack">
      <fieldset>
        <legend class="muted small">Outcome and consequence</legend>
        <div class="row options" data-field="decision" data-value={JSON.stringify(decisionKind)}>
          {#each OUTCOMES as outcome (outcome.kind)}
            <label class="option">
              <span class="row">
                <input
                  type="radio"
                  bind:group={decisionKind}
                  value={outcome.kind}
                  data-testid={`sim-decision-${outcome.kind}`}
                />
                <strong>{outcome.label}</strong>
              </span>
              <span class="muted small" data-testid={`sim-decision-consequence-${outcome.kind}`}>
                {outcome.consequence}
              </span>
            </label>
          {/each}
        </div>
      </fieldset>

      <p class="notice" data-testid="sim-decision-consequence">
        <strong>{selectedOutcome.label}:</strong> {selectedOutcome.consequence}
      </p>

      <OptionForm
        command={decideSpec}
        only={["note"]}
        bind:value={noteValues}
        labels={{ note: "Note" }}
        placeholders={{ note: "Why this outcome; the candidate rule, if any." }}
        previewValues={{ sim_id: simId, decision: selectedOutcome.kind }}
        submitLabel={null}
        disabled={view.decisionBusy}
        resetKey={noteReset}
      />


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
          onAction={requestConfirm}
          disabled={view.decisionBusy}
        />
        <span class="muted small" data-testid="sim-decision-lock-warning">
          Recording a decision locks marking after a confirmation and cannot be
          undone.
        </span>
      </div>
    </div>

    <ConfirmDialog
      open={confirming}
      title="Record this decision and close marking?"
      message={`Outcome: ${selectedOutcome.label}. ${selectedOutcome.consequence} The server records this decision, refuses every later mark, and cannot be undone.`}
      confirmLabel="Confirm"
      busy={view.decisionBusy}
      error={view.decisionError}
      onConfirm={() => void record()}
      onCancel={() => (confirming = false)}
      command={decideSpec}
      previewValues={{
        sim_id: simId,
        decision: selectedOutcome.kind,
        note: String(noteValues.note ?? ""),
      }}
      testId="sim-decision-confirm"
    />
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
    align-items: stretch;
  }

  .option {
    display: grid;
    gap: 0.25rem;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.45rem 0.6rem;
    max-width: 24rem;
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
    border-radius: var(--radius-2);
    padding: 0.45rem 0.6rem;
  }

  input[type="radio"] {
    width: auto;
    accent-color: var(--accent);
  }
</style>
