<script lang="ts">
  /**
   * The explicit human decision.
   *
   * The control is enabled only when the form can be recorded; the gate names
   * every unmet condition instead of disabling silently. An accepted decision
   * carries its own confirmation, and the server's `allowed_actions` remains
   * the authority on whether a decision is offered at all.
   */
  import ActionButton from "./ActionButton.svelte";
  import OptionForm from "./OptionForm.svelte";
  import ReportEmailAction from "./ReportEmailAction.svelte";
  import { requireCommand } from "./screens";
  import type { FormValues } from "./optionForm";
  import type { ImprovementDecision, ImprovementRunDetail } from "./research";
  import { decide, research } from "./research.svelte";

  let { detail }: { detail: ImprovementRunDetail } = $props();

  const view = $derived(research());
  const spec = requireCommand("research.decide");
  const decisionValues =
    spec.options.find((option) => option.name === "decision")?.values ?? [];
  const labels = {
    decision: "Decision",
    note: "Note",
    "confirm-consequence": "Confirm consequence (accepted only)",
  };

  let values = $state<FormValues>({
    decision: "",
    note: "",
    "confirm-consequence": false,
  });
  let resetKey = $state(0);
  let currentId: string | null = null;

  $effect(() => {
    if (detail.improvement_id !== currentId) {
      currentId = detail.improvement_id;
      values = {
        decision: "",
        note: "",
        "confirm-consequence": false,
      };
      resetKey += 1;
    }
  });

  const decision = $derived(String(values.decision ?? ""));
  const note = $derived(String(values.note ?? ""));
  const confirmed = $derived(values["confirm-consequence"] === true);
  const allowed = $derived(
    Array.isArray(detail.allowed_actions) &&
      detail.allowed_actions.includes("decide"),
  );
  const gate = $derived(blockers());
  const ready = $derived(gate.length === 0);

  function blockers(): string[] {
    const unmet: string[] = [];
    if (view.deciding) {
      unmet.push("Wait for the current operation to finish.");
    }
    if (!allowed) {
      unmet.push(
        detail.decision !== null
          ? "This run already has a decision."
          : "The server does not allow a decision for this record.",
      );
    }
    if (decision === "" || !decisionValues.includes(decision)) {
      unmet.push("Select a decision.");
    }
    if (note.trim() === "") {
      unmet.push("Write a decision note.");
    }
    if (decision === "accepted" && !confirmed) {
      unmet.push(
        "Confirm that an accepted decision appends a baseline and is final.",
      );
    }
    return unmet;
  }

  async function record(): Promise<void> {
    if (!ready) {
      return;
    }
    if (await decide(detail.improvement_id, decision as ImprovementDecision, note)) {
      values = {
        decision: "",
        note: "",
        "confirm-consequence": false,
      };
      resetKey += 1;
    }
  }
</script>

<div class="decision">
  <div class="row">
    <h4>Human decision</h4>
    <span class="spacer"></span>
    <span class="badge {ready ? "ok" : "warn"}">{ready ? "ready" : "blocked"}</span>
  </div>
  <p class="muted small">
    This is an explicit human action. It is never submitted or accepted
    automatically.
  </p>

  <OptionForm
    command={spec}
    only={["decision", "note", "confirm-consequence"]}
    bind:value={values}
    labels={labels}
    placeholders={{ note: "required by the server" }}
    previewValues={{ improvement_id: detail.improvement_id }}
    submitLabel={null}
    disabled={view.deciding}
    resetKey={resetKey}
  />

  <div class="gate" data-testid="research-decision-gate">
    {#if ready}
      <p class="notice ok" role="status">Every condition for recording is met.</p>
    {:else}
      <p class="muted small">The decision control is disabled until:</p>
      <ul>
        {#each gate as item (item)}
          <li>{item}</li>
        {/each}
      </ul>
    {/if}
  </div>

  {#if decision === "accepted"}
    <p class="notice warn" role="status">
      Accepting this result appends a baseline and is final. Confirm the
      consequence before recording it.
    </p>
    {#if detail.canonical_digest === null}
      <p class="notice warn" role="status">
        The server will refuse an accepted decision until a succeeded run
        publishes its canonical digest.
      </p>
    {/if}
  {/if}

  <ActionButton
    record={detail}
    action="decide"
    label={view.deciding ? "Recording…" : "Record decision"}
    testId="research-decide-submit"
    onAction={() => void record()}
    disabled={view.deciding || !ready}
    reason="The server does not allow a decision for this record."
  />

  <ReportEmailAction
    runId={detail.pipeline_run_id ?? null}
    disabledReason={detail.pipeline_run_id
      ? null
      : "The improvement run has no linked pipeline run."}
  />
</div>

<style>
  .decision {
    display: grid;
    gap: var(--space-2);
    border-top: 1px solid var(--line);
    padding-top: var(--space-3);
  }

  .gate ul {
    margin: var(--space-1) 0 0;
    padding-left: var(--space-4);
    color: var(--muted);
    font-size: var(--text-sm);
  }

  .gate li {
    margin-bottom: var(--space-1);
  }
</style>
