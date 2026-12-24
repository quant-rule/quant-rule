<script lang="ts">
  /**
   * The improvement-run list and its URL-backed table state.
   *
   * The screen reads the server's rows; sorting, paging, filtering, and column
   * selection are presentation. The list limit is the shell command's default,
   * and the table body is fetched at the maximum so filtering never hides a row
   * the server has not returned.
   */
  import { onMount } from "svelte";
  import RawJson from "./RawJson.svelte";
  import RecordTable from "./RecordTable.svelte";
  import { VIEWS } from "./generated/contract";
  import type { ImprovementRunSummary, ImprovementTier } from "./research";
  import { load, research } from "./research.svelte";
  import { getPath, type Formatters, type Labels } from "./recordView";
  import { navigate, recordId, route } from "./router.svelte";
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

  let { onOpen }: { onOpen: (id: string) => void } = $props();

  const view = $derived(research());
  const listSpec = requireCommand("research.list");
  const tierValues =
    listSpec.options.find((option) => option.name === "tier")?.values ?? [];
  const stateValues =
    listSpec.options.find((option) => option.name === "state")?.values ?? [];
  const defaultLimit = Number(
    listSpec.options.find((option) => option.name === "limit")?.default ?? "50",
  );

  const ALL_COLUMNS = [
    "improvement_id",
    "tier",
    "state",
    "decision",
    "created_at",
    "submitted_at",
    "decided_at",
  ] as const;

  const initial = readTableState(route().query, {
    sort: "created_at",
    pageSize: defaultLimit,
    columns: ALL_COLUMNS,
  });

  let tierFilter = $state<"" | ImprovementTier>(
    (route().query.get("tier") as ImprovementTier | null) ?? "",
  );
  let stateFilter = $state<"" | "created" | "submitted" | "decided">(
    (route().query.get("state") as "created" | "submitted" | "decided" | null) ?? "",
  );
  let listLimit = $state(initial.pageSize);
  let sort = $state<TableSort>(initial.sort);
  let offset = $state(initial.offset);
  let visible = $state<string[]>([...initial.columns]);

  const labels: Labels = {
    improvement_id: "Improvement",
    tier: "Tier",
    state: "State",
    decision: "Decision",
    created_at: "Created",
    submitted_at: "Submitted",
    decided_at: "Decided",
    archived_at: "Archived",
    allowed_actions: "Allowed actions",
  };

  const dateFormatters: Formatters = {
    created_at: (value) => utc(String(value)),
    submitted_at: (value) => utc(String(value)),
    decided_at: (value) => utc(String(value)),
  };

  const sortedRows = $derived(
    compareRows(view.items, sort, (row, field) =>
      getPath(row as ImprovementRunSummary, field),
    ),
  );
  const safeOffset = $derived(clampOffset(offset, sortedRows.length, listLimit));
  const page = $derived(pageRows(sortedRows, safeOffset, listLimit));
  const pageCount = $derived(
    sortedRows.length === 0 ? 0 : Math.floor((sortedRows.length - 1) / listLimit) + 1,
  );

  let seenRouteQuery = route().query.toString();
  $effect(() => {
    const query = route().query;
    const key = query.toString();
    if (key === seenRouteQuery) {
      return;
    }
    seenRouteQuery = key;
    if (route().section !== "research") {
      return;
    }
    const parsed = readTableState(query, {
      sort: "created_at",
      pageSize: defaultLimit,
      columns: ALL_COLUMNS,
    });
    const tier = (query.get("tier") as ImprovementTier | null) ?? "";
    const state = (query.get("state") as "created" | "submitted" | "decided" | null) ?? "";
    const changed =
      tier !== tierFilter ||
      state !== stateFilter ||
      parsed.pageSize !== listLimit ||
      parsed.sort.field !== sort.field ||
      parsed.sort.direction !== sort.direction ||
      parsed.offset !== offset ||
      parsed.columns.join(",") !== visible.join(",");
    if (!changed) {
      return;
    }
    tierFilter = tier;
    stateFilter = state;
    listLimit = parsed.pageSize;
    sort = parsed.sort;
    offset = parsed.offset;
    visible = [...parsed.columns];
    void load({
      ...(tier === "" ? {} : { tier }),
      ...(state === "" ? {} : { state }),
      limit: Math.max(1, Math.min(200, Number(listLimit) || 50)),
    });
  });

  onMount(() => {
    changeFilters();
  });

  function utc(value: string): string {
    return value.replace("T", " ").replace(".000Z", "Z");
  }

  function changeFilters(): void {
    offset = 0;
    applyFilters();
  }

  function applyFilters(): void {
    const next = writeTableState(route().query, {
      sort,
      offset,
      pageSize: listLimit,
      columns: visible,
    });
    if (tierFilter === "") next.delete("tier");
    else next.set("tier", tierFilter);
    if (stateFilter === "") next.delete("state");
    else next.set("state", stateFilter);
    navigate("research", recordId() ?? undefined, next);
    // The limit the reader sees is the limit the server receives; the shell
    // default is a starting value, not a hidden fetch size.
    void load({
      ...(tierFilter === "" ? {} : { tier: tierFilter }),
      ...(stateFilter === "" ? {} : { state: stateFilter }),
      limit: Math.max(1, Math.min(200, Number(listLimit) || 50)),
    });
  }

  function onSort(field: string): void {
    sort =
      sort.field === field && sort.direction === "asc"
        ? { field, direction: "desc" }
        : { field, direction: "asc" };
    offset = 0;
    applyFilters();
  }

  function setPage(next: number): void {
    offset = Math.max(0, next);
    applyFilters();
  }

  function chooseColumn(name: string): void {
    visible = toggleColumn(visible, name);
    if (visible.length === 0) visible = [name];
    changeFilters();
  }
</script>

<div class="list">
  <div class="row filters">
    <label>
      <span class="muted small">Tier</span>
      <select bind:value={tierFilter} onchange={changeFilters} aria-label="Research tier filter">
        <option value="">all</option>
        {#each tierValues as item (item)}<option value={item}>{item}</option>{/each}
      </select>
    </label>
    <label>
      <span class="muted small">State</span>
      <select bind:value={stateFilter} onchange={changeFilters} aria-label="Research state filter">
        <option value="">all</option>
        {#each stateValues as item (item)}<option value={item}>{item}</option>{/each}
      </select>
    </label>
    <label>
      <span class="muted small">Limit</span>
      <input
        bind:value={listLimit}
        type="number"
        min="1"
        max="200"
        onchange={changeFilters}
        aria-label="Research limit"
        class="mono"
        data-field="limit"
        data-value={JSON.stringify(listLimit)}
      />
    </label>
    <span class="spacer"></span>
    <button type="button" class="ghost" onclick={applyFilters}>Refresh</button>
  </div>

  <RecordTable
    view={VIEWS.ImprovementRunSummary}
    rows={page}
    labels={labels}
    formatters={dateFormatters}
    rowKey={(row) => (row as ImprovementRunSummary).improvement_id}
    sort={sort}
    onSort={onSort}
    sortable={ALL_COLUMNS}
    visibleColumns={visible}
    empty="No improvement run matches these filters."
  >
    {#snippet actions(row)}
      {@const item = row as ImprovementRunSummary}
      <button class="ghost" onclick={() => onOpen(item.improvement_id)}>Open</button>
    {/snippet}
  </RecordTable>

  <div class="row">
    <details class="columns" data-testid="research-columns">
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
  </div>

  <div class="row">
    <button type="button" disabled={safeOffset === 0} onclick={() => setPage(safeOffset - listLimit)}>Previous</button>
    <span class="muted small">
      Page {pageCount === 0 ? 0 : Math.floor(safeOffset / listLimit) + 1} of {pageCount}
    </span>
    <button type="button" disabled={safeOffset + listLimit >= sortedRows.length} onclick={() => setPage(safeOffset + listLimit)}>Next</button>
  </div>

  <RawJson value={view.items} label="Raw improvement-run rows" />
</div>

<style>
  .list {
    display: grid;
    gap: var(--space-2);
  }

  .filters {
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .filters label {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  .filters select {
    width: auto;
  }

  .filters input {
    width: 5rem;
  }

  .columns summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-xs);
  }

  .check {
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
    color: var(--muted);
    font-size: var(--text-xs);
  }
</style>
