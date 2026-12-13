<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { onMount } from "svelte";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { call, errorText } from "./api";
  import { optionLimit, optionText } from "./commandFilters";
  import { connection } from "./connection.svelte";
  import { metricLabel } from "./docs";
  import { VIEWS, type FieldSpec, type ViewSpec } from "./generated/contract";
  import OptionsBar from "./OptionsBar.svelte";
  import type { FormValues } from "./optionForm";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import RecordTable from "./RecordTable.svelte";
  import { getPath, type Formatters, type Labels } from "./recordView";
  import RunBulkCompare from "./RunBulkCompare.svelte";
  import RunDetailView from "./RunDetail.svelte";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { navigate, route } from "./router.svelte";
  import {
    WATCH_INTERVAL_MAX,
    WATCH_INTERVAL_MIN,
    WATCH_TIMEOUT_MAX,
    WATCH_TIMEOUT_MIN,
    clampWatch,
    compareRun,
    elapsed,
    shortId,
    submitted,
  } from "./runs";
  import {
    cancel,
    clearSelection,
    load,
    loadDetail,
    runs,
    select,
    setFilters,
  } from "./runs.svelte";
  import { archive } from "./history";
  import { requireCommand } from "./screens";
  import StatusBadge from "./StatusBadge.svelte";
  import {
    clampOffset,
    compareRows,
    pageRows,
    readTableState,
    toggleColumn,
    writeTableState,
    type TableSort,
  } from "./tableState";
  import type { RunComparison, RunReport, RunState, RunSummary } from "./types";

  interface ListMetrics {
    total_return: number | null;
    max_drawdown: number | null;
    trades: number | null;
    profit_factor: number | null;
  }

  interface BulkFailure {
    id: string;
    message: string;
  }

  type RunRow = RunSummary & ListMetrics;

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
  const METRIC_COLUMNS = [
    "total_return",
    "max_drawdown",
    "trades",
    "profit_factor",
  ] as const;
  const METRIC_FIELDS: readonly FieldSpec[] = [
    { name: "total_return", type: "number", nullable: true, values: [], format: "percent", direction: "higher", item_view: null, view: null },
    { name: "max_drawdown", type: "number", nullable: true, values: [], format: "percent", direction: "lower", item_view: null, view: null },
    { name: "trades", type: "integer", nullable: true, values: [], format: null, direction: null, item_view: null, view: null },
    { name: "profit_factor", type: "number", nullable: true, values: [], format: null, direction: "higher", item_view: null, view: null },
  ];
  const LIST_VIEW: ViewSpec = {
    name: "RunListWithMetrics",
    fields: [...VIEWS.RunSummary.fields, ...METRIC_FIELDS],
  };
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
  let bulkProgress = $state<{ done: number; total: number } | null>(null);
  let bulkFailures = $state<BulkFailure[]>([]);
  let swapped = $state(false);
  let comparison = $state<RunComparison | null>(null);
  let reportCache = $state<Record<string, RunReport | null>>({});
  const requestedReports = new Set<string>();
  const failedReports = new Set<string>();
  let paused = $state(false);
  // The shell's `run watch --interval --timeout` equivalent: the list poll is
  // configurable and can stop after a bounded window.
  let pollSeconds = $state(2);
  let timeoutSeconds = $state(300);
  let watchStopped = $state(false);
  let watchStartedAt = 0;
  let seenProfile = $state<string | null>(profiles().active);
  let seenRevision = $state(scopeRevision());
  let scopeGeneration = 0;
  let disposed = false;
  let refreshing = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const tableLabels: Labels = {
    run_id: "Run",
    status: "Status",
    config_id: "Config",
    data_version: "Data",
    submitted_at: "Submitted (UTC)",
    elapsed_ms: "Duration",
    archived_at: "Archived",
    allowed_actions: "Allowed actions",
    total_return: metricLabel("total_return", "Total return"),
    max_drawdown: metricLabel("max_drawdown", "Max drawdown"),
    trades: "Trades",
    profit_factor: "Profit factor",
  };

  const tableFormatters: Formatters = {
    run_id: (value) => shortId(String(value)),
    data_version: (value) => shortId(String(value)),
    submitted_at: (value) => submitted(String(value)),
    elapsed_ms: (value) => elapsed(value as number | null),
  };

  const selectedIds = $derived([...selected]);
  const candidateId = $derived(
    swapped ? selectedIds[1] ?? "" : selectedIds[0] ?? "",
  );
  const baselineId = $derived(
    swapped ? selectedIds[0] ?? "" : selectedIds[1] ?? "",
  );

  // A report is cached by run id: a poll, a sort, or a page revisit never reads
  // the same run's report twice, and only a visible succeeded run is read.
  function metricsFor(runId: string): ListMetrics {
    const report = reportCache[runId];
    const metrics = report?.available ? report.metrics : null;
    return {
      total_return: metrics?.total_return ?? null,
      max_drawdown: metrics?.max_drawdown ?? null,
      trades: metrics?.trades ?? null,
      profit_factor: metrics?.profit_factor ?? null,
    };
  }

  const enrichedRows = $derived(
    view.items.map((row) => ({ ...row, ...metricsFor(row.run_id) })),
  );
  const sortedRows = $derived(
    compareRows(enrichedRows, sort, (row, field) =>
      getPath(row as RunRow, field),
    ),
  );
  const safeOffset = $derived(clampOffset(offset, sortedRows.length, pageSize));
  const page = $derived(pageRows(sortedRows, safeOffset, pageSize));
  const pageCount = $derived(
    sortedRows.length === 0 ? 0 : Math.floor((sortedRows.length - 1) / pageSize) + 1,
  );

  async function readReport(runId: string): Promise<void> {
    const at = scopeGeneration;
    try {
      const report = await call<RunReport>(
        `/runs/${encodeURIComponent(runId)}/report`,
      );
      if (at !== scopeGeneration) {
        return;
      }
      reportCache = { ...reportCache, [runId]: report };
      failedReports.delete(runId);
    } catch {
      if (at !== scopeGeneration) {
        return;
      }
      reportCache = { ...reportCache, [runId]: null };
      requestedReports.delete(runId);
      failedReports.add(runId);
    }
  }

  $effect(() => {
    for (const row of page) {
      if (
        row.status !== "succeeded" ||
        requestedReports.has(row.run_id) ||
        failedReports.has(row.run_id)
      ) {
        continue;
      }
      requestedReports.add(row.run_id);
      void readReport(row.run_id);
    }
  });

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
    comparison = null;
    swapped = false;
    bulkBusy = false;
    bulkError = null;
    bulkNote = null;
    bulkProgress = null;
    bulkFailures = [];
    cancelling = null;
    reportCache = {};
    requestedReports.clear();
    failedReports.clear();
    filters = { limit: String(initial.pageSize) };
    pageSize = initial.pageSize;
    offset = 0;
  });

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
      limit: nextPageSize,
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
    comparison = null;
    swapped = false;
  }

  function toggleAll(checked: boolean): void {
    selected = checked ? new Set(page.map((row) => row.run_id)) : new Set();
    comparison = null;
    swapped = false;
  }

  async function archiveSelected(): Promise<void> {
    const at = scopeGeneration;
    const ids = [...selected];
    if (ids.length === 0) {
      bulkError = "Select at least one run.";
      return;
    }
    if (bulkBusy) {
      return;
    }
    bulkBusy = true;
    bulkError = null;
    bulkNote = null;
    bulkFailures = [];
    bulkProgress = { done: 0, total: ids.length };
    const failures: BulkFailure[] = [];
    let archived = 0;
    try {
      for (const runId of ids) {
        if (at !== scopeGeneration) {
          return;
        }
        try {
          await archive("run", runId);
          archived += 1;
        } catch (error) {
          failures.push({
            id: runId,
            message: errorText(error),
          });
          bulkFailures = [...failures];
        }
        if (at !== scopeGeneration) {
          return;
        }
        bulkProgress = { done: archived + failures.length, total: ids.length };
      }
      const failedIds = new Set(failures.map((failure) => failure.id));
      selected = new Set(ids.filter((id) => failedIds.has(id)));
      bulkFailures = failures;
      bulkProgress = null;
      if (failures.length === 0) {
        bulkNote = `Archived ${archived} run${archived === 1 ? "" : "s"}.`;
      } else {
        bulkNote = `Archived ${archived} of ${ids.length} runs; ${failures.length} failed.`;
      }
      comparison = null;
      await load();
    } finally {
      if (at === scopeGeneration) {
        bulkBusy = false;
      }
    }
  }

  async function compareSelected(): Promise<void> {
    const at = scopeGeneration;
    const candidate = candidateId;
    const baseline = baselineId;
    if (candidate === "" || baseline === "") {
      bulkError = "Select exactly two runs to compare.";
      return;
    }
    bulkBusy = true;
    bulkError = null;
    bulkNote = null;
    try {
      const next = await compareRun(candidate, baseline);
      if (at !== scopeGeneration) {
        return;
      }
      comparison = next;
    } catch (error) {
      if (at === scopeGeneration) {
        comparison = null;
        bulkError = errorText(error);
      }
    } finally {
      if (at === scopeGeneration) {
        bulkBusy = false;
      }
    }
  }

  async function refresh(): Promise<void> {
    if (refreshing) {
      return;
    }
    refreshing = true;
    try {
      await load();
      const selectedRun = runs().selected;
      if (selectedRun !== null) {
        await loadDetail(selectedRun);
      }
    } finally {
      refreshing = false;
    }
  }

  function scheduleNext(): void {
    if (disposed || paused || watchStopped) {
      return;
    }
    if (timeoutSeconds > 0 && watchStartedAt > 0 && Date.now() - watchStartedAt >= timeoutSeconds * 1000) {
      watchStopped = true;
      return;
    }
    if (timer !== undefined) {
      clearTimeout(timer);
    }
    const active = runs().items.some((item) => item.status === "queued" || item.status === "running");
    const delay = active ? Math.max(1, pollSeconds) * 1000 : 30_000;
    timer = setTimeout(() => void poll(), delay);
  }

  async function poll(): Promise<void> {
    if (disposed || paused || watchStopped) {
      return;
    }
    if (watchStartedAt === 0) {
      watchStartedAt = Date.now();
    }
    await refresh();
    if (disposed || paused) {
      return;
    }
    scheduleNext();
  }

  function retryFailedReports(): void {
    const ids = [...failedReports];
    failedReports.clear();
    for (const id of ids) {
      requestedReports.delete(id);
      void readReport(id);
    }
  }

  function refreshNow(): void {
    if (timer !== undefined) {
      clearTimeout(timer);
      timer = undefined;
    }
    retryFailedReports();
    if (paused || watchStopped) {
      void refresh();
    } else {
      void poll();
    }
  }

  function togglePolling(): void {
    if (paused || watchStopped) {
      paused = false;
      watchStopped = false;
      watchStartedAt = 0;
      void poll();
      return;
    }
    paused = true;
    if (timer !== undefined) {
      clearTimeout(timer);
      timer = undefined;
    }
  }

  function stopPolling(): void {
    disposed = true;
    if (timer !== undefined) {
      clearTimeout(timer);
      timer = undefined;
    }
  }

  const routeState = useRecordRoute("runs", (id) => void select(id), clearSelection);

  onMount(() => {
    setFilters(
      {
        ...(route().query.get("status") === null
          ? {}
          : { status: route().query.get("status") as RunState }),
        limit: initial.pageSize,
      },
      false,
    );
    void poll();
    return stopPolling;
  });

  async function stop(runId: string): Promise<void> {
    cancelling = runId;
    await cancel(runId);
    if (cancelling === runId) {
      cancelling = null;
    }
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Backtests</h2>
    <PanelGuide panel="runs" />
    <span class="badge">{sortedRows.length} total</span>
    <button onclick={refreshNow} disabled={view.loading}>Refresh</button>
    <div class="row live" data-testid="run-poll">
      <StatusBadge status={paused ? "paused" : "live"} tone={paused ? "warn" : "ok"} />
      <span class="muted small">
        {paused
          ? "Automatic refresh is paused."
          : watchStopped
            ? `Polling stopped after ${timeoutSeconds} s.`
            : `Live polling: ${pollSeconds} s while a run is active, 30 s otherwise.`}
      </span>
      <label class="row tight">
        <span class="muted xs">Interval (s)</span>
        <input
          type="number"
          min={WATCH_INTERVAL_MIN}
          max={WATCH_INTERVAL_MAX}
          bind:value={pollSeconds}
          onchange={() =>
            (pollSeconds = clampWatch(
              pollSeconds,
              WATCH_INTERVAL_MIN,
              WATCH_INTERVAL_MAX,
            ))}
          aria-label="Poll interval seconds"
          data-field="interval"
          data-value={JSON.stringify(pollSeconds)}
        />
      </label>
      <label class="row tight">
        <span class="muted xs">Stop after (s)</span>
        <input
          type="number"
          min={WATCH_TIMEOUT_MIN}
          max={WATCH_TIMEOUT_MAX}
          bind:value={timeoutSeconds}
          onchange={() =>
            (timeoutSeconds = clampWatch(
              timeoutSeconds,
              WATCH_TIMEOUT_MIN,
              WATCH_TIMEOUT_MAX,
            ))}
          aria-label="Poll timeout seconds"
          data-field="timeout"
          data-value={JSON.stringify(timeoutSeconds)}
        />
      </label>
      <button type="button" aria-pressed={paused || watchStopped} onclick={togglePolling}>
        {paused || watchStopped ? "Resume" : "Pause"}
      </button>
    </div>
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
        onBack={() => { clearSelection(); routeState.cleared(); }}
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
        {#if selected.size === 2}
          <span class="muted small" data-testid="run-compare-selection">
            Candidate <span class="mono">{shortId(candidateId)}</span>
            · Baseline <span class="mono">{shortId(baselineId)}</span>
          </span>
          <button type="button" disabled={bulkBusy} onclick={() => (swapped = !swapped)}>
            Swap
          </button>
        {:else}
          <span class="muted small">Select two runs: the first is the candidate, the second the baseline.</span>
        {/if}
        {#if bulkProgress}
          <span class="muted small" data-testid="run-bulk-progress">
            Archiving {bulkProgress.done} of {bulkProgress.total}…
          </span>
        {/if}
        {#if bulkError}<span class="error small" role="alert">{bulkError}</span>{/if}
        {#if bulkNote}<span class="muted small">{bulkNote}</span>{/if}
      </div>
      {#if bulkFailures.length > 0}
        <div class="notice error" role="alert" data-testid="run-bulk-failures">
          <strong>{bulkFailures.length} failed.</strong>
          <ul>
            {#each bulkFailures as failure (failure.id)}
              <li><span class="mono">{shortId(failure.id)}</span> — {failure.message}</li>
            {/each}
          </ul>
        </div>
      {/if}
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
      {#if page.length > 0}
        <div class="row status-strip" data-testid="run-page-statuses" aria-label="Status of the runs on this page">
          {#each page as row (row.run_id)}
            <span class="status-chip" title={row.run_id}>
              <span class="muted xs mono">{shortId(row.run_id)}</span>
              <StatusBadge status={row.status} />
            </span>
          {/each}
        </div>
      {/if}
      {#if comparison}
        <RunBulkCompare {comparison} />
      {/if}
      <div data-testid="run-table" aria-busy={view.loading}>
        <RecordTable
          view={LIST_VIEW}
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
          visibleColumns={[...visible, ...METRIC_COLUMNS]}
        >
          {#snippet actions(row)}
            {@const item = row as RunRow}
            <button
              class="link"
              aria-label={`Open ${item.run_id}`}
              onclick={() => routeState.visited(item.run_id)}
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

  .bulk, .pager, .columns, .live { align-items: center; }
  .status-strip {
    gap: var(--space-2);
    align-items: center;
  }
  .status-chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    border: 1px solid var(--line);
    border-radius: var(--radius-pill);
    padding: 0.1rem var(--space-2);
    background: var(--surface-raised);
  }
  .check { display: inline-flex; gap: 0.3rem; align-items: center; color: var(--muted); font-size: 0.8rem; }
  .columns summary { cursor: pointer; color: var(--muted); font-size: 0.8rem; }
  .error { color: var(--error-text); }
  ul { margin: var(--space-2) 0 0; padding-left: var(--space-5); }
</style>
