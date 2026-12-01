<script lang="ts">
  import { onMount } from "svelte";
  import { canSubmit, findConfig } from "./configs";
  import { configs, load, submit } from "./configs.svelte";
  import { datasets, load as loadDatasets } from "./datasets.svelte";
  import { VIEWS } from "./generated/contract";
  import OptionForm from "./OptionForm.svelte";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { FormValues } from "./optionForm";
  import type { Formatters, Labels } from "./recordView";
  import { recordId } from "./router.svelte";
  import { shortId } from "./runs";
  import { requireCommand } from "./screens";
  import type { ConfigSummary } from "./types";

  let { onOpenRuns }: { onOpenRuns?: () => void } = $props();

  const view = $derived(configs());
  const data = $derived(datasets());
  const runSubmitSpec = requireCommand("run.submit");
  let dataVersion = $state("");
  let runValues = $state<FormValues>({});
  let selected = $state<ConfigSummary | null>(null);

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
    void (async () => {
      await loadDatasets();
      await load();
      const id = recordId();
      if (id !== null) {
        const found = findConfig(view.items, id);
        if (found !== null) selected = found;
      }
    })();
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

  function open(configId: string): void {
    selected = findConfig(view.items, configId);
  }

  function closeDetail(): void {
    selected = null;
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
    The model is reused; strategy, execution, and portfolio are recomputed.
  </p>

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
            onclick={() => open(item.config_id)}
          >
            Details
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
