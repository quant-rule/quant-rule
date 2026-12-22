<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import { datasetRecord } from "./datasets";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { byDataVersion } from "./recordOrder";
  import { datasets, load, upload } from "./datasets.svelte";
  import { formatEpochSeconds, formatInteger, formatTimestamp } from "./format";
  import { VIEWS } from "./generated/contract";
  import { inspectCoverage } from "./inspect";
  import Dialog from "./Dialog.svelte";
  import EmptyState from "./EmptyState.svelte";
  import OptionForm from "./OptionForm.svelte";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import type { FormPayload, FormValues } from "./optionForm";
  import type { Formatters, Labels } from "./recordView";
  import { bytes as byteCount, shortId } from "./runs";
  import { requireCommand } from "./screens";
  import type { CoverageReport, DatasetRecord, DatasetSummary, QualityReport } from "./types";

  const view = $derived(datasets());
  const sortedItems = $derived([...view.items].sort(byDataVersion));
  const uploadSpec = requireCommand("dataset.upload");
  let uploadValues = $state<FormValues>({});
  let uploadReset = $state(0);
  let uploadFile = $state<File | null>(null);
  let selected = $state<DatasetRecord | null>(null);
  let detailLoading = $state(false);
  let detailError = $state<string | null>(null);

  interface RowFacts {
    loading: boolean;
    detail: DatasetRecord | null;
    coverage: CoverageReport | null;
  }

  let facts = $state<Record<string, RowFacts>>({});
  let factsFor = $state("");
  let factsGeneration = 0;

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
    "summary.data_version": (value) => shortId(String(value)),
    "summary.first_bar": (value) => formatEpochSeconds(value),
    "summary.last_bar": (value) => formatEpochSeconds(value),
    "summary.bytes": (value) => byteCount(Number(value)),
    "summary.archived_at": (value) => formatTimestamp(value),
    quality: (value) => {
      if (value === null || value === undefined) {
        return "none";
      }
      const quality = value as QualityReport;
      return `${quality.accepted}/${quality.rows_read} accepted, ${quality.rejected} rejected`;
    },
  };

  const detailTestIds = { "quality.skipped": "dataset-skipped" };

  const routeState = useRecordRoute("datasets", (id) => void open(id), closeDetail);

  let openGeneration = 0;

  onMount(() => {
    void load();
  });

  $effect(() => {
    if (selected && !view.items.some((item) => item.data_version === selected?.summary.data_version)) {
      selected = null;
    }
  });

  // Coverage and quality are two separate published reads, one pair per row.
  // The list itself already carries the identity and the count; a failed
  // secondary read leaves the row usable instead of failing the screen.
  $effect(() => {
    const items = view.items;
    const signature = items.map((item) => item.data_version).join("|");
    if (signature === factsFor) {
      return;
    }
    factsFor = signature;
    const at = ++factsGeneration;
    if (items.length === 0) {
      facts = {};
      return;
    }
    const pending: Record<string, RowFacts> = {};
    for (const item of items) {
      pending[item.data_version] = { loading: true, detail: null, coverage: null };
    }
    facts = pending;
    // Two secondary reads per row are bounded to four rows in flight so a long
    // catalog does not open a request per dataset at once.
    const queue = [...items];
    const worker = async (): Promise<void> => {
      for (;;) {
        const item = queue.shift();
        if (item === undefined || at !== factsGeneration) {
          return;
        }
        const [detail, coverage] = await Promise.allSettled([
          datasetRecord(item.data_version),
          inspectCoverage(item.data_version),
        ]);
        if (at !== factsGeneration) {
          return;
        }
        facts = {
          ...facts,
          [item.data_version]: {
            loading: false,
            detail: detail.status === "fulfilled" ? detail.value : null,
            coverage: coverage.status === "fulfilled" ? coverage.value : null,
          },
        };
      }
    };
    void Promise.all(
      Array.from({ length: Math.min(4, items.length) }, () => worker()),
    );
  });

  async function open(dataVersion: string): Promise<void> {
    const at = ++openGeneration;
    detailLoading = true;
    detailError = null;
    try {
      const [record, coverage] = await Promise.all([
        datasetRecord(dataVersion),
        inspectCoverage(dataVersion).catch(() => null),
      ]);
      if (at !== openGeneration) {
        return;
      }
      selected = record;
      const prior = facts[dataVersion];
      facts = {
        ...facts,
        [dataVersion]: {
          loading: false,
          detail: record,
          coverage: coverage ?? prior?.coverage ?? null,
        },
      };
    } catch (error) {
      if (at !== openGeneration) {
        return;
      }
      detailError = errorText(error);
      selected = null;
    } finally {
      if (at === openGeneration) {
        detailLoading = false;
      }
    }
  }

  function closeDetail(): void {
    openGeneration += 1;
    selected = null;
    detailLoading = false;
    detailError = null;
  }

  async function submitUpload(payload: FormPayload): Promise<void> {
    const file = payload.positionals["csv-path"];
    if (!(file instanceof File) || view.uploading) {
      return;
    }
    const rawName = payload.options.name;
    const tolerant = payload.options.tolerant === true;
    uploadFile = file;
    try {
      await upload(
        file,
        tolerant,
        typeof rawName === "string" ? rawName.trim() : "",
      );
      uploadValues = {};
      uploadReset += 1;
    } finally {
      uploadFile = null;
    }
  }

  function coverageOf(item: DatasetSummary): RowFacts | undefined {
    return facts[item.data_version];
  }

  function qualityText(quality: QualityReport | null): string {
    if (quality === null) {
      return "not recorded";
    }
    return `${quality.accepted}/${quality.rows_read} accepted · ${quality.rejected} rejected`;
  }

  function reasonText(reason: string): string {
    return reason.replace(/_/g, " ");
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Datasets</h2>
    <PanelGuide panel="datasets" />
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
    <div class="upload-progress" data-testid="dataset-upload-progress" role="status">
      <div class="progress" role="progressbar" aria-label="Uploading"><span></span></div>
      <p class="muted small">
        {#if uploadFile}
          Uploading {uploadFile.name} · {formatInteger(uploadFile.size)} bytes.
        {:else}
          Uploading the CSV.
        {/if}
        The gateway reads the stream and answers once with the stored record.
      </p>
    </div>
  {/if}

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.lastQuality}
    <div
      class="notice {view.lastQuality.rejected > 0 ? "warn" : "ok"}"
      role="status"
      data-testid="dataset-quality-notice"
    >
      {#if view.lastQuality.rejected > 0}
        <p>
          {view.lastQuality.rejected} of {view.lastQuality.rows_read} rows skipped.
        </p>
        <p class="muted small">
          The accepted candles are {view.lastQuality.accepted}; duplicates
          {view.lastQuality.duplicates}, out of order {view.lastQuality.out_of_order},
          invalid {view.lastQuality.invalid}.
        </p>
        {#if view.lastQuality.skipped.length > 0}
          <ul class="skipped-list">
            {#each view.lastQuality.skipped as row, index (index)}
              <li data-field={`last_quality.skipped[${index}]`}>
                line {row.line}: {reasonText(row.reason)}
              </li>
            {/each}
          </ul>
        {/if}
      {:else}
        All {view.lastQuality.rows_read} rows accepted.
      {/if}
    </div>
  {/if}

  {#if view.loading && view.items.length === 0}
    <div class="notice">Loading datasets…</div>
  {:else if view.items.length === 0}
    <EmptyState
      title="No datasets. Upload a CSV."
      description="A dataset is one OHLCV candle file. The gateway stores it by content and publishes its version, candle count, first and last bar, and bytes."
    />
    <section class="card" data-testid="dataset-csv-help">
      <h3>CSV format</h3>
      <p class="muted small">
        The header is exactly <span class="mono">date,open,high,low,close,volume</span>.
        The <span class="mono">date</span> column is a UTC timestamp; one row is one
        candle on a one-minute grid, and higher timeframes are built by the data
        engine from those stored bars.
      </p>
      <div class="table-scroll">
        <table>
          <thead><tr><th>Column</th><th>Expected value</th></tr></thead>
          <tbody>
            <tr><td class="mono">date</td><td>RFC 3339 UTC timestamp, aligned to a whole minute</td></tr>
            <tr><td class="mono">open</td><td>Decimal opening price</td></tr>
            <tr><td class="mono">high</td><td>Decimal high price</td></tr>
            <tr><td class="mono">low</td><td>Decimal low price</td></tr>
            <tr><td class="mono">close</td><td>Decimal closing price</td></tr>
            <tr><td class="mono">volume</td><td>Decimal volume (optional)</td></tr>
          </tbody>
        </table>
      </div>
      <p class="muted small">
        A strict upload rejects a bad row. A tolerant upload accepts the good rows
        and reports every skipped line below the upload form.
      </p>
    </section>
  {:else}
    <div data-testid="dataset-table">
      <div class="table-scroll">
        <table>
          <thead>
            <tr>
              <th scope="col">Dataset</th>
              <th scope="col" class="num">Candles</th>
              <th scope="col">Range (UTC)</th>
              <th scope="col" class="num">Bytes</th>
              <th scope="col">Coverage</th>
              <th scope="col">Quality</th>
              <th scope="col"><span class="visually-hidden">Actions</span></th>
            </tr>
          </thead>
          <tbody>
            {#each sortedItems as item (item.data_version)}
              {@const fact = coverageOf(item)}
              <tr>
                <td>
                  <span
                    class="mono"
                    title={item.data_version}
                    data-field="data_version"
                    data-value={JSON.stringify(item.data_version)}
                  >{shortId(item.data_version)}</span>
                  <div
                    class="dataset-name"
                    data-field="name"
                    data-value={JSON.stringify(item.name)}
                  >{item.name}</div>
                  {#if item.archived_at}
                    <span class="badge warn">archived {formatTimestamp(item.archived_at)}</span>
                  {/if}
                  <span
                    class="visually-hidden"
                    data-field="archived_at"
                    data-value={JSON.stringify(item.archived_at ?? null)}
                  >{item.archived_at ?? "none"}</span>
                  <span
                    class="visually-hidden"
                    data-field="allowed_actions"
                    data-value={JSON.stringify(item.allowed_actions ?? null)}
                  >{(item.allowed_actions ?? []).join(", ") || "none"}</span>
                </td>
                <td
                  class="num"
                  data-field="candles"
                  data-value={JSON.stringify(item.candles)}
                >{formatInteger(item.candles)}</td>
                <td class="mono">
                  <span data-field="first_bar" data-value={JSON.stringify(item.first_bar)}>
                    {formatEpochSeconds(item.first_bar)}
                  </span>
                  <span class="muted"> → </span>
                  <span data-field="last_bar" data-value={JSON.stringify(item.last_bar)}>
                    {formatEpochSeconds(item.last_bar)}
                  </span>
                </td>
                <td
                  class="num"
                  data-field="bytes"
                  data-value={JSON.stringify(item.bytes)}
                >{byteCount(item.bytes)}</td>
                <td data-field="coverage" data-value={JSON.stringify(fact?.coverage ?? null)}>
                  {#if fact?.loading}
                    <span class="muted small">loading…</span>
                  {:else if fact?.coverage}
                    <span>{fact.coverage.timeframes.length} timeframes</span>
                    {#if fact.coverage.holdout_covered}
                      <span class="badge warn">holdout</span>
                    {/if}
                    {#if fact.coverage.excluded_2023}
                      <span class="badge warn">2023</span>
                    {/if}
                  {:else}
                    <span class="muted small">not available</span>
                  {/if}
                </td>
                <td data-field="quality" data-value={JSON.stringify(fact?.detail?.quality ?? null)}>
                  {#if fact?.loading}
                    <span class="muted small">loading…</span>
                  {:else if fact?.detail?.quality}
                    <span>{qualityText(fact.detail.quality)}</span>
                  {:else if fact?.detail}
                    <span class="muted small">not recorded</span>
                  {:else}
                    <span class="muted small">not available</span>
                  {/if}
                </td>
                <td class="actions">
                  <button
                    data-testid="dataset-detail-open"
                    aria-label="Details"
                    title={`Details for ${item.name}`}
                    onclick={() => routeState.visited(item.data_version)}
                    disabled={detailLoading}
                  >
                    Details
                  </button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>

    {#if detailLoading}
      <div class="notice" role="status">Loading dataset detail…</div>
    {/if}
    {#if detailError}
      <div class="notice error" role="alert">{detailError}</div>
    {/if}
  {/if}
</section>

{#if selected}
  <Dialog
    open={true}
    title="Dataset detail"
    onClose={closeDetail}
  >
    {@const fact = facts[selected.summary.data_version]}
    <div class="dataset-detail-body" data-testid="dataset-detail">
      {#if selected.quality !== null && selected.quality.rejected > 0}
        <div class="notice warn" role="status" data-testid="dataset-quality-warning">
          {selected.quality.rejected} of {selected.quality.rows_read} stored rows were skipped; review the Quality report and the skipped lines below.
        </div>
      {/if}
      <RecordDetail
        view={VIEWS.DatasetRecord}
        value={selected}
        labels={detailLabels}
        formatters={detailFormatters}
        testIds={detailTestIds}
      />

      <section class="stack tight" data-testid="dataset-quality">
        <h4>Quality report</h4>
        {#if selected.quality === null}
          <p class="muted small">No quality report was recorded for this upload.</p>
        {:else}
          <p class="small">
            {selected.quality.accepted}/{selected.quality.rows_read} rows accepted,
            {selected.quality.rejected} rejected. Duplicates
            {selected.quality.duplicates}, out of order
            {selected.quality.out_of_order}, invalid {selected.quality.invalid}.
          </p>
          {#if selected.quality.skipped.length === 0}
            <p class="muted small">No rows were skipped.</p>
          {:else}
            <p class="muted small">
              All {selected.quality.skipped.length} skipped rows are listed in the
              Quality table above.
            </p>
          {/if}
        {/if}
      </section>

      <section class="stack tight" data-testid="dataset-coverage">
        <h4>Coverage report</h4>
        {#if fact?.coverage}
          {#if fact.coverage.holdout_covered}
            <div class="notice warn" role="status" data-testid="dataset-holdout-warning">
              The dataset overlaps the portfolio holdout (2025). Confirm a one-shot
              holdout before a portfolio run.
            </div>
          {/if}
          {#if fact.coverage.excluded_2023}
            <div class="notice warn" role="status" data-testid="dataset-2023-warning">
              The dataset overlaps 2023, which is excluded from every partition.
            </div>
          {/if}
          <p class="muted small">
            First bar {formatEpochSeconds(fact.coverage.first_bar)} · last bar
            {formatEpochSeconds(fact.coverage.last_bar)}
          </p>
          <div class="table-scroll">
            <table>
              <thead>
                <tr><th>Timeframe</th><th class="num">Bars</th><th class="num">Partial</th><th class="num">Gaps</th><th class="num">Missing</th><th class="num">Coverage</th></tr>
              </thead>
              <tbody>
                {#each fact.coverage.timeframes as frame (frame.timeframe)}
                  <tr>
                    <td>{frame.timeframe}</td>
                    <td class="num">{formatInteger(frame.bars)}</td>
                    <td class="num">{formatInteger(frame.partial_buckets)}</td>
                    <td class="num">{formatInteger(frame.gaps)}</td>
                    <td class="num">{formatInteger(frame.missing)}</td>
                    <td class="num">
                      {frame.coverage_share === null
                        ? "—"
                        : `${(frame.coverage_share * 100).toFixed(2)}%`}
                    </td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {:else}
          <p class="muted small">Coverage is not available for this dataset.</p>
        {/if}
      </section>

      <RawJson value={selected} label="Raw dataset record" />
    </div>
  </Dialog>
{/if}

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .dataset-name {
    color: var(--muted);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  td.actions {
    white-space: nowrap;
    text-align: right;
  }

  .skipped-list {
    display: grid;
    gap: var(--space-1);
    margin: var(--space-2) 0 0;
    padding-left: var(--space-4);
    font-size: var(--text-sm);
  }

  .upload-progress {
    display: grid;
    gap: var(--space-2);
  }

  .progress {
    height: 4px;
    background: var(--line);
    border-radius: var(--radius-pill);
    overflow: hidden;
  }

  .progress span {
    display: block;
    width: 35%;
    height: 100%;
    background: var(--accent);
    animation: slide 1s linear infinite;
  }

  .dataset-detail-body {
    display: grid;
    gap: var(--space-3);
    max-height: 65vh;
    overflow-y: auto;
    padding-right: var(--space-1);
  }

  @keyframes slide {
    from { transform: translateX(-100%); }
    to { transform: translateX(300%); }
  }

  @media (prefers-reduced-motion: reduce) {
    .progress span { animation: none; width: 100%; }
  }
</style>
