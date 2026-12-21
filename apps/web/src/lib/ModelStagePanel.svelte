<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { saveArtifact } from "./artifacts";
  import { optionLimit, optionText } from "./commandFilters";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import { VIEWS } from "./generated/contract";
  import ModelEventTable from "./ModelEventTable.svelte";
  import OptionForm from "./OptionForm.svelte";
  import type { FormPayload, FormValues } from "./optionForm";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { submitted } from "./runs";
  import { requireCommand } from "./screens";
  import StageFilters from "./StageFilters.svelte";
  import { downloadStageArtifact, reportCoverage, stageShortId, downloadStageBundle } from "./stage";
  import { timeframeCode } from "./StrategyEvidence.svelte";
  import {
    cancel,
    clearSelection,
    load,
    loadEvents,
    remove,
    select,
    stages,
    submit,
  } from "./stages.svelte";
  import type {
    ArtifactRef,
    StageCoverage,
    StageKind,
    StageRunDetail,
    StageRunSummary,
    StageState,
  } from "./types";

  type StageRow = StageRunSummary & { allowed_actions?: readonly string[] };
  type StageDetailRow = StageRunDetail & { allowed_actions?: readonly string[] };

  const view = $derived(stages());
  const submitSpec = requireCommand("stage.run.model");
  const cancelSpec = requireCommand("stage.cancel");
  const deleteSpec = requireCommand("stage.delete");
  const listSpec = requireCommand("stage.list");
  const rows = $derived(
    view.items.filter((item) => item.kind === filterKind()) as StageRow[],
  );
  const detail = $derived(view.detail as StageDetailRow | null);
  let formValues = $state<FormValues>({});
  let filters = $state<FormValues>({ kind: "model" });
  let submitting = $state(false);
  let downloading = $state<string | null>(null);
  let downloadError = $state<string | null>(null);
  let saved = $state<string | null>(null);
  let bundling = $state(false);
  let busy = $state(false);
  let timeframe = $state("");
  let ladder = $state<StageCoverage[]>([]);
  let ladderLoading = $state(false);
  let ladderError = $state<string | null>(null);
  let ladderStage = $state<string | null>(null);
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

  function filterKind(values: FormValues = filters): StageKind {
    return (optionText(listSpec, values, "kind") as StageKind | undefined) ?? "model";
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

  $effect(() => {
    const current = detail;
    const id = current?.stage_run_id ?? null;
    if (id === ladderStage) {
      return;
    }
    ladderStage = id;
    ladder = [];
    ladderError = null;
    timeframe = "";
    if (current === null || current.artifact === null) {
      ladderLoading = false;
      return;
    }
    const report = current.artifact.files.find((file) => file.name === "report.json");
    if (report === undefined) {
      if (timeframe === "") timeframe = "5m";
      ladderLoading = false;
      return;
    }
    ladderLoading = true;
    void (async () => {
      try {
        const bytes = await downloadStageArtifact(current.stage_run_id, report);
        if (ladderStage !== id) {
          return;
        }
        const coverage = reportCoverage(new TextDecoder().decode(bytes));
        ladder = coverage;
        if (timeframe === "") {
          timeframe =
            coverage[0] === undefined ? "5m" : timeframeCode(coverage[0].timeframe_secs);
        }
      } catch (error) {
        if (ladderStage === id) {
          ladderError = errorText(error);
          if (timeframe === "") timeframe = "5m";
        }
      } finally {
        if (ladderStage === id) {
          ladderLoading = false;
        }
      }
    })();
  });

  async function run(payload: FormPayload): Promise<void> {
    const dataVersion = payload.positionals["data_version"];
    const configId = payload.positionals["config_id"];
    if (
      submitting ||
      typeof dataVersion !== "string" ||
      typeof configId !== "string"
    ) {
      return;
    }
    submitting = true;
    await submit(dataVersion.trim(), configId.trim());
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

  async function readEvents(): Promise<void> {
    const code = timeframe.trim();
    if (code === "") {
      return;
    }
    await loadEvents(code);
  }

  async function download(artifact: ArtifactRef): Promise<void> {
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

  function coverageShare(value: number | null): string {
    return value === null ? "—" : value.toFixed(4);
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Model stage</h2>
    <span class="badge warn">diagnostic · not evidence</span>
    <span class="badge">{rows.length} total</span>
    <button onclick={() => void loadFor()} disabled={view.loading}>Refresh</button>
  </div>

  <div class="notice warn" role="note">
    <strong>Evidence boundary.</strong> A diagnostic stage is not evidence, not a baseline,
    and not a canonical digest. It reproduces the model's published measurements for
    inspection; it does not enter research memory or authorize a claim.
  </div>

  <StageFilters
    bind:values={filters}
    busy={view.loading}
    only={["status", "limit"]}
    apply={applyFilters}
  />

  <div data-testid="stage-submit">
    <OptionForm
      command={submitSpec}
      bind:value={formValues}
      labels={{ data_version: "Data version", config_id: "Config id" }}
      placeholders={{ data_version: "sha256:…", config_id: "cfg_…" }}
      submitLabel={submitting ? "Submitting…" : "Run model stage"}
      disabled={submitting}
      onSubmit={(payload) => void run(payload)}
    />
  </div>

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.selected}
    <section class="detail stack" data-testid="stage-detail">
      <div class="row">
        <button onclick={clearSelection} aria-label="Back to stages">Back</button>
        <h3>Stage detail</h3>
        {#if detail}
          <span class="mono" title={detail.stage_run_id}>{stageShortId(detail.stage_run_id)}</span>
          <span class="badge">{detail.state}</span>
          {#if actionState(detail, "cancel") === "enabled"}
            <span class="action" data-testid="stage-cancel">
              <ActionButton
                record={detail}
                action="cancel"
                disabled={busy}
                onAction={() => (confirming = "cancel")}
              />
            </span>
          {/if}
          <span class="action" data-testid="stage-delete">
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
        <RecordDetail
          view={VIEWS.StageRunDetail}
          value={detail}
          labels={detailLabels}
          formatters={detailFormatters}
          hidden={["allowed_actions"]}
        />

        {#if detail.artifact !== null && actionState(detail, "fetch") === "enabled"}
          <h4>Artifact files</h4>
          <div class="row" data-testid="stage-fetch">
            <button
              type="button"
              data-testid="stage-fetch-all"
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
                onAction={() => void download(artifact)}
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

        <h4>Events and coverage</h4>
        <div class="row">
          <label class="stack tight">
            <span class="muted small">Event timeframe</span>
            <input
              bind:value={timeframe}
              list="stage-event-ladder"
              aria-label="Event timeframe"
              data-field="timeframe"
              data-value={JSON.stringify(timeframe)}
              class="mono"
              placeholder="Pick a published timeframe"
            />
          </label>
          <datalist id="stage-event-ladder">
            {#each ladder as row (row.timeframe_secs)}
              <option value={timeframeCode(row.timeframe_secs)}>
                {row.bars ?? "—"} bars of {row.expected_bars ?? "—"} expected
              </option>
            {/each}
          </datalist>
          <button
            data-testid="stage-events"
            onclick={() => void readEvents()}
            disabled={view.eventsLoading || timeframe.trim() === ""}
          >
            {view.eventsLoading ? "Reading…" : "Read events"}
          </button>
        </div>
        {#if ladderLoading}
          <p class="muted small">Reading the published timeframe ladder…</p>
        {:else if ladderError}
          <div class="notice error" role="alert">{ladderError}</div>
        {:else if ladder.length > 0}
          <div class="row tight" aria-label="Published timeframe ladder">
            <span class="muted small">Published ladder:</span>
            {#each ladder as row (row.timeframe_secs)}
              <button
                type="button"
                class="link"
                onclick={() => (timeframe = timeframeCode(row.timeframe_secs))}
              >
                {timeframeCode(row.timeframe_secs)}
              </button>
            {/each}
          </div>
        {:else}
          <p class="muted small">
            The stage artifact publishes no report ladder; type a ladder code such as 5m.
          </p>
        {/if}
        {#if view.eventsError}
          <div class="notice error" role="alert">{view.eventsError}</div>
        {/if}
        {#if view.events}
          <p class="muted small">
            {view.events.events.length} event(s) at {view.events.timeframe}.
          </p>
          <ModelEventTable events={view.events} />
          <h4>Coverage</h4>
          <table>
            <thead>
              <tr><th>Timeframe (s)</th><th>Bars</th><th>Expected</th><th>Coverage</th></tr>
            </thead>
            <tbody>
              {#each view.events.coverage as row, index (row.timeframe_secs)}
                <tr>
                  <td class="mono" data-field={`coverage.${index}.timeframe_secs`} data-value={JSON.stringify(row.timeframe_secs)}>
                    {row.timeframe_secs}
                  </td>
                  <td data-field={`coverage.${index}.bars`} data-value={JSON.stringify(row.bars)}>
                    {row.bars ?? "—"}
                  </td>
                  <td data-field={`coverage.${index}.expected_bars`} data-value={JSON.stringify(row.expected_bars)}>
                    {row.expected_bars ?? "—"}
                  </td>
                  <td data-field={`coverage.${index}.coverage_share`} data-value={JSON.stringify(row.coverage_share)}>
                    {coverageShare(row.coverage_share)}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
          <RawJson value={view.events} label="Raw event view" testId="stage-events-raw" />
        {/if}
      {/if}
    </section>
  {:else if view.loading && rows.length === 0}
    <div class="notice">Loading stages…</div>
  {:else if rows.length === 0}
    <div class="notice">No stage runs. Submit a model stage above.</div>
  {:else}
    <div data-testid="stage-table" aria-busy={view.loading}>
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
    testId="stage-cancel-confirm"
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
    testId="stage-delete-confirm"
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
