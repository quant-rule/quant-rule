<script lang="ts">
  import { onMount } from "svelte";
  import { call, errorText } from "./api";
  import { canSubmit, findConfig } from "./configs";
  import { configs, load, submit } from "./configs.svelte";
  import { datasets, load as loadDatasets } from "./datasets.svelte";
  import { VIEWS } from "./generated/contract";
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
  import { shortId } from "./runs";
  import { requireCommand } from "./screens";
  import type { ConfigDetail, ConfigSummary } from "./types";

  let { onOpenRuns }: { onOpenRuns?: () => void } = $props();

  const view = $derived(configs());
  const data = $derived(datasets());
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
  let scopeGeneration = 0;
  let inspectGeneration = 0;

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
        if (found !== null) selected = found;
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
        if (found !== null) selected = found;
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
    uploadName = "";
    uploadFiles = null;
    uploading = false;
    uploadError = null;
    if (profileChanged) {
      dataVersion = "";
      runValues = {};
      rerunConfigId = null;
      rerunFrom = null;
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

  const routeState = useRecordRoute("configs", (id) => open(id), () => (selected = null));

  function open(configId: string): void {
    selected = findConfig(view.items, configId);
  }

  async function inspect(configId: string): Promise<void> {
    const at = ++inspectGeneration;
    inspectLoading = true;
    inspectError = null;
    inspected = null;
    try {
      const detail = await call<ConfigDetail>(
        `/catalog/configs/${encodeURIComponent(configId)}`,
      );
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

  async function upload(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const at = scopeGeneration;
    const files = uploadFiles === null ? [] : Array.from(uploadFiles);
    if (files.length === 0) {
      uploadError = "Select the config bundle files.";
      return;
    }
    const name = uploadName.trim() === "" ? files[0]?.name ?? "config" : uploadName.trim();
    const map: Record<string, string> = {};
    for (const file of files) {
      const relative = (file as File & { webkitRelativePath?: string }).webkitRelativePath || file.name;
      map[relative] = await file.text();
    }
    if (at !== scopeGeneration) {
      return;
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
</script>

<section class="stack">
  <div class="row">
    <h2>Configs</h2>
    <span class="badge">{view.items.length} total</span>
    <button onclick={() => void load()} disabled={view.loading}>Refresh</button>
  </div>

  <form class="upload" data-testid="config-upload" onsubmit={(event) => void upload(event)}>
    <div class="row">
      <h3>Upload config bundle</h3>
      <span class="muted small">All files, including run.json, are sent as a relative-path map.</span>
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
      <button type="submit" disabled={uploading}>{uploading ? "Uploading…" : "Upload"}</button>
    </div>
    {#if uploadError}<div class="notice error" role="alert">{uploadError}</div>{/if}
  </form>

  <label class="row">
    <span class="muted small">Dataset</span>
    <select bind:value={dataVersion} aria-label="Dataset">
      {#if data.items.length === 0}
        <option value="">No datasets — upload one</option>
      {/if}
      {#each data.items as item (item.data_version)}
        <option value={item.data_version}>{item.name} · {shortId(item.data_version)}</option>
      {/each}
    </select>
  </label>

  <OptionForm
    command={runSubmitSpec}
    only={["model-artifact"]}
    bind:value={runValues}
    labels={{ "model-artifact": "Frozen model artifact" }}
    placeholders={{ "model-artifact": "sha256:… or blank for a full run" }}
    submitLabel={null}
  />

  <p class="muted small">
    {modelArtifact() === null
      ? "A full run computes the model, strategy, execution, and portfolio."
      : "The frozen model is reused; strategy, execution, and portfolio are recomputed."}
  </p>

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

  {#if view.loading && view.items.length === 0}
    <div class="notice">Loading configs…</div>
  {:else if view.items.length === 0}
    <div class="notice">No configs on the server.</div>
  {:else}
    <div data-testid="config-table">
      <RecordTable
        view={VIEWS.ConfigSummary}
        rows={view.items}
        labels={configTableLabels}
        formatters={configFormatters}
        rowKey={(row) => (row as ConfigSummary).config_id}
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

    {#if selected}
      <section class="detail" data-testid="config-detail">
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
      <section class="detail" data-testid="config-inspect">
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
        <p class="muted small">Created {inspected.created_at}; server filesystem paths are redacted.</p>
        {#each [["run", inspected.run], ["data", inspected.data], ["model", inspected.model], ["execution", inspected.execution], ["portfolio", inspected.portfolio], ["strategy", inspected.strategy]] as [label, value] (label)}
          <h4>{label}</h4>
          {#if value === null}
            <div class="notice">No {label} section.</div>
          {:else}
            <pre class="mono" data-field={`sections.${label}`}>{JSON.stringify(value, null, 2)}</pre>
          {/if}
        {/each}
        <p class="muted small">References: {inspected.references.length}</p>
        <RawJson value={inspected} label="Raw config detail" testId="config-inspect-raw" />
      </section>
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  select {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.35rem 0.6rem;
    max-width: 32rem;
  }
</style>
