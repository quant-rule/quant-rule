<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { onMount } from "svelte";
  import { call, errorText } from "./api";
  import { canSubmit, findConfig } from "./configs";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import ConfigDiffPanel from "./ConfigDiffPanel.svelte";
  import ConfigSections from "./ConfigSections.svelte";
  import { configs, load, submit } from "./configs.svelte";
  import ConfigSubmitCard from "./ConfigSubmitCard.svelte";
  import ConfigUploadForm from "./ConfigUploadForm.svelte";
  import { datasets, load as loadDatasets } from "./datasets.svelte";
  import { formatTimestamp } from "./format";
  import { VIEWS } from "./generated/contract";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { FormValues } from "./optionForm";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { recordId, route } from "./router.svelte";
  import { shortId } from "./runs";
  import { clampOffset, pageRows } from "./tableState";
  import type {
    ConfigDetail,
    ConfigSummary,
  } from "./types";

  let { onOpenRuns }: { onOpenRuns?: () => void } = $props();

  const view = $derived(configs());
  const data = $derived(datasets());
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  let dataVersion = $state("");
  let runValues = $state<FormValues>({});
  let submitConfigId = $state("");
  let rerunConfigId = $state<string | null>(null);
  let rerunFrom = $state<string | null>(null);
  let selected = $state<ConfigSummary | null>(null);
  let inspected = $state<ConfigDetail | null>(null);
  let inspectLoading = $state(false);
  let inspectError = $state<string | null>(null);
  let seenProfile = $state<string | null>(null);
  let seenRevision = $state(scopeRevision());
  let scopeGeneration = $state(0);
  let inspectGeneration = 0;

  let search = $state("");
  let validity = $state<"all" | "valid" | "invalid">("all");
  let pageSize = $state(50);
  let offset = $state(0);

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
    selected = null;
    inspected = null;
    inspectLoading = false;
    inspectError = null;
    search = "";
    validity = "all";
    offset = 0;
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

  function clearDetailState(): void {
    inspectGeneration += 1;
    selected = null;
    inspected = null;
    inspectLoading = false;
    inspectError = null;
  }

  const routeState = useRecordRoute("configs", (id) => open(id), clearDetailState);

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

  function closeDetail(): void {
    clearDetailState();
    routeState.cleared();
  }

  function modelArtifact(): string | null {
    const raw = runValues["model-artifact"];
    const trimmed = typeof raw === "string" ? raw.trim() : "";
    return trimmed === "" ? null : trimmed;
  }

  function submitConfig(item: ConfigSummary): void {
    if (!mutable) {
      return;
    }
    void submit(item.config_id, dataVersion, modelArtifact());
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
</script>

<section class="stack">
  <div class="row">
    <h2>Configs</h2>
    <PanelGuide panel="configs" />
    <span class="badge">{view.items.length} total</span>
    <button onclick={() => void load()} disabled={view.loading}>Refresh</button>
  </div>

  <details class="config-disclosure" open>
    <summary>Import a config bundle</summary>
    <ConfigUploadForm data-testid="config-upload" />
  </details>

  <ConfigSubmitCard bind:dataVersion bind:runValues bind:submitConfigId bind:rerunConfigId bind:rerunFrom />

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
            disabled={!canSubmit(item, dataVersion, view.submitting) || !mutable}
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
        <details class="config-disclosure">
          <summary>Compare configs (advanced)</summary>
          <ConfigDiffPanel items={view.items} />
        </details>
      {/key}
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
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

  .config-disclosure {
    border: 1px solid var(--line);
    padding: var(--space-2) var(--space-3);
    display: grid;
    gap: var(--space-2);
  }

  .config-disclosure summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-sm);
    font-weight: 600;
  }
</style>
