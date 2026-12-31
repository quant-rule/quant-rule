<script lang="ts">
  /**
   * The shared scaffold for the Model, Strategy, and Portfolio stage screens.
   *
   * It owns the filters, list/detail state, selection reset, confirmation
   * dialogs, artifact downloads, and bundle verification. Each stage panel
   * supplies its submit form, its evidence snippet, and the literal wrapper
   * elements that carry its contract test ids.
   */
  import { onMount } from "svelte";
  import type { Snippet } from "svelte";
  import { errorText } from "./api";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { saveArtifact } from "./artifacts";
  import { optionLimit, optionText } from "./commandFilters";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import { VIEWS } from "./generated/contract";
  import type { FormValues } from "./optionForm";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import { requireCommand } from "./screens";
  import StageFilters from "./StageFilters.svelte";
  import {
    STAGE_DETAIL_FORMATTERS,
    STAGE_DETAIL_LABELS,
    STAGE_PANEL_TEST_IDS,
    STAGE_TABLE_FORMATTERS,
    STAGE_TABLE_LABELS,
    type StageDetailRow,
    type StagePanelPrefix,
    type StageRow,
  } from "./stagePanel";
  import { downloadStageArtifact, downloadStageBundle, stageShortId } from "./stage";
  import { cancel, clearSelection, load, remove, select, stages } from "./stages.svelte";
  import type { ArtifactRef, StageKind, StageState } from "./types";

  let {
    kind,
    testIdPrefix,
    title,
    totalBadge = false,
    notice,
    note = null,
    backLabel,
    detailTitle,
    detailIntro = null,
    artifactHeading,
    loadingMessage,
    emptyMessage,
    extrasRequireArtifact = true,
    submitForm,
    tableFrame = null,
    detailFrame = null,
    cancelFrame = null,
    deleteFrame = null,
    fetchFrame = null,
    detailExtras,
    onOpenRecord,
    onCloseRecord,
  }: {
    kind: StageKind;
    testIdPrefix: StagePanelPrefix;
    title: string;
    totalBadge?: boolean;
    notice: string;
    note?: string | null;
    backLabel: string;
    detailTitle: string;
    detailIntro?: string | null;
    artifactHeading: string;
    loadingMessage: string;
    emptyMessage: string;
    extrasRequireArtifact?: boolean;
    submitForm: Snippet<[() => Promise<void>]>;
    tableFrame?: Snippet<[boolean, Snippet]> | null;
    detailFrame?: Snippet<[Snippet]> | null;
    cancelFrame?: Snippet<[Snippet]> | null;
    deleteFrame?: Snippet<[Snippet]> | null;
    fetchFrame?: Snippet<[Snippet]> | null;
    detailExtras: Snippet<[StageDetailRow]>;
    onOpenRecord?: (id: string) => void;
    onCloseRecord?: () => void;
  } = $props();

  const testIds = $derived(STAGE_PANEL_TEST_IDS[testIdPrefix]);
  const cancelSpec = requireCommand("stage.cancel");
  const deleteSpec = requireCommand("stage.delete");
  const listSpec = requireCommand("stage.list");
  const view = $derived(stages());
  const rows = $derived(
    view.items.filter((item) => item.kind === filterKind()) as StageRow[],
  );
  const detail = $derived(view.detail as StageDetailRow | null);

  let filters = $state<FormValues>({});
  let downloading = $state<string | null>(null);
  let downloadError = $state<string | null>(null);
  let saved = $state<string | null>(null);
  let bundling = $state(false);
  let busy = $state(false);
  let confirming = $state<"cancel" | "delete" | null>(null);

  function filterKind(values: FormValues = filters): StageKind {
    return (optionText(listSpec, values, "kind") as StageKind | undefined) ?? kind;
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

  async function stop(): Promise<void> {
    if (detail === null || busy) {
      return;
    }
    busy = true;
    await cancel(detail.stage_run_id);
    busy = false;
    confirming = null;
  }

  function openRecord(id: string): void {
    if (onOpenRecord !== undefined) {
      onOpenRecord(id);
    } else {
      void select(id);
    }
  }

  function closeRecord(): void {
    if (onCloseRecord !== undefined) {
      onCloseRecord();
    } else {
      clearSelection();
    }
  }

  async function destroy(): Promise<void> {
    if (detail === null || busy) {
      return;
    }
    busy = true;
    await remove(detail.stage_run_id);
    busy = false;
    confirming = null;
    if (stages().selected === null) {
      closeRecord();
    }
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
      const files = await downloadStageBundle(
        detail.stage_run_id,
        detail.artifact.files,
        (bytes: ArrayBuffer, name: string) => saveArtifact(bytes, name),
      );
      saved = `${files.length} artifact${files.length === 1 ? "" : "s"} matched the record and were saved with a manifest.`;
    } catch (failure) {
      downloadError = errorText(failure);
    } finally {
      bundling = false;
    }
  }
</script>

{#snippet cancelAction()}
  <ActionButton
    record={detail}
    action="cancel"
    disabled={busy}
    onAction={() => (confirming = "cancel")}
  />
{/snippet}

{#snippet deleteAction()}
  <ActionButton
    record={detail}
    action="delete"
    disabled={busy}
    onAction={() => (confirming = "delete")}
  />
{/snippet}

{#snippet artifactActions()}
  <button
    type="button"
    data-testid={testIds.fetchAll}
    disabled={bundling || downloading !== null}
    onclick={() => void downloadAll()}
  >
    {bundling ? "Checking…" : "Download all"}
  </button>
  {#each detail?.artifact?.files ?? [] as artifact (artifact.name)}
    <ActionButton
      record={detail}
      action="fetch"
      label={downloading === artifact.name ? "Checking…" : `Download ${artifact.name}`}
      disabled={downloading !== null}
      onAction={() => void read(artifact)}
    />
  {/each}
{/snippet}

{#snippet tableBody()}
  <RecordTable
    view={VIEWS.StageRunSummary}
    rows={rows}
    labels={STAGE_TABLE_LABELS}
    formatters={STAGE_TABLE_FORMATTERS}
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
        onclick={() => openRecord(item.stage_run_id)}
      >
        Open
      </button>
    {/snippet}
  </RecordTable>
{/snippet}

{#snippet detailBody()}
  <div class="row">
    <button onclick={closeRecord} aria-label={backLabel}>Back</button>
    <h3>{detailTitle}</h3>
    {#if detail}
      <span class="mono" title={detail.stage_run_id}>{stageShortId(detail.stage_run_id)}</span>
      <span class="badge">{detail.state}</span>
      {#if actionState(detail, "cancel") === "enabled"}
        {#if cancelFrame}
          {@render cancelFrame(cancelAction)}
        {:else}
          <span class="action" data-testid={testIds.cancel}>{@render cancelAction()}</span>
        {/if}
      {/if}
      {#if deleteFrame}
        {@render deleteFrame(deleteAction)}
      {:else}
        <span class="action" data-testid={testIds.delete}>{@render deleteAction()}</span>
      {/if}
    {/if}
  </div>

  {#if view.detailLoading && !detail}
    <div class="notice">Loading stage…</div>
  {:else if !detail}
    <div class="notice">The stage is unavailable.</div>
  {:else}
    {#if detailIntro !== null}
      <p class="muted small">{detailIntro}</p>
    {/if}
    <RecordDetail
      view={VIEWS.StageRunDetail}
      value={detail}
      labels={STAGE_DETAIL_LABELS}
      formatters={STAGE_DETAIL_FORMATTERS}
      hidden={["allowed_actions"]}
    />

    {#if detail.artifact !== null}
      {#if actionState(detail, "fetch") === "enabled"}
        <h4>{artifactHeading}</h4>
        {#if fetchFrame}
          {@render fetchFrame(artifactActions)}
        {:else}
          <div class="row" data-testid={testIds.fetch}>{@render artifactActions()}</div>
        {/if}
        {#if saved}
          <div class="notice small">{saved} matched the stage record and was saved.</div>
        {/if}
        {#if downloadError}
          <div class="notice error" role="alert">{downloadError}</div>
        {/if}
      {/if}
    {/if}

    {#if !extrasRequireArtifact || detail.artifact !== null}
      {@render detailExtras(detail)}
    {/if}
  {/if}
{/snippet}

<section class="stack">
  <div class="row">
    <h2>{title}</h2>
    <span class="badge warn">diagnostic · not evidence</span>
    {#if totalBadge}
      <span class="badge">{rows.length} total</span>
    {/if}
    <button onclick={() => void loadFor()} disabled={view.loading}>Refresh</button>
  </div>

  <div class="notice warn" role="note">
    <strong>Evidence boundary.</strong> {notice}
  </div>

  <StageFilters
    bind:values={filters}
    busy={view.loading}
    only={["status", "limit"]}
    apply={applyFilters}
  />
  {#if note !== null}
    <p class="muted small">{note}</p>
  {/if}

  {@render submitForm(() => loadFor())}

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.selected}
    {#if detailFrame}
      {@render detailFrame(detailBody)}
    {:else}
      <section class="detail stack" data-testid={testIds.detail}>
        {@render detailBody()}
      </section>
    {/if}
  {:else if view.loading && rows.length === 0}
    <div class="notice">{loadingMessage}</div>
  {:else if rows.length === 0}
    <div class="notice">{emptyMessage}</div>
  {:else}
    {#if tableFrame}
      {@render tableFrame(view.loading, tableBody)}
    {:else}
      <div data-testid={testIds.table} aria-busy={view.loading}>
        {@render tableBody()}
      </div>
    {/if}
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
    testId={testIds.cancelConfirm}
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
    testId={testIds.deleteConfirm}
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
