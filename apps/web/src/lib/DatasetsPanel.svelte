<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import { datasetRecord } from "./datasets";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { datasets, load, upload } from "./datasets.svelte";
  import { VIEWS } from "./generated/contract";
  import OptionForm from "./OptionForm.svelte";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { FormPayload, FormValues } from "./optionForm";
  import type { Formatters, Labels } from "./recordView";
  import { requireCommand } from "./screens";
  import type { DatasetRecord, DatasetSummary, QualityReport } from "./types";

  const view = $derived(datasets());
  const uploadSpec = requireCommand("dataset.upload");
  let uploadValues = $state<FormValues>({});
  let uploadReset = $state(0);
  let selected = $state<DatasetRecord | null>(null);
  let detailLoading = $state(false);
  let detailError = $state<string | null>(null);

  const datasetLabels: Labels = {
    data_version: "Version",
    name: "Name",
    candles: "Candles",
    first_bar: "First bar (UTC)",
    last_bar: "Last bar (UTC)",
    bytes: "Bytes",
    archived_at: "Archived",
    allowed_actions: "Allowed actions",
  };

  const datasetFormatters: Formatters = {
    data_version: (value) => version(String(value)),
    first_bar: (value) => (typeof value === "number" ? utc(value) : String(value)),
    last_bar: (value) => (typeof value === "number" ? utc(value) : String(value)),
  };

  const detailLabels: Labels = {
    summary: "Summary",
    "summary.data_version": "Data version",
    "summary.name": "Name",
    "summary.candles": "Candles",
    "summary.first_bar": "First bar (UTC)",
    "summary.last_bar": "Last bar (UTC)",
    "summary.bytes": "Bytes",
    "summary.archived_at": "Archived",
    "summary.allowed_actions": "Allowed actions",
    object_key: "Object key",
    sha256: "SHA-256",
    quality: "Quality",
    "quality.rows_read": "Rows read",
    "quality.accepted": "Accepted",
    "quality.rejected": "Rejected",
    "quality.duplicates": "Duplicates",
    "quality.out_of_order": "Out of order",
    "quality.invalid": "Invalid",
    "quality.skipped": "Skipped rows",
    created_at: "Created",
    allowed_actions: "Allowed actions",
  };

  const detailFormatters: Formatters = {
    "summary.first_bar": (value) =>
      typeof value === "number" ? utc(value) : String(value),
    "summary.last_bar": (value) =>
      typeof value === "number" ? utc(value) : String(value),
    quality: (value) => {
      if (value === null || value === undefined) {
        return "none";
      }
      const quality = value as QualityReport;
      return `${quality.accepted}/${quality.rows_read} accepted, ${quality.rejected} rejected`;
    },
  };

  const detailTestIds = { "quality.skipped": "dataset-skipped" };

  const routeState = useRecordRoute("datasets", (id) => void open(id), () => (selected = null));

  onMount(() => {
    void load();
  });

  $effect(() => {
    if (selected && !view.items.some((item) => item.data_version === selected?.summary.data_version)) {
      selected = null;
    }
  });

  async function open(dataVersion: string): Promise<void> {
    detailLoading = true;
    detailError = null;
    try {
      selected = await datasetRecord(dataVersion);
    } catch (error) {
      detailError = errorText(error);
      selected = null;
    } finally {
      detailLoading = false;
    }
  }

  function closeDetail(): void {
    selected = null;
  }

  async function submitUpload(payload: FormPayload): Promise<void> {
    const file = payload.positionals["csv-path"];
    if (!(file instanceof File) || view.uploading) {
      return;
    }
    const rawName = payload.options.name;
    const tolerant = payload.options.tolerant === true;
    await upload(
      file,
      tolerant,
      typeof rawName === "string" ? rawName.trim() : "",
    );
    uploadValues = {};
    uploadReset += 1;
  }

  function utc(seconds: number): string {
    return new Date(seconds * 1000)
      .toISOString()
      .replace("T", " ")
      .replace(".000Z", "Z");
  }

  function version(value: string): string {
    return value.length > 20 ? `${value.slice(0, 17)}…` : value;
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Datasets</h2>
    <span class="badge">{view.items.length} total</span>
    <button onclick={() => void load()} disabled={view.loading}>Refresh</button>
  </div>

  <div data-testid="dataset-upload">
    <OptionForm
      command={uploadSpec}
      bind:value={uploadValues}
      labels={{
        "csv-path": "CSV file",
        name: "Dataset name",
        tolerant: "Skip bad rows",
      }}
      placeholders={{ name: "Dataset name (optional)" }}
      submitLabel={view.uploading ? "Uploading…" : "Upload"}
      disabled={view.uploading}
      resetKey={uploadReset}
      onSubmit={(payload) => void submitUpload(payload)}
    />
  </div>

  {#if view.uploading}
    <div class="progress" role="progressbar" aria-label="Uploading"><span></span></div>
  {/if}

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.lastQuality}
    <div class="notice" role="status">
      {#if view.lastQuality.rejected > 0}
        {view.lastQuality.rejected} of {view.lastQuality.rows_read} rows skipped.
        First: line {view.lastQuality.skipped[0].line}
        ({view.lastQuality.skipped[0].reason}).
      {:else}
        All {view.lastQuality.rows_read} rows accepted.
      {/if}
    </div>
  {/if}

  {#if view.loading && view.items.length === 0}
    <div class="notice">Loading datasets…</div>
  {:else if view.items.length === 0}
    <div class="notice">No datasets. Upload a CSV.</div>
  {:else}
    <div data-testid="dataset-table">
      <RecordTable
        view={VIEWS.DatasetSummary}
        rows={view.items}
        labels={datasetLabels}
        formatters={datasetFormatters}
        rowKey={(row) => (row as DatasetSummary).data_version}
      >
        {#snippet actions(row)}
          {@const item = row as DatasetSummary}
          <button
            data-testid="dataset-detail-open"
            aria-label="Details"
            title={`Details for ${item.name}`}
            onclick={() => routeState.visited(item.data_version)}
            disabled={detailLoading}
          >
            Details
          </button>
        {/snippet}
      </RecordTable>
    </div>

    {#if detailLoading}
      <div class="notice" role="status">Loading dataset detail…</div>
    {/if}
    {#if detailError}
      <div class="notice error" role="alert">{detailError}</div>
    {/if}
    {#if selected}
      <section class="detail" data-testid="dataset-detail">
        <div class="row">
          <h3>Dataset detail</h3>
          <button onclick={closeDetail}>Close</button>
        </div>
        <RecordDetail
          view={VIEWS.DatasetRecord}
          value={selected}
          labels={detailLabels}
          formatters={detailFormatters}
          testIds={detailTestIds}
        />
        <RawJson value={selected} label="Raw dataset record" />
      </section>
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 70rem;
    gap: 0.8rem;
  }

  .progress {
    height: 4px;
    background: var(--line);
    border-radius: 999px;
    overflow: hidden;
  }

  .progress span {
    display: block;
    width: 35%;
    height: 100%;
    background: var(--accent);
    animation: slide 1s linear infinite;
  }

  @keyframes slide {
    from { transform: translateX(-100%); }
    to { transform: translateX(300%); }
  }

  @media (prefers-reduced-motion: reduce) {
    .progress span { animation: none; width: 100%; }
  }
</style>
