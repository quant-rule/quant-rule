<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { onMount } from "svelte";
  import { call, errorText } from "./api";
  import { canSubmit, findConfig } from "./configs";
  import CommandPreview from "./CommandPreview.svelte";
  import ConfigDiffPanel from "./ConfigDiffPanel.svelte";
  import ConfigSections from "./ConfigSections.svelte";
  import { configs, load, submit } from "./configs.svelte";
  import { datasets, load as loadDatasets } from "./datasets.svelte";
  import { formatEpochSeconds, formatInteger, formatTimestamp } from "./format";
  import { VIEWS } from "./generated/contract";
  import { inspectCoverage } from "./inspect";
  import OptionForm from "./OptionForm.svelte";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { FormValues } from "./optionForm";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { recordId, route } from "./router.svelte";
  import { bytes as byteCount, shortId } from "./runs";
  import { requireCommand } from "./screens";
  import { clampOffset, pageRows } from "./tableState";
  import type {
    ConfigDetail,
    ConfigSummary,
    CoverageReport,
  } from "./types";

  let { onOpenRuns }: { onOpenRuns?: () => void } = $props();

  const view = $derived(configs());
  const data = $derived(datasets());
  const configUploadSpec = requireCommand("config.upload");
  const runSubmitSpec = requireCommand("run.submit");
  let dataVersion = $state("");
  let runValues = $state<FormValues>({});
  let selected = $state<ConfigSummary | null>(null);
  let inspected = $state<ConfigDetail | null>(null);
  let inspectLoading = $state(false);
  let inspectError = $state<string | null>(null);
  let uploadName = $state("");
  let uploadFiles = $state<FileList | null>(null);
  let uploading = $state(false);
  let uploadError = $state<string | null>(null);
  let rerunConfigId = $state<string | null>(null);
  let rerunFrom = $state<string | null>(null);
  let seenProfile = $state<string | null>(null);
  let seenRevision = $state(scopeRevision());
  let scopeGeneration = $state(0);
  let inspectGeneration = 0;

  let search = $state("");
  let validity = $state<"all" | "valid" | "invalid">("all");
  let pageSize = $state(50);
  let offset = $state(0);

  let submitConfigId = $state("");
  let submitDetail = $state<ConfigDetail | null>(null);
  let submitDetailLoading = $state(false);
  let submitDetailError = $state<string | null>(null);
  let submitGeneration = 0;

  let coverage = $state<CoverageReport | null>(null);
  let coverageLoading = $state(false);
  let coverageError = $state<string | null>(null);
  let coverageGeneration = 0;

  const filtered = $derived.by(() => {
    const query = search.trim().toLowerCase();
    return view.items.filter((item) => {
      const matchesText =
        query === "" ||
        item.name.toLowerCase().includes(query) ||
        item.config_id.toLowerCase().includes(query);
      const matchesValidity =
        validity === "all" ||
        (validity === "valid" ? item.valid : !item.valid);
      return matchesText && matchesValidity;
    });
  });
  const safeOffset = $derived(clampOffset(offset, filtered.length, pageSize));
  const page = $derived(pageRows(filtered, safeOffset, pageSize));
  const pageCount = $derived(
    filtered.length === 0 ? 0 : Math.floor((filtered.length - 1) / pageSize) + 1,
  );
  const selectedDataset = $derived(
    data.items.find((item) => item.data_version === dataVersion) ?? null,
  );
  const submitItem = $derived(findConfig(view.items, submitConfigId));
  const submitWindow = $derived(dataWindow(submitDetail));

  const configTableLabels: Labels = {
    config_id: "Config id",
    name: "Config",
    origin: "Origin",
    valid: "Validity",
    message: "Parser message",
    config_hash: "Config hash",
  };

  const configDetailLabels: Labels = {
    config_id: "Config id",
    name: "Name",
    origin: "Origin",
    valid: "Valid",
    message: "Parser message",
    config_hash: "Config hash",
  };

  const configFormatters: Formatters = {
    valid: (value) => (value === true ? "valid" : "invalid"),
    message: (value) => (value === null || value === undefined ? "none" : String(value)),
    config_hash: (value) => (value === null || value === undefined ? "none" : String(value)),
  };

  const detailFormatters: Formatters = {
    valid: (value) => (value === true ? "yes" : "no"),
    message: (value) => (value === null || value === undefined ? "none" : String(value)),
    config_hash: (value) => (value === null || value === undefined ? "none" : String(value)),
  };

  onMount(() => {
    const profile = profiles().active;
    const revision = scopeRevision();
    void (async () => {
      await loadDatasets();
      await load();
      if (profiles().active !== profile || scopeRevision() !== revision) {
        return;
      }
      const id = recordId();
      if (id !== null) {
        const found = findConfig(view.items, id);
        if (found !== null) {
          selected = found;
          submitConfigId = found.config_id;
        }
      }
      const query = route().query;
      const prefillData = query.get("data_version");
      if (
        prefillData !== null &&
        data.items.some((item) => item.data_version === prefillData)
      ) {
        dataVersion = prefillData;
      }
      const model = query.get("model_artifact");
      if (model !== null) {
        runValues = { ...runValues, "model-artifact": model };
      }
      const configId = query.get("config_id");
      if (configId !== null) {
        rerunConfigId = configId;
        rerunFrom = query.get("from");
        const found = findConfig(view.items, configId);
        if (found !== null) {
          selected = found;
          submitConfigId = found.config_id;
        }
      }
    })();
  });

  // Selecting a profile or losing the gateway clears every local selection,
  // including an inspection that is still in flight.
  $effect(() => {
    const profile = profiles().active;
    const revision = scopeRevision();
    if (profile === seenProfile && revision === seenRevision) {
      return;
    }
    const profileChanged = profile !== seenProfile;
    seenProfile = profile;
    seenRevision = revision;
    scopeGeneration += 1;
    inspectGeneration += 1;
    submitGeneration += 1;
    coverageGeneration += 1;
    selected = null;
    inspected = null;
    inspectLoading = false;
    inspectError = null;
    uploadName = "";
    uploadFiles = null;
    uploading = false;
    uploadError = null;
    search = "";
    validity = "all";
    offset = 0;
    submitDetail = null;
    submitDetailLoading = false;
    submitDetailError = null;
    coverage = null;
    coverageLoading = false;
    coverageError = null;
    if (profileChanged) {
      dataVersion = "";
      runValues = {};
      rerunConfigId = null;
      rerunFrom = null;
      submitConfigId = "";
    }
  });

  // A profile switch replaces the dataset list; the old selection must not
  // survive as the dataset a submitted run would name.
  $effect(() => {
    if (!data.items.some((item) => item.data_version === dataVersion)) {
      dataVersion = data.items[0]?.data_version ?? "";
    }
  });

  // A profile switch replaces the config rows; the open detail must not
  // survive as a config the next submission could name.
  $effect(() => {
    if (
      selected !== null &&
      !view.items.some((item) => item.config_id === selected?.config_id)
    ) {
      selected = null;
    }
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

  const routeState = useRecordRoute("configs", (id) => open(id), () => (selected = null));

  function open(configId: string): void {
    selected = findConfig(view.items, configId);
  }

  function fetchConfig(configId: string): Promise<ConfigDetail> {
    return call<ConfigDetail>(`/catalog/configs/${encodeURIComponent(configId)}`);
  }

  async function inspect(configId: string): Promise<void> {
    const at = ++inspectGeneration;
    inspectLoading = true;
    inspectError = null;
    inspected = null;
    try {
      const detail = await fetchConfig(configId);
      if (at !== inspectGeneration) {
        return;
      }
      inspected = detail;
    } catch (failure) {
      if (at !== inspectGeneration) {
        return;
      }
      inspectError = errorText(failure);
    } finally {
      if (at === inspectGeneration) {
        inspectLoading = false;
      }
    }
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

  async function upload(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const at = scopeGeneration;
    const files = uploadFiles === null ? [] : Array.from(uploadFiles);
    if (files.length === 0) {
      uploadError = "Select the config bundle files.";
      return;
    }
    const name = uploadName.trim() === "" ? files[0]?.name ?? "config" : uploadName.trim();
    const selected: Record<string, string> = {};
    for (const file of files) {
      const relative = (file as File & { webkitRelativePath?: string }).webkitRelativePath || file.name;
      selected[relative] = await file.text();
    }
    if (at !== scopeGeneration) {
      return;
    }
    // A directory picker prefixes every path with the selected folder. The
    // bundle root is the directory that holds run.json, so strip exactly that
    // prefix and keep every path below it relative to the bundle.
    const runKeys = Object.keys(selected).filter(
      (key) => key === "run.json" || key.endsWith("/run.json"),
    );
    if (runKeys.length !== 1) {
      uploadError = "A bundle must contain run.json.";
      return;
    }
    const runKey = runKeys[0]!;
    const prefix = runKey.slice(0, -"run.json".length);
    const map: Record<string, string> = {};
    for (const [key, body] of Object.entries(selected)) {
      if (prefix === "" || key.startsWith(prefix)) {
        map[key.slice(prefix.length)] = body;
      }
    }
    if (map["run.json"] === undefined) {
      uploadError = "A bundle must contain run.json.";
      return;
    }
    uploading = true;
    uploadError = null;
    try {
      await call<ConfigSummary>("/catalog/configs", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ name, files: map }),
      });
      if (at !== scopeGeneration) {
        return;
      }
      await load();
      if (at !== scopeGeneration) {
        return;
      }
      uploadName = "";
      uploadFiles = null;
      const input = document.getElementById("config-upload-files") as HTMLInputElement | null;
      if (input !== null) input.value = "";
    } catch (failure) {
      if (at === scopeGeneration) {
        uploadError = errorText(failure);
      }
    } finally {
      if (at === scopeGeneration) {
        uploading = false;
      }
    }
  }

  function closeDetail(): void {
    inspectGeneration += 1;
    selected = null;
    inspected = null;
    inspectLoading = false;
    inspectError = null;
  }

  function modelArtifact(): string | null {
    const raw = runValues["model-artifact"];
    const trimmed = typeof raw === "string" ? raw.trim() : "";
    return trimmed === "" ? null : trimmed;
  }

  function submitConfig(item: ConfigSummary): void {
    void submit(item.config_id, dataVersion, modelArtifact());
  }

  function submitSelected(): void {
    if (submitItem !== null) {
      submitConfig(submitItem);
    }
  }

  function selectValidity(next: string): void {
    validity = next === "valid" || next === "invalid" ? next : "all";
    offset = 0;
  }

  function selectPageSize(next: string): void {
    const parsed = Number(next);
    pageSize = Number.isFinite(parsed) && parsed > 0 ? parsed : 50;
    offset = 0;
  }

  function setPage(next: number): void {
    offset = Math.max(next, 0);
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

  // The native picker needs both spellings to be recognised across browsers;
  // `directory` has no Svelte type, so the action writes it on the element.
  function directoryInput(node: HTMLInputElement): { destroy: () => void } {
    node.setAttribute("webkitdirectory", "");
    node.setAttribute("directory", "");
    return {
      destroy: () => {
        node.removeAttribute("directory");
      },
    };
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Configs</h2>
    <PanelGuide panel="configs" />
    <span class="badge">{view.items.length} total</span>
    <button onclick={() => void load()} disabled={view.loading}>Refresh</button>
  </div>

  <form class="upload" data-testid="config-upload" onsubmit={(event) => void upload(event)}>
    <div class="row">
      <h3>Upload config bundle</h3>
      <span class="muted small">
        All files, including run.json, are sent as a relative-path map. Choose a
        directory to keep nested paths.
      </span>
    </div>
    <div class="row">
      <label class="row">
        <span class="muted small">Name</span>
        <input bind:value={uploadName} placeholder="config name" aria-label="Config name" />
      </label>
      <label class="row">
        <span class="muted small">Files</span>
        <input
          id="config-upload-files"
          type="file"
          multiple
          aria-label="Config bundle files"
          onchange={(event) => (uploadFiles = (event.currentTarget as HTMLInputElement).files)}
        />
      </label>
      <label class="row">
        <span class="muted small">or a directory</span>
        <input
          id="config-upload-directory"
          type="file"
          multiple
          webkitdirectory
          use:directoryInput
          aria-label="Config bundle directory"
          onchange={(event) => (uploadFiles = (event.currentTarget as HTMLInputElement).files)}
        />
      </label>
      <button type="submit" disabled={uploading}>{uploading ? "Uploading…" : "Upload"}</button>
    </div>
    <CommandPreview
      command={configUploadSpec}
      values={{ directory: "", name: uploadName.trim() }}
    />
    {#if uploadError}<div class="notice error" role="alert">{uploadError}</div>{/if}
  </form>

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
              <tr><th>Partition</th><th>Window</th><th>Overlap</th><th class="num">Days</th><th>Covered</th></tr>
            </thead>
            <tbody>
              {#each coverage.partitions as row (row.partition)}
                <tr>
                  <td>{row.partition}</td>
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
        disabled={submitItem === null || !canSubmit(submitItem, dataVersion, view.submitting)}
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
      <button type="button" onclick={() => submitConfig(rerunConfig)} disabled={!canSubmit(rerunConfig, dataVersion, view.submitting)}>
        Submit prefill
      </button>
    </div>
  {/if}

  {#if data.items.length === 0}
    <div class="notice">Upload a dataset before submitting.</div>
  {/if}

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.lastRun}
    <div class="notice row">
      <span>Run queued: <span class="mono">{shortId(view.lastRun)}</span></span>
      {#if onOpenRuns}
        <button onclick={onOpenRuns}>View runs</button>
      {/if}
    </div>
  {/if}

  <div class="row filters" data-testid="config-filters">
    <label class="search">
      <span class="muted small">Search</span>
      <input
        bind:value={search}
        aria-label="Search"
        placeholder="Name or config id"
        spellcheck="false"
        data-field="config_search"
        data-value={JSON.stringify(search)}
        oninput={() => (offset = 0)}
      />
    </label>
    <label>
      <span class="muted small">Validity</span>
      <select
        value={validity}
        aria-label="Validity"
        data-field="config_validity"
        data-value={JSON.stringify(validity)}
        onchange={(event) => selectValidity(event.currentTarget.value)}
      >
        <option value="all">All</option>
        <option value="valid">Valid</option>
        <option value="invalid">Invalid</option>
      </select>
    </label>
    <label>
      <span class="muted small">Rows per page</span>
      <select
        value={String(pageSize)}
        aria-label="Rows per page"
        data-field="config_limit"
        data-value={JSON.stringify(pageSize)}
        onchange={(event) => selectPageSize(event.currentTarget.value)}
      >
        <option value="25">25</option>
        <option value="50">50</option>
        <option value="100">100</option>
      </select>
    </label>
    <span class="badge">{filtered.length} of {view.items.length} shown</span>
  </div>

  {#if view.loading && view.items.length === 0}
    <div class="notice">Loading configs…</div>
  {:else if view.items.length === 0}
    <div class="notice">No configs on the server.</div>
  {:else}
    <div data-testid="config-table">
      <RecordTable
        view={VIEWS.ConfigSummary}
        rows={page}
        labels={configTableLabels}
        formatters={configFormatters}
        rowKey={(row) => (row as ConfigSummary).config_id}
        empty="No configs match the search and validity filter."
      >
        {#snippet actions(row)}
          {@const item = row as ConfigSummary}
          <button
            data-testid="config-detail-open"
            aria-label="Details"
            title={`Details for ${item.name}`}
            onclick={() => routeState.visited(item.config_id)}
          >
            Details
          </button>
          <button
            data-testid="config-inspect-open"
            aria-label={`Inspect ${item.name}`}
            title={`Inspect ${item.name}`}
            onclick={() => void inspect(item.config_id)}
          >
            Inspect
          </button>
          <button
            data-testid="run-submit"
            onclick={() => submitConfig(item)}
            disabled={!canSubmit(item, dataVersion, view.submitting)}
            aria-label={`Submit ${item.name}`}
            title={item.valid ? "Submit this config" : (item.message ?? "invalid config")}
          >
            {view.submitting === item.config_id ? "Submitting…" : "Submit"}
          </button>
        {/snippet}
      </RecordTable>
    </div>

    <div class="row pager" data-testid="config-pager">
      <button
        type="button"
        disabled={safeOffset === 0}
        onclick={() => setPage(safeOffset - pageSize)}
      >Previous</button>
      <span class="muted small">
        Page {pageCount === 0 ? 0 : Math.floor(safeOffset / pageSize) + 1} of {pageCount}
        · rows {filtered.length === 0 ? 0 : safeOffset + 1}–{safeOffset + page.length}
      </span>
      <button
        type="button"
        disabled={safeOffset + pageSize >= filtered.length}
        onclick={() => setPage(safeOffset + pageSize)}
      >Next</button>
    </div>

    {#if selected}
      <section class="card detail" data-testid="config-detail">
        <div class="row">
          <h3>Config detail</h3>
          <button onclick={closeDetail}>Close</button>
        </div>
        <RecordDetail
          view={VIEWS.ConfigSummary}
          value={selected}
          labels={configDetailLabels}
          formatters={detailFormatters}
        />
        <RawJson value={selected} label="Raw config record" />
      </section>
    {/if}

    {#if inspectLoading}
      <div class="notice" data-testid="config-inspect-loading">Loading the configuration sections…</div>
    {:else if inspectError}
      <div class="notice error" role="alert" data-testid="config-inspect-error">{inspectError}</div>
    {:else if inspected}
      <section class="card" data-testid="config-inspect">
        <div class="row">
          <h3>Config sections</h3>
          <button onclick={closeDetail}>Close</button>
        </div>
        <RecordDetail
          view={VIEWS.ConfigSummary}
          value={inspected.summary}
          labels={configDetailLabels}
          formatters={detailFormatters}
        />
        <p class="muted small">
          Created {formatTimestamp(inspected.created_at)}; server filesystem paths are redacted.
        </p>
        <ConfigSections detail={inspected} />
        <p class="muted small">References: {inspected.references.length}</p>
        <RawJson value={inspected} label="Raw config detail" testId="config-inspect-raw" />
      </section>
    {/if}

    {#if view.items.length > 1}
      {#key scopeGeneration}
        <ConfigDiffPanel items={view.items} />
      {/key}
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .upload input {
    min-width: 18rem;
  }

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

  .filters {
    align-items: end;
  }

  .filters .search {
    flex: 1 1 18rem;
  }

  .pager {
    align-items: center;
  }

  .detail {
    gap: var(--space-2);
  }
</style>
