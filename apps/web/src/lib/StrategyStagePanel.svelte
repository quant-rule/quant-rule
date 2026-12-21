<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { saveArtifact } from "./artifacts";
  import { optionLimit, optionText } from "./commandFilters";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import { VIEWS } from "./generated/contract";
  import OptionForm from "./OptionForm.svelte";
  import type { FormPayload, FormValues } from "./optionForm";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { submitted } from "./runs";
  import { requireCommand } from "./screens";
  import StageFilters from "./StageFilters.svelte";
  import StrategyDecisionExplanation from "./StrategyDecisionExplanation.svelte";
  import { evidenceSummary, structuredSummary } from "./StrategyEvidence.svelte";
  import {
    downloadStageArtifact,
    downloadStageBundle,
    stageShortId,
  } from "./stage";
  import {
    cancel,
    clearSelection,
    explain,
    load,
    remove,
    select,
    stages,
    submitStrategy,
  } from "./stages.svelte";
  import type {
    ArtifactRef,
    StageDecision,
    StageKind,
    StageRunDetail,
    StageRunSummary,
    StageState,
  } from "./types";

  type StageRow = StageRunSummary & { allowed_actions?: readonly string[] };
  type StageDetailRow = StageRunDetail & { allowed_actions?: readonly string[] };

  const view = $derived(stages());
  const submitSpec = requireCommand("stage.run.strategy");
  const cancelSpec = requireCommand("stage.cancel");
  const deleteSpec = requireCommand("stage.delete");
  const listSpec = requireCommand("stage.list");
  const rows = $derived(
    view.items.filter((item) => item.kind === filterKind()) as StageRow[],
  );
  const detail = $derived(view.detail as StageDetailRow | null);
  let formValues = $state<FormValues>({});
  let filters = $state<FormValues>({ kind: "strategy" });
  let submitting = $state(false);
  let downloading = $state<string | null>(null);
  let downloadError = $state<string | null>(null);
  let saved = $state<string | null>(null);
  let bundling = $state(false);
  let busy = $state(false);
  let bar = $state(0);
  let confirming = $state<"cancel" | "delete" | null>(null);

  const tableLabels: Labels = {
    stage_run_id: "Stage",
    kind: "Kind",
    state: "State",
    config_id: "Config",
    submitted_at: "Submitted (UTC)",
    artifact_id: "Artifact",
    cited: "Cited",
    evidence: "Evidence",
    allowed_actions: "Allowed actions",
  };

  const tableFormatters: Formatters = {
    stage_run_id: (value) => stageShortId(String(value)),
    submitted_at: (value) => submitted(String(value)),
    artifact_id: (value) =>
      value === null || value === undefined ? "none" : stageShortId(String(value)),
  };

  const detailLabels: Labels = {
    stage_run_id: "Stage",
    kind: "Kind",
    state: "State",
    owner: "Owner",
    config_id: "Config",
    input: "Input",
    "input.kind": "Input kind",
    "input.data_version": "Data version",
    "input.model_artifact_id": "Model artifact",
    "input.decisions_artifact_id": "Decisions artifact",
    provenance: "Provenance",
    "provenance.data_version": "Data version",
    "provenance.config_hash": "Config hash",
    "provenance.model_version": "Model version",
    "provenance.image_digest": "Image digest",
    artifact: "Artifact",
    "artifact.artifact_id": "Artifact id",
    "artifact.files": "Files",
    submitted_at: "Submitted (UTC)",
    error: "Error",
    attempts: "Attempts",
    cited: "Cited",
    evidence: "Evidence",
    allowed_actions: "Allowed actions",
  };

  const detailFormatters: Formatters = {
    submitted_at: (value) => submitted(String(value)),
    error: (value) => (value === null || value === undefined ? "none" : String(value)),
  };

  const decisionLabels: Labels = {
    schema: "Schema",
    timeframe_secs: "Timeframe (s)",
    bar_index: "Bar",
    open_time: "Open (UTC)",
    evidence: "Evidence",
    available_bar_index: "Available bar",
    position_before: "Before",
    position_after: "After",
    decision: "Decision",
    side: "Side",
    reason: "Reason",
    intent: "Intent",
    atr14: "ATR 14",
  };

  const decisionFormatters: Formatters = {
    open_time: (value) => openTime(value as number | undefined),
    evidence: (value) => evidenceSummary(value),
    intent: (value) => structuredSummary(value),
  };

  function filterKind(values: FormValues = filters): StageKind {
    return (optionText(listSpec, values, "kind") as StageKind | undefined) ?? "strategy";
  }

  function loadFor(values: FormValues = filters): Promise<void> {
    const status = optionText(listSpec, values, "status") as StageState | undefined;
    return load({
      kind: filterKind(values),
      ...(status === undefined ? {} : { status }),
      limit: optionLimit(listSpec, values),
    });
  }

  function applyFilters(values: FormValues): void {
    void loadFor(values);
  }

  onMount(() => {
    void loadFor();
  });

  async function run(payload: FormPayload): Promise<void> {
    const modelArtifact = payload.positionals["model_artifact_id"];
    const configId = payload.positionals["config_id"];
    if (
      submitting ||
      typeof modelArtifact !== "string" ||
      typeof configId !== "string"
    ) {
      return;
    }
    submitting = true;
    await submitStrategy(modelArtifact.trim(), configId.trim());
    await loadFor();
    submitting = false;
  }

  async function stop(): Promise<void> {
    if (detail === null || busy) {
      return;
    }
    busy = true;
    await cancel(detail.stage_run_id);
    busy = false;
    confirming = null;
  }

  async function destroy(): Promise<void> {
    if (detail === null || busy) {
      return;
    }
    busy = true;
    await remove(detail.stage_run_id);
    busy = false;
    confirming = null;
  }

  async function read(artifact: ArtifactRef): Promise<void> {
    if (detail === null) {
      return;
    }
    downloading = artifact.name;
    downloadError = null;
    saved = null;
    try {
      const bytes = await downloadStageArtifact(detail.stage_run_id, artifact);
      saveArtifact(bytes, artifact.name);
      saved = artifact.name;
    } catch (error) {
      downloadError = errorText(error);
    } finally {
      downloading = null;
    }
  }

  /** Verify and save every artifact with a manifest, or abort on a mismatch. */
  async function downloadAll(): Promise<void> {
    if (detail === null || detail.artifact === null) {
      return;
    }
    bundling = true;
    downloadError = null;
    saved = null;
    try {
      const files = await downloadStageBundle(detail.stage_run_id, detail.artifact.files, (bytes: ArrayBuffer, name: string) =>
        saveArtifact(bytes, name),
      );
      saved = `${files.length} artifact${files.length === 1 ? "" : "s"} matched the record and were saved with a manifest.`;
    } catch (failure) {
      downloadError = errorText(failure);
    } finally {
      bundling = false;
    }
  }

  async function explainBar(): Promise<void> {
    if (detail === null) {
      return;
    }
    await explain(detail.stage_run_id, bar);
  }

  function openTime(value: number | undefined): string {
    if (value === undefined || !Number.isFinite(value)) {
      return "—";
    }
    return new Date(value * 1_000).toISOString().replace("T", " ").replace(".000Z", "Z");
  }

</script>

<section class="stack">
  <div class="row">
    <h2>Strategy stage</h2>
    <span class="badge warn">diagnostic · not evidence</span>
    <button onclick={() => void loadFor()} disabled={view.loading}>Refresh</button>
  </div>

  <div class="notice warn" role="note">
    <strong>Evidence boundary.</strong> A diagnostic stage is not evidence, not a baseline,
    and not a canonical digest. This stage replays a frozen decisions artifact for
    inspection; it does not enter research memory or authorize a claim.
  </div>

  <StageFilters
    bind:values={filters}
    busy={view.loading}
    only={["status", "limit"]}
    apply={applyFilters}
  />
  <p class="muted small">
    The standalone strategy simulates its own position. It never reads execution
    feedback, fills, cash, P&amp;L, exposure, or drawdown. No P&amp;L is published here.
  </p>

  <div data-testid="strategy-submit">
    <OptionForm
      command={submitSpec}
      bind:value={formValues}
      labels={{ model_artifact_id: "Model artifact id", config_id: "Config id" }}
      placeholders={{ model_artifact_id: "sha256:…", config_id: "cfg_…" }}
      submitLabel={submitting ? "Submitting…" : "Run strategy stage"}
      disabled={submitting}
      onSubmit={(payload) => void run(payload)}
    />
  </div>

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.selected}
    <section class="detail stack" data-testid="strategy-detail">
      <div class="row">
        <button onclick={clearSelection} aria-label="Back to strategies">Back</button>
        <h3>Strategy detail</h3>
        {#if detail}
          <span class="mono" title={detail.stage_run_id}>{stageShortId(detail.stage_run_id)}</span>
          <span class="badge">{detail.state}</span>
          {#if actionState(detail, "cancel") === "enabled"}
            <span class="action" data-testid="strategy-cancel">
              <ActionButton
                record={detail}
                action="cancel"
                disabled={busy}
                onAction={() => (confirming = "cancel")}
              />
            </span>
          {/if}
          <span class="action" data-testid="strategy-delete">
            <ActionButton
              record={detail}
              action="delete"
              disabled={busy}
              onAction={() => (confirming = "delete")}
            />
          </span>
        {/if}
      </div>

      {#if view.detailLoading && !detail}
        <div class="notice">Loading stage…</div>
      {:else if !detail}
        <div class="notice">The stage is unavailable.</div>
      {:else}
        <p class="muted small">No P&amp;L and no execution feedback.</p>
        <RecordDetail
          view={VIEWS.StageRunDetail}
          value={detail}
          labels={detailLabels}
          formatters={detailFormatters}
          hidden={["allowed_actions"]}
        />

        {#if detail.artifact !== null}
          {#if actionState(detail, "fetch") === "enabled"}
            <h4>Decision bundle</h4>
            <div class="row" data-testid="strategy-fetch">
            <button
              type="button"
              data-testid="strategy-fetch-all"
              disabled={bundling || downloading !== null}
              onclick={() => void downloadAll()}
            >
              {bundling ? "Checking…" : "Download all"}
            </button>
              {#each detail.artifact.files as artifact (artifact.name)}
                <ActionButton
                  record={detail}
                  action="fetch"
                  label={downloading === artifact.name
                    ? "Checking…"
                    : `Download ${artifact.name}`}
                  disabled={downloading !== null}
                  onAction={() => void read(artifact)}
                />
              {/each}
            </div>
            {#if saved}
              <div class="notice small">{saved} matched the stage record and was saved.</div>
            {/if}
            {#if downloadError}
              <div class="notice error" role="alert">{downloadError}</div>
            {/if}
          {/if}

          {#if detail.kind === "strategy"}
            <h4>Published decisions</h4>
            {#if view.decisionsLoading}
              <div class="notice">Reading decisions…</div>
            {:else if view.decisionsError}
              <div class="notice error" role="alert">{view.decisionsError}</div>
            {:else if view.decisions.length === 0}
              <div class="notice">No decision records.</div>
            {:else}
              <div data-testid="strategy-decisions">
                <RecordTable
                  view={VIEWS.StageDecision}
                  rows={view.decisions}
                  labels={decisionLabels}
                  formatters={decisionFormatters}
                  rowKey={(row) => String((row as StageDecision).bar_index)}
                  visibleColumns={[
                    "timeframe_secs",
                    "bar_index",
                    "open_time",
                    "available_bar_index",
                    "position_before",
                    "position_after",
                    "decision",
                    "side",
                    "reason",
                    "atr14",
                    "evidence",
                    "intent",
                  ]}
                />
              </div>
            {/if}

            <h4>Explain one bar</h4>
            <div class="row">
              <input
                bind:value={bar}
                type="number"
                min="0"
                aria-label="Decision bar"
                data-field="bar"
                data-value={JSON.stringify(bar)}
                class="mono"
              />
              <button data-testid="strategy-explain" onclick={() => void explainBar()} disabled={view.explainLoading}>
                {view.explainLoading ? "Reading…" : "Explain bar"}
              </button>
            </div>
            {#if view.explainError}
              <div class="notice error" role="alert">{view.explainError}</div>
            {/if}
            {#if view.explain}
              <StrategyDecisionExplanation decision={view.explain} />
              <RawJson value={view.explain} label="Raw decision record" testId="strategy-explain-raw" />
            {/if}
          {/if}
        {/if}
      {/if}
    </section>
  {:else if view.loading && rows.length === 0}
    <div class="notice">Loading strategy stages…</div>
  {:else if rows.length === 0}
    <div class="notice">No strategy stages. Submit one above.</div>
  {:else}
    <div data-testid="strategy-table" aria-busy={view.loading}>
      <RecordTable
        view={VIEWS.StageRunSummary}
        rows={rows}
        labels={tableLabels}
        formatters={tableFormatters}
        rowKey={(row) => (row as StageRow).stage_run_id}
        visibleColumns={[
          "stage_run_id",
          "kind",
          "state",
          "config_id",
          "submitted_at",
          "artifact_id",
          "evidence",
        ]}
      >
        {#snippet actions(row)}
          {@const item = row as StageRow}
          <button
            class="link"
            aria-label={`Open ${item.stage_run_id}`}
            onclick={() => void select(item.stage_run_id)}
          >
            Open
          </button>
        {/snippet}
      </RecordTable>
    </div>
  {/if}

  <ConfirmDialog
    open={confirming === "cancel"}
    title="Cancel this stage?"
    message={`Cancel ${detail === null ? "this stage" : stageShortId(detail.stage_run_id)}? The run stops, and any published artifact stays readable.`}
    confirmLabel="Stop stage"
    danger={false}
    busy={busy}
    command={cancelSpec}
    previewValues={{ stage_run_id: detail?.stage_run_id ?? "" }}
    onConfirm={() => void stop()}
    onCancel={() => (confirming = null)}
    testId="strategy-cancel-confirm"
  />
  <ConfirmDialog
    open={confirming === "delete"}
    title="Delete this stage?"
    message={`Delete ${detail === null ? "this stage" : stageShortId(detail.stage_run_id)}? Its record and artifact files are removed, and this cannot be undone.`}
    confirmLabel="Delete stage"
    busy={busy}
    command={deleteSpec}
    previewValues={{ stage_run_id: detail?.stage_run_id ?? "" }}
    onConfirm={() => void destroy()}
    onCancel={() => (confirming = null)}
    testId="strategy-delete-confirm"
  />
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }
  .action { display: inline-flex; }
  .link {
    background: transparent;
    border: none;
    padding: 0;
    color: var(--accent);
    font-family: var(--mono);
    cursor: pointer;
  }
</style>
