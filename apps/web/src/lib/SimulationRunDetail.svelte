<script lang="ts">
  import { onMount } from "svelte";
  import { actionState } from "./actions";
  import { requireCommand } from "./screens";
  import { connection } from "./connection.svelte";
  import { VIEWS } from "./generated/contract";
  import { shortId } from "./runs";
  import type {
    SimulationDecision,
    SimulationRun,
    SimulationStatus,
    SimulationWindow,
  } from "./simulation";
  import type { ChartFocus, ChartMark, MarkOrigin } from "./chart/types";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import DocumentEmailAction from "./DocumentEmailAction.svelte";
  import DocumentExportAction from "./DocumentExportAction.svelte";
  import { printDocument } from "./printDocument";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import SimulationMarksTable from "./SimulationMarksTable.svelte";
  import SimulationCheckPanel from "./SimulationCheckPanel.svelte";
  import SimulationChart from "./SimulationChart.svelte";
  import SimulationDecisionPanel from "./SimulationDecisionPanel.svelte";
  import SimulationExitLab from "./SimulationExitLab.svelte";
  import SimulationMetaPanel from "./SimulationMetaPanel.svelte";
  import SimulationReviewPanel from "./SimulationReviewPanel.svelte";
  import type { Formatters, Labels } from "./recordView";
  import {
    openRun,
    openWindow,
    loadMarks,
    refreshRun,
    removeMark,
    runOracle,
    setMarks,
    simulationRun,
  } from "./simulationRun.svelte";

  let { simId, onBack }: { simId: string; onBack: () => void } = $props();

  const unmarkSpec = requireCommand("simulation.unmark");
  const view = $derived(simulationRun());
  const run: SimulationRun | null = $derived(view.run);
  const runLoading = $derived(view.runLoading);
  const runError = $derived(view.runError);
  const windows: SimulationWindow[] = $derived(view.windows);
  const windowsLoading = $derived(view.windowsLoading);
  const windowsError = $derived(view.windowsError);
  const chart = $derived(view.chart);
  const series = $derived(view.series);
  const seriesLoading = $derived(view.seriesLoading);
  const seriesError = $derived(view.seriesError);
  const marks = $derived(view.marks);
  const marksLoading = $derived(view.marksLoading);
  const marksError = $derived(view.marksError);
  const review = $derived(view.review);
  const reviewLoading = $derived(view.reviewLoading);
  const reviewError = $derived(view.reviewError);
  const oracleBusy = $derived(view.oracleBusy);
  const actionError = $derived(view.actionError);
  const actionStatus = $derived(view.actionStatus);

  const link = $derived(connection());
  const locked = $derived(run?.status === "decided" || run?.decision != null);
  const canOracle = $derived(actionState(run, "oracle") === "enabled");
  let origin = $state<"" | MarkOrigin>("");
  let deleting = $state<string | null>(null);
  let pendingDelete = $state<ChartMark | null>(null);
  let focus = $state<ChartFocus | null>(null);
  let focusNonce = 0;

  const labels: Labels = {
    sim_id: "Simulation",
    premise: "Premise",
    status: "Status",
    bundle: "Bundle",
    inputs: "Inputs",
    inputs_digest: "Inputs digest",
    seed: "Seed",
    criteria: "Criteria",
    data_version: "Data version",
    model_version: "Model version",
    registry_version: "Registry version",
    partition: "Partition",
    timeframe_secs: "Timeframe (s)",
    counts: "Counts",
    "counts.windows": "Windows",
    "counts.marked_windows": "Marked windows",
    "counts.human_marks": "Human marks",
    "counts.oracle_marks": "Oracle marks",
    decision: "Decision",
    "decision.decision": "Decision",
    "decision.note": "Decision note",
    "decision.decided_at_utc": "Decided",
    created_at: "Created (UTC)",
    allowed_actions: "Allowed actions",
  };

  const formatters: Formatters = {
    created_at: (value) => utc(String(value)),
    "decision.decided_at_utc": (value) => utc(String(value)),
    decision: (value) => decisionWord(value),
  };

  function decisionWord(value: unknown): string {
    if (value === null || value === undefined) {
      return "—";
    }
    if (typeof value === "object" && "decision" in value) {
      return String((value as SimulationDecision).decision);
    }
    return String(value);
  }

  function applyOrigin(): void {
    void loadMarks(simId, origin === "" ? undefined : origin);
  }

  function requestDelete(mark: ChartMark): void {
    if (locked || mark.origin !== "human" || deleting !== null) {
      return;
    }
    pendingDelete = mark;
  }

  async function confirmDelete(): Promise<void> {
    const mark = pendingDelete;
    if (mark === null) {
      return;
    }
    deleting = mark.mark_id;
    const removed = await removeMark(simId, mark.mark_id);
    deleting = null;
    if (removed) {
      pendingDelete = null;
    }
  }

  // A decision recorded in another tab closes the confirmation and any
  // half-open mark delete: marking is closed once a decision exists.
  $effect(() => {
    if (locked && pendingDelete !== null) {
      pendingDelete = null;
    }
  });

  async function jumpTo(targetChart: number, bar: number): Promise<void> {
    await openWindow(simId, targetChart);
    focusNonce += 1;
    focus = { chart: targetChart, bar, nonce: focusNonce };
  }

  async function applyWindow(candles: number, contextBars: number): Promise<void> {
    if (chart === null) {
      return;
    }
    await openWindow(simId, chart, { candles, contextBars });
  }

  onMount(() => {
    void openRun(simId);
  });

  function statusBadge(status: SimulationStatus): string {
    switch (status) {
      case "draft":
        return "";
      case "marking":
        return "warn";
      case "reviewed":
      case "checked":
      case "decided":
        return "ok";
    }
  }

  function utc(iso: string | undefined): string {
    if (iso === undefined) {
      return "—";
    }
    return iso.replace("T", " ").replace(".000Z", "Z");
  }

  function windowMarkCount(index: number): number {
    return marks.filter((mark) => mark.chart === index).length;
  }
</script>

<section class="stack" data-testid="simulation-run">
  <div class="row">
    <button onclick={onBack} aria-label="Back to simulation runs" data-testid="sim-back">
      Back
    </button>
    <h2>Simulation run</h2>
    <span class="mono" title={simId}>{shortId(simId)}</span>
    {#if run}
      <span class="badge {statusBadge(run.status)}" data-testid="sim-status">
        {run.status}
      </span>
    {/if}
  </div>
  {#if run}
    <div class="action-groups" data-testid="simulation-export">
      <div class="action-group">
        <span class="action-group-label">Export</span>
        <div class="row action-row">
          <DocumentExportAction
            kind="simulation_review"
            sourceId={run.sim_id}
            testId="simulation-export-pdf"
            errorTestId="simulation-export-error"
          />
          <button
            type="button"
            data-testid="simulation-print"
            onclick={() => printDocument()}
          >Print</button>
        </div>
        <p class="muted xs">
          Download PDF verifies the server-generated document before saving. Print opens your browser print dialog and is not the verified PDF.
        </p>
      </div>
      <div class="action-group share-group">
        <span class="action-group-label">Share</span>
        <DocumentEmailAction
          documentKind="simulation_review"
          sourceId={run.sim_id}
          label="Email review to me"
          containerTestId="simulation-email"
        />
      </div>
    </div>
  {/if}

  {#if link.state === "unreachable"}
    <div class="notice error" role="alert" data-testid="simulation-run-disconnected">
      Disconnected. The simulation run is not shown.
    </div>
  {:else if runLoading && run === null}
    <div class="notice">Loading simulation run…</div>
  {:else if runError}
    <div class="notice error" role="alert" data-testid="sim-run-error">{runError}</div>
  {:else if run === null}
    <div class="notice">The simulation run is unavailable.</div>
  {:else}
    <div class="print-only print-header" data-testid="simulation-print-header">
      <h1>QuantRule simulation review</h1>
      <p class="mono">Simulation {run.sim_id}</p>
      <p class="mono">Inputs digest {run.inputs_digest ?? "none"}</p>
      <p class="mono">Bundle {run.bundle ?? "none"}</p>
      <p><strong>Research plane — never evidence.</strong></p>
      <p>Printed from the research plane. A simulation is never evidence and has no run id or canonical digest.</p>
    </div>
    <div class="notice plane" role="note" data-testid="sim-plane-boundary">
      <strong>Research plane, never evidence.</strong>
      A simulation is a chart-first, hindsight research surface. It has no run
      id, no canonical digest, and no queue message; it never feeds a strategy
      or a run artifact.
    </div>

    <div data-testid="sim-run-meta">
      <RecordDetail
        view={VIEWS.SimulationDetail}
        value={run}
        labels={labels}
        formatters={formatters}
      />
      <RawJson value={run} label="Raw simulation run" testId="sim-run-raw" />
    </div>

    {#if locked}
      <div class="notice lock" role="status" data-testid="sim-lock">
        Marking is closed. This run has a decision.
        {#if run.decision}
          <span class="muted">Recorded {run.decision.decision}.</span>
        {/if}
      </div>
    {/if}

    {#if actionError}
      <div class="notice error" role="alert" data-testid="sim-action-error">
        {actionError}
      </div>
    {/if}
    {#if actionStatus}
      <p class="muted small" role="status" data-testid="sim-action-status">
        {actionStatus}
      </p>
    {/if}

    <div class="row">
      <h3>Windows</h3>
      <span class="badge">{windows.length}</span>
      {#if run.timeframe_secs !== null && run.timeframe_secs !== undefined}
        <span class="badge" data-testid="sim-run-timeframe">TF {run.timeframe_secs}s</span>
      {:else}
        <span class="badge" data-testid="sim-run-timeframe">TF unknown</span>
      {/if}
      <span class="muted small">The server selects the windows from the run seed.</span>
    </div>

    {#if windowsError}
      <div class="notice error" role="alert" data-testid="sim-windows-error">
        {windowsError}
      </div>
    {:else if windowsLoading && windows.length === 0}
      <div class="notice">Selecting windows…</div>
    {:else if windows.length === 0}
      <div class="notice" data-testid="sim-no-windows">
        No windows selected. The server selects windows from the run seed; reload the
        run to retry.
      </div>
    {:else}
      <div class="toolbar" data-testid="sim-windows">
        {#each windows as window (window.index)}
          <button
            class:selected={chart === window.index}
            aria-pressed={chart === window.index}
            onclick={() => void openWindow(simId, window.index)}
            data-testid={`sim-window-${window.index}`}
            data-field={`windows[${window.index}]`}
            data-value={JSON.stringify(window)}
          >
            W{window.index} · {window.start}–{window.end}
            <span class="muted small">TF {window.timeframe_secs}s · {windowMarkCount(window.index)} marks</span>
          </button>
        {/each}
      </div>

      {#if series}
        <SimulationChart
          {series}
          simulationId={simId}
          record={run}
          {marks}
          onMarksChanged={(next) => setMarks(next)}
          onMarkPosted={() => {
            void refreshRun(simId);
            void loadMarks(simId, origin === "" ? undefined : origin);
          }}
          {focus}
          title={run.premise}
          origin={origin === "" ? "all" : origin}
          onApplyWindow={(candles, contextBars) => void applyWindow(candles, contextBars)}
        />
        <p class="muted small" data-testid="simulation-cli-source">
          Source values: <span class="mono">quantrule simulation series {simId} --chart {chart ?? 0}</span>
          · Canonical export: <span class="mono">quantrule simulation chart {simId} --chart {chart ?? 0} --out window.svg</span>
        </p>
      {:else if seriesLoading}
        <div class="notice">Loading window…</div>
      {:else if seriesError}
        <div class="notice error" role="alert" data-testid="sim-series-error">
          {seriesError}
        </div>
      {:else}
        <div class="notice">Select a window to draw it.</div>
      {/if}
    {/if}

    <div class="row">
      <label>
        <span class="muted small">Mark origin</span>
        <select bind:value={origin} onchange={applyOrigin} aria-label="Mark origin filter">
          <option value="">all</option>
          <option value="human">human</option>
          <option value="oracle">oracle</option>
        </select>
      </label>
    </div>

    <SimulationMarksTable
      {marks}
      loading={marksLoading}
      error={marksError}
      record={run}
      {deleting}
      onDelete={(mark) => requestDelete(mark)}
    />

    <section class="review-block" data-testid="sim-review">
      <div class="row">
        <h3>Review</h3>
        <button
          onclick={() => void runOracle(simId)}
          disabled={oracleBusy || !canOracle}
          data-action="oracle"
          data-allowed={canOracle}
          data-testid="sim-oracle"
        >
          {oracleBusy ? "Running oracle…" : "Run oracle"}
        </button>
      </div>

      <SimulationReviewPanel
        {marks}
        loading={marksLoading}
        error={marksError}
        {review}
        {reviewLoading}
        {reviewError}
        windowIds={windows.map((window) => window.index)}
        onJump={(targetChart, bar) => void jumpTo(targetChart, bar)}
      />
    </section>

    <SimulationMetaPanel {simId} onJump={(targetChart, bar) => void jumpTo(targetChart, bar)} />

    <SimulationCheckPanel {simId} />

    <SimulationExitLab {simId} />

    <SimulationDecisionPanel {simId} />

    <ConfirmDialog
      open={pendingDelete !== null}
      title="Delete this mark?"
      message={pendingDelete === null
        ? ""
        : `Delete ${pendingDelete.mark_id} from window ${pendingDelete.chart}, bar ${pendingDelete.bar}? The server removes the record; this cannot be undone.`}
      confirmLabel="Confirm"
      busy={deleting !== null}
      error={null}
      command={unmarkSpec}
      previewValues={{
        sim_id: simId,
        mark_id: pendingDelete?.mark_id ?? "",
      }}
      onConfirm={() => void confirmDelete()}
      onCancel={() => (pendingDelete = null)}
      testId="sim-mark-delete-confirm"
    />
  {/if}
</section>

<style>
  section {
    max-width: 84rem;
    gap: 0.8rem;
  }

  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }

  .toolbar button {
    font-size: 0.8rem;
    padding: 0.35rem 0.55rem;
  }

  .toolbar button.selected {
    border-color: var(--accent);
    color: var(--accent);
  }

  .lock {
    border-color: var(--warn);
    color: var(--warn);
  }

  .plane {
    border-color: var(--accent-2);
  }

  .review-block {
    border-top: 1px solid var(--line);
    padding-top: 0.8rem;
    display: grid;
    gap: 0.6rem;
  }
</style>
