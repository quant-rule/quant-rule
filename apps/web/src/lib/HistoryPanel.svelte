<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import { VIEWS } from "./generated/contract";
  import { profiles } from "./profiles.svelte";
  import {
    HISTORY_KINDS,
    HISTORY_LIST_LIMIT,
    archive,
    erase,
    list,
    previewAction,
    previewText,
    type HistoryAction,
    type HistoryActionResult,
    type HistoryEntry,
    type HistoryKind,
  } from "./history";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";

  const labels: Labels = {
    kind: "Kind",
    id: "Record",
    state: "State",
    timestamp: "Timestamp (UTC)",
    archived_at: "Archived",
    bytes: "Bytes",
    allowed_actions: "Allowed actions",
  };

  const formatters: Formatters = {
    timestamp: (value) =>
      typeof value === "string" ? value.replace("T", " ") : "—",
  };

  let kind = $state<HistoryKind>("run");
  let includeArchived = $state(false);
  let limit = $state(HISTORY_LIST_LIMIT);
  let entries = $state<HistoryEntry[]>([]);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let pending = $state<string | null>(null);
  let erasing = $state<HistoryEntry | null>(null);
  let confirmation = $state("");
  let preview = $state<{
    action: HistoryAction;
    result: HistoryActionResult;
  } | null>(null);
  const active = $derived(profiles().active);
  let scope = $state<string | null>(null);
  // Every read carries the profile it started under. A profile switch bumps the
  // generation, so a slow response for the previous profile cannot restore its
  // rows under the new header.
  let generation = 0;

  $effect(() => {
    const next = active;
    if (scope === null) {
      scope = next;
      return;
    }
    if (scope !== next) {
      scope = next;
      generation += 1;
      entries = [];
      erasing = null;
      confirmation = "";
      preview = null;
      pending = null;
      error = null;
      loading = false;
      void load();
    }
  });

  async function load(): Promise<void> {
    const requested = kind;
    const requestedProfile = active;
    const request = (generation += 1);
    loading = true;
    error = null;
    try {
      const rows = await list(requested, includeArchived, limit);
      if (isStale(request, requested, requestedProfile)) {
        return;
      }
      entries = rows;
    } catch (cause) {
      if (isStale(request, requested, requestedProfile)) {
        return;
      }
      entries = [];
      error = errorText(cause);
    } finally {
      if (!isStale(request, requested, requestedProfile)) {
        loading = false;
      }
    }
  }

  function isStale(
    request: number,
    requestedKind: HistoryKind,
    requestedProfile: string,
  ): boolean {
    return (
      request !== generation ||
      requestedKind !== kind ||
      requestedProfile !== active
    );
  }

  async function selectKind(next: HistoryKind): Promise<void> {
    kind = next;
    erasing = null;
    confirmation = "";
    preview = null;
    entries = [];
    await load();
  }

  async function archiveRow(row: HistoryEntry): Promise<void> {
    const requestedProfile = active;
    pending = `archive:${row.id}`;
    error = null;
    try {
      await archive(row.kind, row.id);
      if (requestedProfile === active) {
        await load();
      }
    } catch (cause) {
      if (requestedProfile === active) {
        error = errorText(cause);
      }
    } finally {
      if (requestedProfile === active) {
        pending = null;
      }
    }
  }

  function askErase(row: HistoryEntry): void {
    erasing = row;
    confirmation = "";
  }

  async function confirmErase(): Promise<void> {
    if (erasing === null) {
      return;
    }
    const requestedProfile = active;
    pending = `erase:${erasing.id}`;
    error = null;
    try {
      await erase(erasing.kind, erasing.id, confirmation);
      if (requestedProfile !== active) {
        return;
      }
      erasing = null;
      confirmation = "";
      await load();
    } catch (cause) {
      if (requestedProfile === active) {
        error = errorText(cause);
      }
    } finally {
      if (requestedProfile === active) {
        pending = null;
      }
    }
  }

  function showPreview(action: HistoryAction, row: HistoryEntry): void {
    preview = {
      action,
      result: previewAction(action, row.kind, row.id),
    };
  }

  function canErase(row: HistoryEntry): boolean {
    return (
      row.allowed_actions.includes("erase") ||
      (row.kind === "stage" && row.allowed_actions.includes("delete"))
    );
  }

  function short(value: string): string {
    return value.length > 24 ? `${value.slice(0, 21)}…` : value;
  }

  onMount(() => {
    void load();
  });
</script>

<section class="stack">
  <div class="row">
    <h2>History</h2>
    <span class="badge">{entries.length} rows</span>
    <button onclick={() => void load()} disabled={loading}>Refresh</button>
  </div>

  <div class="row" role="tablist" aria-label="History kinds">
    {#each HISTORY_KINDS as tab (tab.id)}
      <button
        role="tab"
        aria-selected={kind === tab.id}
        class:active={kind === tab.id}
        data-testid={`history-tab-${tab.id}`}
        onclick={() => void selectKind(tab.id)}
      >
        {tab.label}
      </button>
    {/each}
  </div>

  {#if kind !== "stage"}
    <label class="row">
      <input
        type="checkbox"
        data-testid="history-include-archived"
        bind:checked={includeArchived}
        onchange={() => void load()}
        data-field="include_archived"
        data-value={JSON.stringify(includeArchived)}
      />
      Include archived
    </label>
  {/if}
  <label class="row">
    <span class="muted small">Limit</span>
    <input
      bind:value={limit}
      type="number"
      min="1"
      max="200"
      onchange={() => void load()}
      aria-label="History limit"
      class="mono"
      data-field="limit"
      data-value={JSON.stringify(limit)}
    />
  </label>

  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {/if}

  {#if preview}
    <div class="notice" data-testid="history-preview">
      <p>{previewText(preview.action, preview.result.kind, preview.result.id)}</p>
      <RecordDetail
        view={VIEWS.HistoryActionResult}
        value={preview.result}
        labels={{
          kind: "Kind",
          id: "Record",
          dry_run: "Dry run",
          bytes: "Bytes",
        }}
      />
      <p class="muted small">The preview calls nothing; the server is unchanged.</p>
    </div>
  {/if}

  {#if erasing}
    <div class="notice" role="dialog" aria-label="Confirm erase">
      <p>
        Erase <strong>{erasing.kind}</strong> <span class="mono">{erasing.id}</span>?
        This cannot be undone.
      </p>
      <label>
        Type the exact id
        <input
          class="mono"
          data-testid="history-confirm-input"
          bind:value={confirmation}
        />
      </label>
      <div class="row">
        <button
          data-testid="history-confirm-erase"
          onclick={() => void confirmErase()}
          disabled={confirmation !== erasing.id || pending !== null}
        >
          Erase
        </button>
        <button onclick={() => (erasing = null)}>Cancel</button>
      </div>
    </div>
  {/if}

  {#if loading && entries.length === 0}
    <div class="notice">Loading history…</div>
  {:else if entries.length === 0}
    <div class="notice">No {kind} records.</div>
  {:else}
    <div data-testid="history-table" aria-busy={loading}>
      <RecordTable
        view={VIEWS.HistoryRow}
        rows={entries}
        labels={labels}
        formatters={formatters}
        rowKey={(row) => {
          const entry = row as HistoryEntry;
          return entry.kind + entry.id;
        }}
      >
        {#snippet actions(row)}
          {@const entry = row as HistoryEntry}
          <div class="row actions">
            {#if entry.allowed_actions.includes("archive")}
              <button
                data-testid="history-archive"
                data-action="archive"
                data-allowed="true"
                onclick={() => void archiveRow(entry)}
                disabled={pending !== null}
                aria-label={`Archive ${entry.id}`}
              >
                Archive
              </button>
              <button
                class="ghost"
                data-testid="history-preview-archive"
                data-action="archive"
                onclick={() => showPreview("archive", entry)}
                disabled={pending !== null}
                aria-label={`Preview archive ${entry.id}`}
              >
                Preview
              </button>
            {/if}
            {#if canErase(entry)}
              <button
                data-testid="history-erase"
                data-action="erase"
                data-allowed="true"
                onclick={() => askErase(entry)}
                disabled={pending !== null}
                aria-label={`Erase ${entry.id}`}
              >
                Erase
              </button>
              <button
                class="ghost"
                data-testid="history-preview-erase"
                data-action="erase"
                onclick={() => showPreview("erase", entry)}
                disabled={pending !== null}
                aria-label={`Preview erase ${entry.id}`}
              >
                Preview
              </button>
            {/if}
            <span class="muted small" title={entry.id}>{short(entry.id)}</span>
          </div>
        {/snippet}
      </RecordTable>
    </div>
    <RawJson value={entries} label="Raw history rows" />
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .active {
    background: var(--panel);
    border-color: var(--accent);
  }

  .actions {
    justify-content: flex-end;
    gap: 0.3rem;
  }

  .actions button {
    font-size: 0.78rem;
    padding: 0.25rem 0.45rem;
  }

  .ghost {
    background: transparent;
    border-color: var(--line);
  }
</style>
