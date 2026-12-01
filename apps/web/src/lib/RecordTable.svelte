<script lang="ts">
  /**
   * A table rendered from a generated `ViewSpec`.
   *
   * Every declared field becomes a column and every cell carries the raw value
   * in `data-value`, so a screen cannot drop a field the contract publishes.
   * A screen may rename or format a column; it may not remove one.
   */
  import type { Snippet } from "svelte";
  import type { ViewSpec } from "./generated/contract";
  import {
    tableCells,
    tableColumns,
    type Formatters,
    type Labels,
  } from "./recordView";
  import type { TableSort } from "./tableState";

  let {
    view,
    rows,
    labels,
    formatters,
    rowKey,
    actions,
    caption,
    sort = null,
    onSort,
    sortable = [],
    selectable = false,
    selected = new Set<string>(),
    onSelect,
    onSelectAll,
    visibleColumns = null,
  }: {
    view: ViewSpec;
    rows: readonly unknown[];
    labels?: Labels;
    formatters?: Formatters;
    rowKey?: (row: unknown, index: number) => string;
    actions?: Snippet<[unknown, number]>;
    caption?: string;
    sort?: TableSort | null;
    onSort?: (field: string) => void;
    sortable?: readonly string[];
    selectable?: boolean;
    selected?: ReadonlySet<string>;
    onSelect?: (key: string, checked: boolean) => void;
    onSelectAll?: (checked: boolean) => void;
    visibleColumns?: readonly string[] | null;
  } = $props();

  const columns = $derived(
    tableColumns(view, labels).filter(
      (column) =>
        visibleColumns === null || visibleColumns.includes(column.field.name),
    ),
  );
  const keys = $derived(rows.map((row, index) => key(row, index)));
  const allSelected = $derived(
    selectable && keys.length > 0 && keys.every((item) => selected.has(item)),
  );

  function key(row: unknown, index: number): string {
    return rowKey?.(row, index) ?? String(index);
  }

  function sortState(field: string): "ascending" | "descending" | undefined {
    if (sort === null || sort.field !== field) {
      return undefined;
    }
    return sort.direction === "asc" ? "ascending" : "descending";
  }

  function toggle(field: string): void {
    if (sortable.includes(field)) {
      onSort?.(field);
    }
  }
</script>

<table>
  {#if caption}
    <caption>{caption}</caption>
  {/if}
  <thead>
    <tr>
      {#if selectable}
        <th class="select">
          <input
            type="checkbox"
            aria-label="Select all rows"
            checked={allSelected}
            onchange={(event) => onSelectAll?.(event.currentTarget.checked)}
          />
        </th>
      {/if}
      {#each columns as column (column.field.name)}
        <th data-column={column.field.name} aria-sort={sortState(column.field.name)}>
          {#if sortable.includes(column.field.name) && onSort}
            <button type="button" class="sort" onclick={() => toggle(column.field.name)}>
              {column.label}
              {#if sort?.field === column.field.name}
                <span aria-hidden="true">{sort.direction === "asc" ? "▲" : "▼"}</span>
              {/if}
            </button>
          {:else}
            {column.label}
          {/if}
        </th>
      {/each}
      {#if actions}
        <th></th>
      {/if}
    </tr>
  </thead>
  <tbody>
    {#each rows as row, index (key(row, index))}
      {@const rowKeyValue = key(row, index)}
      <tr>
        {#if selectable}
          <td class="select">
            <input
              type="checkbox"
              aria-label={`Select ${rowKeyValue}`}
              checked={selected.has(rowKeyValue)}
              onchange={(event) => onSelect?.(rowKeyValue, event.currentTarget.checked)}
            />
          </td>
        {/if}
        {#each tableCells(view, row, formatters).filter((cell) => columns.some((column) => column.field.name === cell.field)) as cell (cell.field)}
          <td data-field={cell.field} data-value={cell.dataValue} class:mono={cell.mono}>
            {cell.display}
          </td>
        {/each}
        {#if actions}
          <td class="actions">{@render actions(row, index)}</td>
        {/if}
      </tr>
    {/each}
  </tbody>
</table>

<style>
  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    text-align: left;
    padding: 0.4rem 0.55rem;
    border-bottom: 1px solid var(--line);
    vertical-align: top;
  }

  th {
    color: var(--muted);
    font-size: 0.75rem;
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  th[aria-sort] { color: var(--accent); }
  .sort { background: transparent; border: 0; padding: 0; color: inherit; font: inherit; text-transform: inherit; letter-spacing: inherit; cursor: pointer; }
  .select { width: 1.6rem; text-align: center; }

  td.actions {
    white-space: nowrap;
    text-align: right;
  }
</style>
