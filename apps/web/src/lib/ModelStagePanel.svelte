<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { saveArtifact } from "./artifacts";
  import { optionLimit, optionText } from "./commandFilters";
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
  import { downloadStageArtifact, stageShortId } from "./stage";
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
  import type { ArtifactRef, StageKind, StageRunDetail, StageRunSummary, StageState } from "./types";

  type StageRow = StageRunSummary & { allowed_actions?: readonly string[] };
  type StageDetailRow = StageRunDetail & { allowed_actions?: readonly string[] };

  const view = $derived(stages());
  const submitSpec = requireCommand("stage.run.model");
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
  let busy = $state(false);
  let timeframe = $state("5m");

  const tableLabels: Labels = {
    stage_run_id: "Stage",
    kind: "Kind",
    state: "State",
    config_id: "Config",
    submitted_at: "Submitted (UTC)",
    artifact_id: "Artifact",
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
  }

  async function destroy(): Promise<void> {
    if (detail === null || busy) {
      return;
    }
    busy = true;
    await remove(detail.stage_run_id);
    busy = false;
  }

  async function readEvents(): Promise<void> {
    await loadEvents(timeframe.trim());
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

  function coverageShare(value: number | null): string {
    return value === null ? "—" : value.toFixed(4);
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Model stage</h2>
    <span class="badge">{rows.length} total</span>
    <button onclick={() => void loadFor()} disabled={view.loading}>Refresh</button>
  </div>

  <StageFilters bind:values={filters} busy={view.loading} apply={applyFilters} />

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
                onAction={() => void stop()}
              />
            </span>
          {/if}
          <span class="action" data-testid="stage-delete">
            <ActionButton
              record={detail}
              action="delete"
              disabled={busy}
              onAction={() => void destroy()}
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
        />

        {#if detail.artifact !== null && actionState(detail, "fetch") === "enabled"}
          <h4>Artifact files</h4>
          <div class="row" data-testid="stage-fetch">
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
          <input
            bind:value={timeframe}
            aria-label="Event timeframe"
            data-field="timeframe"
            data-value={JSON.stringify(timeframe)}
            class="mono"
            placeholder="5m"
          />
          <button data-testid="stage-events" onclick={() => void readEvents()} disabled={view.eventsLoading}>
            {view.eventsLoading ? "Reading…" : "Read events"}
          </button>
        </div>
        {#if view.eventsError}
          <div class="notice error" role="alert">{view.eventsError}</div>
        {/if}
        {#if view.events}
          <p class="muted small">
            {view.events.events.length} event(s) at {view.events.timeframe}.
          </p>
          <div class="scroll">
            <table>
              <thead>
                <tr>
                  {#each view.events.columns as column (column)}<th>{column}</th>{/each}
                </tr>
              </thead>
              <tbody>
                {#each view.events.events as event, index (index)}
                  <tr>
                    {#each view.events.columns as column (column)}
                      <td class="mono" data-field={column} data-value={JSON.stringify(event[column] ?? null)}>
                        {event[column]}
                      </td>
                    {/each}
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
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
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }
  table { width: 100%; }
  .scroll { overflow-x: auto; }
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
