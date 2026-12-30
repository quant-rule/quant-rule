<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { errorText } from "./api";
  import type { Section } from "./capabilities";
  import { normalizedLimit } from "./commandFilters";
  import { connection } from "./connection.svelte";
  import { canMutate, connectionUsable } from "./connection";
  import { VIEWS, commandById } from "./generated/contract";
  import HistoryTabs from "./HistoryTabs.svelte";
  import {
    HISTORY_KINDS,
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
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { navigate } from "./router.svelte";
  import { bytes } from "./runs";
  import CommandPreview from "./CommandPreview.svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import Dialog from "./Dialog.svelte";
  import { requireCommand } from "./screens";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";

  const RECORD_SECTIONS: Readonly<Record<HistoryKind, Section>> = {
    run: "runs",
    stage: "workbench",
    research: "research",
    simulation: "simulation",
    dataset: "datasets",
  };
  const archiveSpec = requireCommand("history.archive");
  const eraseSpec = requireCommand("history.erase");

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
    bytes: (value) => {
      if (value === null || value === undefined) return "—";
      const count = Number(value);
      return Number.isFinite(count) ? bytes(count) : "—";
    },
  };

  let kind = $state<HistoryKind>("run");
  let includeArchived = $state(false);
  let limit = $state<number | string>("");
  let entries = $state<HistoryEntry[]>([]);
  let query = $state("");
  let loading = $state(false);
  let error = $state<string | null>(null);
  let pending = $state<string | null>(null);
  let erasing = $state<HistoryEntry | null>(null);
  let archiving = $state<HistoryEntry | null>(null);
  let archiveError = $state<string | null>(null);
  let eraseError = $state<string | null>(null);
  let confirmation = $state("");
  let confirmInput = $state<HTMLInputElement | null>(null);
  let preview = $state<{
    action: HistoryAction;
    result: HistoryActionResult;
  } | null>(null);
  const active = $derived(profiles().active);
  const revision = $derived(scopeRevision());
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const readable = $derived(connectionUsable(link.state));
  const filteredEntries = $derived.by(() => {
    const needle = query.trim().toLowerCase();
    if (needle === "") return entries;
    return entries.filter((entry) =>
      `${entry.id} ${entry.kind} ${entry.state} ${entry.timestamp} ${entry.archived_at ?? ""}`
        .toLowerCase()
        .includes(needle),
    );
  });
  let seenScope = "";
  // Every read carries the profile and scope revision it started under. A
  // profile switch, a lost gateway, or a contract loss bumps the generation,
  // so a slow response for the previous scope cannot restore its rows.
  let generation = 0;

  $effect(() => {
    const scope = `${active}:${revision}:${link.state}`;
    if (scope === seenScope) {
      return;
    }
    seenScope = scope;
    generation += 1;
    entries = [];
    erasing = null;
    archiving = null;
    archiveError = null;
    eraseError = null;
    confirmation = "";
    preview = null;
    pending = null;
    error = null;
    loading = false;
    if (connectionUsable(link.state)) {
      void load();
    }
  });

  $effect(() => {
    if (erasing === null) return;
    const timer = window.setTimeout(() => confirmInput?.focus(), 0);
    return () => window.clearTimeout(timer);
  });

  async function load(): Promise<void> {
    if (!connectionUsable(link.state)) {
      return;
    }
    const requested = kind;
    const requestedProfile = active;
    const requestedRevision = revision;
    const request = (generation += 1);
    const requestedLimit =
      limit === "" || limit === null
        ? undefined
        : normalizedLimit(commandById("history.list"), limit);
    loading = true;
    error = null;
    try {
      const rows = await list(requested, includeArchived, requestedLimit);
      if (isStale(request, requested, requestedProfile, requestedRevision)) {
        return;
      }
      entries = rows;
    } catch (cause) {
      if (isStale(request, requested, requestedProfile, requestedRevision)) {
        return;
      }
      entries = [];
      error = errorText(cause);
    } finally {
      if (!isStale(request, requested, requestedProfile, requestedRevision)) {
        loading = false;
      }
    }
  }

  function isStale(
    request: number,
    requestedKind: HistoryKind,
    requestedProfile: string,
    requestedRevision: number,
  ): boolean {
    return (
      request !== generation ||
      requestedKind !== kind ||
      requestedProfile !== active ||
      requestedRevision !== revision ||
      !connectionUsable(link.state)
    );
  }

  async function selectKind(next: HistoryKind): Promise<void> {
    kind = next;
    erasing = null;
    archiving = null;
    archiveError = null;
    eraseError = null;
    confirmation = "";
    preview = null;
    query = "";
    entries = [];
    await load();
  }

  function selectTab(id: string): void {
    const tab = HISTORY_KINDS.find((candidate) => candidate.id === id);
    if (tab !== undefined) {
      void selectKind(tab.id);
    }
  }

  function openEntry(entry: HistoryEntry): void {
    navigate(RECORD_SECTIONS[entry.kind], entry.id);
  }

  function askArchive(row: HistoryEntry): void {
    if (!mutable) {
      return;
    }
    error = null;
    archiveError = null;
    erasing = null;
    confirmation = "";
    archiving = row;
  }

  async function confirmArchive(): Promise<void> {
    if (archiving === null || !mutable) return;
    const target = archiving;
    const requestedProfile = active;
    const requestedRevision = revision;
    const current = () =>
      requestedProfile === active &&
      requestedRevision === revision &&
      connectionUsable(link.state);
    pending = `archive:${target.id}`;
    archiveError = null;
    try {
      await archive(target.kind, target.id);
      if (!current()) {
        return;
      }
      archiving = null;
      await load();
    } catch (cause) {
      if (current()) {
        archiveError = errorText(cause);
      }
    } finally {
      if (current()) {
        pending = null;
      }
    }
  }

  function askErase(row: HistoryEntry): void {
    if (!mutable) {
      return;
    }
    error = null;
    eraseError = null;
    archiving = null;
    erasing = row;
    confirmation = "";
  }

  function cancelErase(): void {
    erasing = null;
    confirmation = "";
    eraseError = null;
  }

  async function confirmErase(): Promise<void> {
    if (erasing === null || !mutable) {
      return;
    }
    const target = erasing;
    const requestedProfile = active;
    const requestedRevision = revision;
    const current = () =>
      requestedProfile === active &&
      requestedRevision === revision &&
      connectionUsable(link.state);
    pending = `erase:${target.id}`;
    eraseError = null;
    try {
      await erase(target.kind, target.id, confirmation);
      if (!current()) {
        return;
      }
      erasing = null;
      confirmation = "";
      await load();
    } catch (cause) {
      if (current()) {
        eraseError = errorText(cause);
      }
    } finally {
      if (current()) {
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

</script>

<section class="stack">
  <div class="row">
    <h2>History</h2>
    <PanelGuide panel="history" />
    <span class="badge">{entries.length} rows</span>
    <button onclick={() => void load()} disabled={loading || !readable}>Refresh</button>
  </div>

  <HistoryTabs
    tabs={HISTORY_KINDS}
    active={kind}
    onSelect={selectTab}
    panelPrefix="history"
  />

  <div id={`history-${kind}`} class="stack" role="tabpanel" aria-labelledby={`tab-${kind}`}>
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
        placeholder="all"
        onchange={() => void load()}
        aria-label="History limit"
        class="mono"
        data-field="limit"
        data-value={JSON.stringify(limit)}
      />
    </label>
    <label class="row">
      <span class="muted small">Search</span>
      <input
        bind:value={query}
        type="search"
        placeholder="Filter loaded records by id or state"
        aria-label="Search history"
        data-testid="history-search"
        class="mono"
      />
    </label>

    {#if error && erasing === null && archiving === null}
      <div class="notice error" role="alert">{error}</div>
    {/if}

    {#if preview}
      <div class="notice" data-testid="history-preview">
        <p><strong>Dry run.</strong> {previewText(preview.action, preview.result.kind, preview.result.id)}</p>
        <RecordDetail
          view={VIEWS.HistoryActionResult}
          value={preview.result}
          labels={{
            kind: "Kind",
            id: "Record",
            dry_run: "Dry run",
            bytes: "Bytes",
          }}
          hidden={["bytes"]}
        />
        <p class="muted small">The dry run sends no request and measures no bytes; the server is unchanged.</p>
      </div>
    {/if}

    {#if loading && entries.length === 0}
      <div class="notice">Loading history…</div>
    {:else if entries.length === 0}
      <div class="notice">No {kind} records.</div>
    {:else if filteredEntries.length === 0}
      <div class="notice">No {kind} record matches the search.</div>
    {:else}
      <div data-testid="history-table" aria-busy={loading}>
        <RecordTable
          view={VIEWS.HistoryRow}
          rows={filteredEntries}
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
              <button
                type="button"
                data-testid="history-open"
                aria-label={`Open ${entry.kind} ${entry.id}`}
                title={`Open ${entry.kind} ${entry.id}`}
                onclick={() => openEntry(entry)}
              >
                Open
              </button>
              {#if entry.allowed_actions.includes("archive")}
                <button
                  type="button"
                  data-testid="history-archive"
                  data-action="archive"
                  data-allowed="true"
                  onclick={() => askArchive(entry)}
                  disabled={pending !== null || !mutable}
                  aria-label={`Archive ${entry.id}`}
                >
                  Archive
                </button>
                <button
                  type="button"
                  class="ghost"
                  data-testid="history-preview-archive"
                  data-action="archive"
                  onclick={() => showPreview("archive", entry)}
                  disabled={pending !== null}
                  aria-label={`Preview archive ${entry.id}`}
                >
                  Dry run
                </button>
              {/if}
              {#if canErase(entry)}
                <button
                  type="button"
                  data-testid="history-erase"
                  data-action="erase"
                  data-allowed="true"
                  onclick={() => askErase(entry)}
                  disabled={pending !== null || !mutable}
                  aria-label={`Erase ${entry.id}`}
                >
                  Erase
                </button>
                <button
                  type="button"
                  class="ghost"
                  data-testid="history-preview-erase"
                  data-action="erase"
                  onclick={() => showPreview("erase", entry)}
                  disabled={pending !== null}
                  aria-label={`Preview erase ${entry.id}`}
                >
                  Dry run
                </button>
              {/if}
              <span class="muted small" title={entry.id}>{short(entry.id)}</span>
            </div>
          {/snippet}
        </RecordTable>
      </div>
      <RawJson value={entries} label="Raw history rows" />
    {/if}
  </div>
</section>

{#if archiving}
  {@const target = archiving}
  <ConfirmDialog
    open={true}
    title={`Archive ${target.kind}?`}
    message={`Archive ${target.kind} ${target.id}? The record stays readable and its bytes are kept; only a later erase removes them.`}
    confirmLabel="Archive"
    danger={false}
    busy={pending !== null}
    error={archiveError}
    command={archiveSpec}
    previewValues={{ kind: target.kind, id: target.id }}
    onConfirm={() => void confirmArchive()}
    onCancel={() => (archiving = null)}
    testId="history-archive-confirm"
  />
{/if}

{#if erasing}
  {@const target = erasing}
  <Dialog
    open={true}
    title={`Erase ${target.kind}`}
    onClose={cancelErase}
    testId="history-erase-dialog"
  >
    <p>
      Erase <strong>{target.kind}</strong> <span class="mono">{target.id}</span>?
      This cannot be undone.
    </p>
    <CommandPreview
      command={eraseSpec}
      values={{ kind: target.kind, id: target.id, confirm: target.id }}
    />
    {#if eraseError}
      <div class="notice error" role="alert">{eraseError}</div>
    {/if}
    <label>
      Type the exact id
      <input
        class="mono"
        data-testid="history-confirm-input"
        bind:this={confirmInput}
        bind:value={confirmation}
        aria-label="Confirmation id"
      />
    </label>
    <p class="muted small">The server refuses the erase unless the confirmation equals the record id.</p>
    {#snippet footer()}
      <button type="button" onclick={cancelErase} disabled={pending !== null}>Cancel</button>
      <button
        type="button"
        class="danger"
        data-testid="history-confirm-erase"
        onclick={() => void confirmErase()}
        disabled={confirmation !== target.id || pending !== null || !mutable}
      >
        {pending !== null && pending.startsWith("erase:") ? "Erasing…" : "Erase"}
      </button>
    {/snippet}
  </Dialog>
{/if}

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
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
