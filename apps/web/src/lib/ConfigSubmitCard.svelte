<script lang="ts">
  /**
   * The config submit card and its rerun prefill.
   *
   * It owns the selected config/dataset, coverage read, selected-config data
   * window, frozen-model input, and submit buttons; the panel keeps the route
   * prefill values bindable and owns the table row submit action.
   */
  import { call, errorText } from "./api";
  import { canSubmit, findConfig } from "./configs";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import { configs, submit } from "./configs.svelte";
  import { datasets } from "./datasets.svelte";
  import { formatEpochSeconds, formatInteger, formatTimestamp } from "./format";
  import { inspectCoverage } from "./inspect";
  import OptionForm from "./OptionForm.svelte";
  import type { FormValues } from "./optionForm";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { bytes as byteCount, shortId } from "./runs";
  import { requireCommand } from "./screens";
  import type { ConfigDetail, CoverageReport } from "./types";

  let {
    dataVersion = $bindable(""),
    runValues = $bindable<FormValues>({}),
    submitConfigId = $bindable(""),
    rerunConfigId = $bindable<string | null>(null),
    rerunFrom = $bindable<string | null>(null),
  }: {
    dataVersion?: string;
    runValues?: FormValues;
    submitConfigId?: string;
    rerunConfigId?: string | null;
    rerunFrom?: string | null;
  } = $props();

  const view = $derived(configs());
  const data = $derived(datasets());
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const runSubmitSpec = requireCommand("run.submit");

  let submitDetail = $state<ConfigDetail | null>(null);
  let submitDetailLoading = $state(false);
  let submitDetailError = $state<string | null>(null);
  let submitGeneration = 0;

  let coverage = $state<CoverageReport | null>(null);
  let coverageLoading = $state(false);
  let coverageError = $state<string | null>(null);
  let coverageGeneration = 0;

  let seenProfile = $state<string | null>(null);
  let seenRevision = $state(scopeRevision());

  const selectedDataset = $derived(
    data.items.find((item) => item.data_version === dataVersion) ?? null,
  );
  const submitItem = $derived(findConfig(view.items, submitConfigId));
  const submitWindow = $derived(dataWindow(submitDetail));

  // A profile switch or a lost gateway drops an in-flight selected-config
  // read and coverage report before either can paint under the new scope.
  $effect(() => {
    const profile = profiles().active;
    const revision = scopeRevision();
    if (profile === seenProfile && revision === seenRevision) {
      return;
    }
    seenProfile = profile;
    seenRevision = revision;
    submitGeneration += 1;
    coverageGeneration += 1;
    submitDetail = null;
    submitDetailLoading = false;
    submitDetailError = null;
    coverage = null;
    coverageLoading = false;
    coverageError = null;
  });

  // The selected dataset's published coverage is the partition context a run
  // submission names; it is re-read when the dataset changes.
  $effect(() => {
    const version = dataVersion;
    if (version === "") {
      coverage = null;
      coverageError = null;
      coverageLoading = false;
      return;
    }
    void loadCoverage(version);
  });

  // The submit card names the config's own data window before the button is
  // pressed, so the chosen config is read through the same inspect route.
  $effect(() => {
    const configId = submitConfigId;
    if (configId === "") {
      submitDetail = null;
      submitDetailError = null;
      submitDetailLoading = false;
      return;
    }
    void loadSubmitDetail(configId);
  });

  function fetchConfig(configId: string): Promise<ConfigDetail> {
    return call<ConfigDetail>(`/catalog/configs/${encodeURIComponent(configId)}`);
  }

  async function loadSubmitDetail(configId: string): Promise<void> {
    const at = ++submitGeneration;
    submitDetailLoading = true;
    submitDetailError = null;
    try {
      const detail = await fetchConfig(configId);
      if (at !== submitGeneration) {
        return;
      }
      submitDetail = detail;
    } catch (failure) {
      if (at !== submitGeneration) {
        return;
      }
      submitDetail = null;
      submitDetailError = errorText(failure);
    } finally {
      if (at === submitGeneration) {
        submitDetailLoading = false;
      }
    }
  }

  async function loadCoverage(version: string): Promise<void> {
    const at = ++coverageGeneration;
    coverageLoading = true;
    coverageError = null;
    try {
      const next = await inspectCoverage(version);
      if (at !== coverageGeneration) {
        return;
      }
      coverage = next;
    } catch (failure) {
      if (at !== coverageGeneration) {
        return;
      }
      coverage = null;
      coverageError = errorText(failure);
    } finally {
      if (at === coverageGeneration) {
        coverageLoading = false;
      }
    }
  }

  function modelArtifact(): string | null {
    const raw = runValues["model-artifact"];
    const trimmed = typeof raw === "string" ? raw.trim() : "";
    return trimmed === "" ? null : trimmed;
  }

  function submitConfig(item: { config_id: string }): void {
    if (!mutable) {
      return;
    }
    void submit(item.config_id, dataVersion, modelArtifact());
  }

  function submitSelected(): void {
    if (submitItem !== null && mutable) {
      submitConfig(submitItem);
    }
  }

  function windowValue(value: unknown): string {
    if (typeof value === "number") {
      return formatEpochSeconds(value);
    }
    return value === null || value === undefined ? "—" : String(value);
  }

  function dataWindow(detail: ConfigDetail | null): { from: string; to: string } | null {
    const raw = detail?.data;
    if (raw === null || raw === undefined || typeof raw !== "object" || Array.isArray(raw)) {
      return null;
    }
    const record = raw as Record<string, unknown>;
    if (record.from === undefined && record.to === undefined) {
      return null;
    }
    return { from: windowValue(record.from), to: windowValue(record.to) };
  }

  function overlapText(from: string | null, to: string | null): string {
    if (from === null) {
      return "—";
    }
    return `${formatTimestamp(from)}..${to === null ? "—" : formatTimestamp(to)}`;
  }
</script>

<section class="card submit-card" data-testid="config-submit">
  <div class="row">
    <h3>Submit a run</h3>
    <span class="muted small">The dataset and its published partition windows are named before submission.</span>
  </div>
  <div class="submit-grid">
    <label>
      <span class="muted small">Config</span>
      <select
        value={submitConfigId}
        aria-label="Config"
        data-field="submit_config_id"
        data-value={JSON.stringify(submitConfigId)}
        onchange={(event) => {
          submitConfigId = event.currentTarget.value;
          submitDetail = null;
          submitDetailError = null;
        }}
      >
        <option value="">Select a config…</option>
        {#each view.items as item (item.config_id)}
          <option value={item.config_id} disabled={!item.valid}>
            {item.name} · {item.config_id}{item.valid ? "" : " (invalid)"}
          </option>
        {/each}
      </select>
    </label>
    <label>
      <span class="muted small">Dataset</span>
      <select
        value={dataVersion}
        aria-label="Dataset"
        data-field="submit_data_version"
        data-value={JSON.stringify(dataVersion)}
        onchange={(event) => {
          dataVersion = event.currentTarget.value;
          coverage = null;
          coverageError = null;
        }}
      >
        {#if data.items.length === 0}
          <option value="">No datasets — upload one</option>
        {/if}
        {#each data.items as item (item.data_version)}
          <option value={item.data_version}>{item.name} · {shortId(item.data_version)}</option>
        {/each}
      </select>
    </label>
  </div>

  <div class="submit-context" data-testid="config-submit-context">
    {#if selectedDataset}
      <p>
        Dataset <span class="mono">{selectedDataset.name}</span>
        · <span class="mono">{shortId(selectedDataset.data_version)}</span>
        · {formatInteger(selectedDataset.candles)} candles
        · {byteCount(selectedDataset.bytes)}
      </p>
      <p class="muted small">
        First bar {formatEpochSeconds(selectedDataset.first_bar)} · last bar
        {formatEpochSeconds(selectedDataset.last_bar)}
      </p>
    {:else}
      <p class="muted small">No dataset selected.</p>
    {/if}

    {#if submitConfigId !== ""}
      {#if submitDetailLoading}
        <p class="muted small" role="status">Reading the selected config…</p>
      {:else if submitDetailError}
        <p class="notice error small" role="alert">{submitDetailError}</p>
      {:else if submitWindow}
        <p>
          Config data window:
          <span class="mono">{submitWindow.from}..{submitWindow.to}</span>
        </p>
      {:else if submitDetail}
        <p class="muted small">The selected config publishes no data window.</p>
      {/if}
    {/if}

    <h4>Partitions</h4>
    {#if coverageLoading}
      <p class="muted small" role="status">Reading coverage…</p>
    {:else if coverage}
      <div class="table-scroll" data-testid="config-submit-partitions">
        <table>
          <thead>
            <tr><th>Partition</th><th>Instruments</th><th>Window</th><th>Overlap</th><th class="num">Days</th><th>Covered</th></tr>
          </thead>
          <tbody>
            {#each coverage.partitions as row (row.partition)}
              <tr>
                <td>{row.partition}</td>
                <td class="mono" data-field="instruments">{row.instruments.length === 0 ? "—" : row.instruments.join(", ")}</td>
                <td class="mono">{row.from}..{row.to}</td>
                <td class="mono">{overlapText(row.overlap_from, row.overlap_to)}</td>
                <td class="num">{formatInteger(row.overlap_days)}</td>
                <td>
                  <span class="badge {row.covered ? "ok" : ""}">
                    {row.covered ? "covered" : "outside"}
                  </span>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else if coverageError}
      <p class="notice warn small" role="status">
        Coverage is unavailable for this dataset: {coverageError}
      </p>
    {:else}
      <p class="muted small">Select a dataset to read its partition coverage.</p>
    {/if}
  </div>

  <div class="row">
    <button
      type="button"
      class="primary"
      data-testid="run-submit-selected"
      disabled={submitItem === null || !canSubmit(submitItem, dataVersion, view.submitting) || !mutable}
      onclick={submitSelected}
    >
      {view.submitting !== null && view.submitting === submitConfigId
        ? "Submitting…"
        : "Submit selected config"}
    </button>
    {#if submitItem === null}
      <span class="muted small">Pick a valid config to submit.</span>
    {:else if !submitItem.valid}
      <span class="muted small">{submitItem.message ?? "The config is invalid."}</span>
    {/if}
  </div>

  <OptionForm
    command={runSubmitSpec}
    only={["model-artifact"]}
    bind:value={runValues}
    labels={{ "model-artifact": "Frozen model artifact" }}
    placeholders={{ "model-artifact": "sha256:… or blank for a full run" }}
    previewValues={{ data_version: dataVersion, config_id: submitConfigId }}
    submitLabel={null}
  />

  <p class="muted small">
    {modelArtifact() === null
      ? "A full run computes the model, strategy, execution, and portfolio."
      : "The frozen model is reused; strategy, execution, and portfolio are recomputed."}
  </p>
</section>

{#if rerunConfigId !== null && findConfig(view.items, rerunConfigId) !== null}
  {@const rerunConfig = findConfig(view.items, rerunConfigId)!}
  <div class="notice row" data-testid="rerun-prefill">
    <span>Prefilled from <span class="mono">{rerunFrom ?? "a previous run"}</span>: {rerunConfig.name} ({rerunConfig.config_id})</span>
    <button type="button" onclick={() => submitConfig(rerunConfig)} disabled={!canSubmit(rerunConfig, dataVersion, view.submitting) || !mutable}>
      Submit prefill
    </button>
  </div>
{/if}

<style>
  .submit-card {
    gap: var(--space-3);
  }

  .submit-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(18rem, 1fr));
    gap: var(--space-3);
  }

  .submit-context {
    display: grid;
    gap: var(--space-2);
  }
</style>
