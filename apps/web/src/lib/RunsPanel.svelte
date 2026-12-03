<script lang="ts">
  import { onMount } from "svelte";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { optionLimit, optionText } from "./commandFilters";
  import { connection } from "./connection.svelte";
  import { VIEWS } from "./generated/contract";
  import OptionsBar from "./OptionsBar.svelte";
  import type { FormValues } from "./optionForm";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";
  import RunDetailView from "./RunDetail.svelte";
  import { navigate, recordId, route } from "./router.svelte";
  import { compareRun, elapsed, shortId, submitted } from "./runs";
  import { cancel, clearSelection, load, runs, select, setFilters, startPolling } from "./runs.svelte";
  import { archive } from "./history";
  import { getPath } from "./recordView";
  import { requireCommand } from "./screens";
  import {
    clampOffset,
    compareRows,
    pageRows,
    readTableState,
    toggleColumn,
    writeTableState,
    type TableSort,
  } from "./tableState";
  import type { RunComparison, RunState, RunSummary } from "./types";

  type RunRow = RunSummary & { allowed_actions?: readonly string[] };

  const view = $derived(runs());
  const link = $derived(connection());
  const listSpec = requireCommand("run.list");
  const ALL_COLUMNS = [
    "run_id",
    "status",
    "config_id",
    "data_version",
    "submitted_at",
    "elapsed_ms",
  ] as const;
  const FETCH_LIMIT = 200;
  const initial = readTableState(route().query, {
    sort: "submitted_at",
    pageSize: 50,
    columns: ALL_COLUMNS,
  });
  let cancelling = $state<string | null>(null);
  let filters = $state<FormValues>({
    status: route().query.get("status") ?? "",
    limit: String(initial.pageSize),
  });
  let sort = $state<TableSort>(initial.sort);
  let pageSize = $state(initial.pageSize);
  let offset = $state(initial.offset);
  let visible = $state<string[]>([...initial.columns]);
  let selected = $state<Set<string>>(new Set());
  let bulkBusy = $state(false);
  let bulkError = $state<string | null>(null);
  let bulkNote = $state<string | null>(null);
  let baselineId = $state("");
  let comparison = $state<RunComparison | null>(null);
  let seenProfile = $state<string | null>(profiles().active);
  let seenRevision = $state(scopeRevision());
  let scopeGeneration = 0;
  const sortedRows = $derived(
    compareRows(view.items, sort, (row, field) =>
      getPath(row as RunRow, field),
    ),
  );
  const safeOffset = $derived(clampOffset(offset, sortedRows.length, pageSize));
  const page = $derived(pageRows(sortedRows, safeOffset, pageSize));
  const pageCount = $derived(
    sortedRows.length === 0 ? 0 : Math.floor((sortedRows.length - 1) / pageSize) + 1,
  );

  // A bulk action holds ids that belong to the profile it started in; ending
  // the scope drops them before the next archive call can post A under B.
  $effect(() => {
    const profile = profiles().active;
    const revision = scopeRevision();
    if (profile === seenProfile && revision === seenRevision) {
      return;
    }
    seenProfile = profile;
    seenRevision = revision;
    scopeGeneration += 1;
    selected = new Set();
    baselineId = "";
    comparison = null;
    bulkBusy = false;
    bulkError = null;
    bulkNote = null;
    cancelling = null;
    filters = { limit: String(initial.pageSize) };
    pageSize = initial.pageSize;
    offset = 0;
  });

  const tableLabels: Labels = {
    run_id: "Run",
    status: "Status",
    config_id: "Config",
    data_version: "Data",
    submitted_at: "Submitted (UTC)",
    elapsed_ms: "Duration",
    archived_at: "Archived",
    allowed_actions: "Allowed actions",
  };

  const tableFormatters: Formatters = {
    run_id: (value) => shortId(String(value)),
    data_version: (value) => shortId(String(value)),
    submitted_at: (value) => submitted(String(value)),
    elapsed_ms: (value) => elapsed(value as number | null),
  };

  function syncUrl(): void {
    const status = optionText(listSpec, filters, "status");
    const next = writeTableState(route().query, {
      sort,
      offset,
      pageSize,
      columns: visible,
    });
    if (status === undefined) next.delete("status");
    else next.set("status", status);
    navigate("runs", undefined, next);
  }

  function applyFilters(values: FormValues): void {
    const status = optionText(listSpec, values, "status") as RunState | undefined;
    const nextPageSize = optionLimit(listSpec, values);
    filters = {
      ...(status === undefined ? {} : { status }),
      limit: String(nextPageSize),
    };
    pageSize = nextPageSize;
    offset = 0;
    setFilters({
      ...(status === undefined ? {} : { status }),
      limit: FETCH_LIMIT,
    });
    syncUrl();
  }

  function onSort(field: string): void {
    sort =
      sort.field === field && sort.direction === "asc"
        ? { field, direction: "desc" }
        : { field, direction: "asc" };
    offset = 0;
    syncUrl();
  }

  function setPage(next: number): void {
    offset = Math.max(0, next);
    syncUrl();
  }

  function chooseColumn(name: string): void {
    visible = toggleColumn(visible, name);
    if (visible.length === 0) visible = [name];
    syncUrl();
  }

  function toggleSelected(key: string, checked: boolean): void {
    const next = new Set(selected);
    if (checked) next.add(key);
    else next.delete(key);
    selected = next;
  }

  function toggleAll(checked: boolean): void {
    selected = checked ? new Set(page.map((row) => row.run_id)) : new Set();
  }

  async function archiveSelected(): Promise<void> {
    const at = scopeGeneration;
    const ids = [...selected];
    if (ids.length === 0) {
      bulkError = "Select at least one run.";
      return;
    }
    bulkBusy = true;
    bulkError = null;
    bulkNote = null;
    try {
      for (const runId of ids) {
        if (at !== scopeGeneration) {
          return;
        }
        await archive("run", runId);
      }
      if (at !== scopeGeneration) {
        return;
      }
      bulkNote = `Archived ${ids.length} run${ids.length === 1 ? "" : "s"}.`;
      selected = new Set();
      await load();
    } catch (error) {
      if (at === scopeGeneration) {
        bulkError = error instanceof Error ? error.message : String(error);
      }
    } finally {
      if (at === scopeGeneration) {
        bulkBusy = false;
      }
    }
  }

  async function compareSelected(): Promise<void> {
    const at = scopeGeneration;
    const ids = [...selected];
    if (ids.length !== 2) {
      bulkError = "Select exactly two runs to compare.";
      return;
    }
    bulkBusy = true;
    bulkError = null;
    bulkNote = null;
    try {
      const baseline = baselineId.trim() === "" ? ids[1]! : baselineId.trim();
      const next = await compareRun(ids[0]!, baseline);
      if (at !== scopeGeneration) {
        return;
      }
      comparison = next;
    } catch (error) {
      if (at === scopeGeneration) {
        comparison = null;
        bulkError = error instanceof Error ? error.message : String(error);
      }
    } finally {
      if (at === scopeGeneration) {
        bulkBusy = false;
      }
    }
  }

  onMount(() => {
    const id = recordId();
    if (id !== null) void select(id);
    setFilters(
      {
        ...(route().query.get("status") === null
          ? {}
          : { status: route().query.get("status") as RunState }),
        limit: FETCH_LIMIT,
      },
      false,
    );
    return startPolling();
  });

  async function stop(runId: string): Promise<void> {
    cancelling = runId;
    await cancel(runId);
    cancelling = null;
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Backtests</h2>
    <span class="badge">{sortedRows.length} total</span>
    <button onclick={() => void load()} disabled={view.loading}>Refresh</button>
  </div>

  <OptionsBar
    command={listSpec}
    bind:values={filters}
    busy={view.loading}
    prefix="Run"
    onChange={applyFilters}
  />

  {#if link.state === "unreachable"}
    <div class="notice error">Disconnected. The run list is not shown.</div>
  {:else if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.selected}
    {#key view.detail?.run_id}
      <RunDetailView
        detail={view.detail}
        loading={view.detailLoading}
        onBack={clearSelection}
        onCancel={(runId) => void stop(runId)}
      />
    {/key}
  {:else if link.state !== "unreachable"}
    {#if view.loading && view.items.length === 0}
      <div class="notice">Loading runs…</div>
    {:else if sortedRows.length === 0}
      <div class="notice">No runs. Submit one from Configs.</div>
    {:else}
      <div class="row bulk" data-testid="run-bulk">
        <span class="muted small">{selected.size} selected</span>
        <button type="button" disabled={bulkBusy || selected.size === 0} onclick={() => void archiveSelected()}>
          Archive selected
        </button>
        <button type="button" disabled={bulkBusy || selected.size !== 2} onclick={() => void compareSelected()}>
          Compare selected
        </button>
        <input bind:value={baselineId} placeholder="baseline id (optional)" aria-label="Bulk comparison baseline" class="mono" />
        {#if bulkError}<span class="error small" role="alert">{bulkError}</span>{/if}
        {#if bulkNote}<span class="muted small">{bulkNote}</span>{/if}
      </div>
      <details class="columns" data-testid="run-columns">
        <summary>Columns</summary>
        <div class="row">
          {#each ALL_COLUMNS as column (column)}
            <label class="check">
              <input type="checkbox" checked={visible.includes(column)} onchange={() => chooseColumn(column)} />
              {column}
            </label>
          {/each}
        </div>
      </details>
      {#if comparison}
        <div class="card" data-testid="run-bulk-compare">
          <p class="muted small">
            {comparison.candidate_run_id} vs {comparison.baseline_run_id}
            {#if !comparison.available}· {comparison.note ?? "unavailable"}{/if}
          </p>
          <RecordTable
            view={VIEWS.RunComparisonRow}
            rows={comparison.rows}
            labels={{ metric: "Metric", candidate: "Candidate", baseline: "Baseline", delta: "Delta", direction: "Better" }}
            rowKey={(row) => (row as { metric: string }).metric}
          />
        </div>
      {/if}
      <div data-testid="run-table" aria-busy={view.loading}>
        <RecordTable
          view={VIEWS.RunSummary}
          rows={page}
          labels={tableLabels}
          formatters={tableFormatters}
          rowKey={(row) => (row as RunRow).run_id}
          sort={sort}
          onSort={onSort}
          sortable={ALL_COLUMNS}
          selectable
          selected={selected}
          onSelect={toggleSelected}
          onSelectAll={toggleAll}
          visibleColumns={visible}
        >
          {#snippet actions(row)}
            {@const item = row as RunRow}
            <button
              class="link"
              aria-label={`Open ${item.run_id}`}
              onclick={() => void select(item.run_id)}
            >
              Open
            </button>
            {#if actionState(item, "cancel") === "enabled"}
              <span class="action" data-testid="run-cancel">
                <ActionButton
                  record={item}
                  action="cancel"
                  label="Cancel"
                  disabled={cancelling === item.run_id}
                  onAction={() => void stop(item.run_id)}
                />
              </span>
            {/if}
          {/snippet}
        </RecordTable>
        <div class="row pager">
          <button type="button" disabled={safeOffset === 0} onclick={() => setPage(safeOffset - pageSize)}>Previous</button>
          <span class="muted small">Page {pageCount === 0 ? 0 : Math.floor(safeOffset / pageSize) + 1} of {pageCount}</span>
          <button type="button" disabled={safeOffset + pageSize >= sortedRows.length} onclick={() => setPage(safeOffset + pageSize)}>Next</button>
        </div>
      </div>
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .link {
    background: transparent;
    border: none;
    padding: 0;
    color: var(--accent);
    font-family: var(--mono);
    cursor: pointer;
  }

  .action {
    display: inline-flex;
  }

  .bulk, .pager, .columns { align-items: center; }
  .check { display: inline-flex; gap: 0.3rem; align-items: center; color: var(--muted); font-size: 0.8rem; }
  .columns summary { cursor: pointer; color: var(--muted); font-size: 0.8rem; }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 0.8rem; display: grid; gap: 0.5rem; }
  .error { color: #ff8a80; }
  .small { font-size: 0.8rem; }
  .muted { color: var(--muted); }
</style>
