<script lang="ts">
  /**
   * The one reference combobox.
   *
   * A reference field names an identifier, and an identifier alone is not a
   * choice a human can make. The combobox shows the human label of every
   * choice, filters as the reader types, accepts a typed identifier, and is
   * operable from the keyboard. It refetches when the profile changes, so a
   * stale profile's choices cannot be picked under a new profile.
   */
  import { call, errorText } from "./api";
  import { listPacks, type PackSummary } from "./packs";
  import { scopeRevision } from "./profileScope.svelte";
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
  let open = $state(false);
  let typed = $state("");
  let cursor = $state(0);
  let seenRevision = $state(scopeRevision());
  let generation = 0;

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

  async function load(): Promise<void> {
    const at = generation;
    loading = true;
    try {
      const next = await choicesFor(lookup);
      if (at === generation) {
        choices = next;
        error = null;
      }
    } catch (failure) {
      if (at === generation) error = errorText(failure);
    } finally {
      if (at === generation) loading = false;
    }
  }

  $effect(() => {
    const revision = scopeRevision();
    if (revision === seenRevision) return;
    seenRevision = revision;
    generation += 1;
    choices = [];
    void load();
  });

  $effect(() => {
    void lookup;
    generation += 1;
    void load();
  });

  const listId = $derived(`lookup-${lookup}-${name}`);
  const query = $derived((typed === "" ? value : typed).toLowerCase());
  const filtered = $derived(
    query === ""
      ? choices
      : choices.filter(
          (choice) =>
            choice.value.toLowerCase().includes(query) || choice.label.toLowerCase().includes(query),
        ),
  );
  const current = $derived(choices.find((choice) => choice.value === value));

  function choose(choice: Choice): void {
    onchange?.(choice.value);
    typed = "";
    open = false;
  }

  function key(event: KeyboardEvent): void {
    if (event.key === "ArrowDown") {
      event.preventDefault();
      open = true;
      cursor = Math.min(cursor + 1, Math.max(filtered.length - 1, 0));
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      cursor = Math.max(cursor - 1, 0);
    } else if (event.key === "Enter" && open) {
      const choice = filtered[cursor];
      if (choice !== undefined) {
        event.preventDefault();
        choose(choice);
      }
    } else if (event.key === "Escape") {
      open = false;
      typed = "";
    }
  }
</script>

<label class="field">
  <span class="field-label">
    {label}
    {#if required}<span class="required" aria-hidden="true">*</span>{/if}
  </span>
  <div class="combo">
    <input
      type="text"
      role="combobox"
      {disabled}
      data-field={name}
      data-value={JSON.stringify(value)}
      aria-label={label}
      aria-expanded={open}
      aria-controls={listId}
      aria-autocomplete="list"
      aria-activedescendant={open && filtered[cursor] ? `${listId}-${cursor}` : undefined}
      required={required}
      value={open && typed !== "" ? typed : (current?.label ?? value)}
      spellcheck="false"
      onfocus={() => (open = true)}
      onblur={() => setTimeout(() => (open = false), 120)}
      oninput={(event) => {
        typed = event.currentTarget.value;
        open = true;
        cursor = 0;
        // A reference field still accepts a typed identifier: the form's value
        // follows the text until a choice is picked.
        onchange?.(typed);
      }}
      onkeydown={key}
    />
    {#if open && filtered.length > 0}
      <ul class="menu" id={listId} role="listbox" aria-label={`${label} choices`}>
        {#each filtered as choice, index (choice.value)}
          <li
            id={`${listId}-${index}`}
            role="option"
            aria-selected={choice.value === value}
            class:active={index === cursor}
            onmousedown={(event) => {
              event.preventDefault();
              choose(choice);
            }}
          >
            <span class="choice-label">{choice.label}</span>
            <span class="mono xs faint">{choice.value}</span>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
  {#if loading}
    <small class="muted small">Loading {lookup} choices…</small>
  {:else if error}
    <small class="notice error small" role="alert">{error}</small>
  {:else}
    <small class="muted small">{choices.length} {lookup} choices; type an id or pick one.</small>
  {/if}
</label>

<style>
  .field { display: grid; gap: var(--space-1); min-width: 12rem; }
  .field-label { color: var(--muted); font-size: var(--text-xs); }
  .required { color: var(--warn); margin-left: 0.15rem; }
  .combo { position: relative; }
  .menu {
    position: absolute;
    z-index: 20;
    inset-inline: 0;
    top: calc(100% + 2px);
    margin: 0;
    padding: var(--space-1);
    list-style: none;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    box-shadow: var(--shadow-2);
    max-height: 18rem;
    overflow-y: auto;
    display: grid;
    gap: 2px;
  }
  .menu li {
    display: grid;
    gap: 2px;
    padding: var(--space-2);
    border-radius: var(--radius-1);
    cursor: pointer;
  }
  .menu li.active,
  .menu li:hover {
    background: var(--surface-raised);
    outline: 1px solid var(--line-strong);
  }
  .choice-label { font-size: var(--text-sm); }
</style>
