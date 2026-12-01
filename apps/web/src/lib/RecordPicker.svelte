<script lang="ts">
  import { onMount } from "svelte";
  import { call, errorText } from "./api";
  import { listPacks, type PackSummary } from "./packs";
  import type { BaselineRecord } from "./research";
  import { listSignals, type ArtifactRecord } from "./signals";
  import { shortId } from "./runs";
  import type {
    ConfigSummary,
    DatasetSummary,
    RunSummary,
    StageRunDetail,
    StageRunSummary,
  } from "./types";

  let {
    lookup,
    name,
    label,
    value = "",
    required = false,
    disabled = false,
    onchange,
  }: {
    lookup: string;
    name: string;
    label: string;
    value?: string;
    required?: boolean;
    disabled?: boolean;
    onchange?: (value: string) => void;
  } = $props();

  interface Choice {
    value: string;
    label: string;
  }

  let choices = $state<Choice[]>([]);
  let loading = $state(true);
  let error = $state<string | null>(null);

  async function choicesFor(source: string): Promise<Choice[]> {
    if (source === "dataset") {
      const rows = await call<DatasetSummary[]>("/catalog/datasets");
      return rows.map((row) => ({ value: row.data_version, label: `${row.name} · ${shortId(row.data_version)}` }));
    }
    if (source === "config") {
      const rows = await call<ConfigSummary[]>("/catalog/configs");
      return rows.map((row) => ({ value: row.config_id, label: `${row.name} · ${row.config_id}` }));
    }
    if (source === "model-artifact" || source === "decisions-artifact") {
      const kind = source === "model-artifact" ? "model" : "strategy";
      const rows = await call<StageRunSummary[]>(`/stages/runs?kind=${kind}&status=succeeded&limit=50`);
      return rows
        .filter((row) => row.artifact_id !== null)
        .map((row) => ({ value: row.artifact_id ?? "", label: `${shortId(row.stage_run_id)} · ${shortId(row.artifact_id ?? "")}` }));
    }
    if (source === "stage") {
      const rows = await call<StageRunSummary[]>("/stages/runs?limit=50");
      return rows.map((row) => ({ value: row.stage_run_id, label: `${shortId(row.stage_run_id)} · ${row.kind} · ${row.state}` }));
    }
    if (source === "pack") {
      const rows = await listPacks({ state: "frozen" });
      return rows.map((row: PackSummary) => ({ value: row.pack_id, label: `${row.name} · v${row.version} · ${row.state}` }));
    }
    if (source === "baseline") {
      const rows = await call<BaselineRecord[]>("/research/baselines");
      return rows.map((row) => ({ value: row.baseline_id, label: `${row.baseline_id} · ${row.tier}` }));
    }
    if (source === "signal") {
      const rows = await listSignals(50);
      return rows.map((row: ArtifactRecord) => ({ value: row.summary.artifact_id, label: shortId(row.summary.artifact_id) }));
    }
    if (source === "run") {
      const rows = await call<RunSummary[]>("/runs?limit=50");
      return rows.map((row) => ({ value: row.run_id, label: `${shortId(row.run_id)} · ${row.status}` }));
    }
    if (source === "simulation-bundle") {
      const stages = await call<StageRunSummary[]>("/stages/runs?kind=model&status=succeeded&limit=10");
      const details = await Promise.all(
        stages.map((stage) => call<StageRunDetail>(`/stages/runs/${encodeURIComponent(stage.stage_run_id)}`)),
      );
      return details.flatMap((detail) =>
        (detail.artifact?.files ?? [])
          .filter((file) => file.name.startsWith("simulation-") && file.name.endsWith(".json"))
          .map((file) => ({ value: file.sha256, label: `${shortId(detail.stage_run_id)} · ${file.name}` })),
      );
    }
    throw new Error(`unknown lookup source ${source}`);
  }

  onMount(() => {
    void (async () => {
      try {
        choices = await choicesFor(lookup);
      } catch (failure) {
        error = errorText(failure);
      } finally {
        loading = false;
      }
    })();
  });

  const listId = $derived(`lookup-${lookup}-${name}`);

  function input(event: Event): void {
    onchange?.((event.currentTarget as HTMLInputElement).value);
  }
</script>

<label class="field">
  <span class="field-label">
    {label}
    {#if required}<span class="required" aria-hidden="true">*</span>{/if}
  </span>
  <input
    type="text"
    {disabled}
    data-field={name}
    data-value={JSON.stringify(value)}
    aria-label={label}
    required={required}
    value={value}
    list={listId}
    spellcheck="false"
    oninput={input}
  />
  <datalist id={listId}>
    {#each choices as choice (choice.value)}
      <option value={choice.value}>{choice.label}</option>
    {/each}
  </datalist>
  {#if loading}
    <small class="muted small">Loading {lookup} choices…</small>
  {:else if error}
    <small class="notice error small" role="alert">{error}</small>
  {:else}
    <small class="muted small">{choices.length} {lookup} choices; type an id or pick one.</small>
  {/if}
</label>

<style>
  .field { display: grid; gap: 0.25rem; min-width: 12rem; }
  .field-label { color: var(--muted); font-size: 0.78rem; }
  .required { color: var(--warn); margin-left: 0.15rem; }
  input { font: inherit; color: inherit; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.35rem 0.5rem; }
</style>
