<script lang="ts">
  /**
   * The one data table.
   *
   * A table is rendered from a generated `ViewSpec`, so every declared field is
   * reachable and every cell carries its raw value in `data-value` for the
   * conformance seam. What changed from the first table is presentation: the
   * table sits in a scroll container, the header sticks, identifiers do not
   * wrap, numbers align right, an empty result says what to do next, and the
   * action column has an accessible name.
   */
  import type { Snippet } from "svelte";
  import type { FieldSpec, ViewSpec } from "./generated/contract";
  import { tableCells, tableColumns, type Formatters, type Labels } from "./recordView";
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
    empty = "No rows.",
    emptyAction,
    density = "normal",
    fieldPrefix,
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
    empty?: string;
    emptyAction?: Snippet;
    density?: "normal" | "compact";
    /**
     * The declared path of the array this table renders. When set, every cell
     * carries `data-field="<path>[<index>].<field>"`, so a nested record keeps
     * the exact path the contract declares.
     */
    fieldPrefix?: string;
  } = $props();

  const columns = $derived(
    tableColumns(view, labels).filter(
      (column) => visibleColumns === null || visibleColumns.includes(column.field.name),
    ),
  );
  const keys = $derived(rows.map((row, index) => key(row, index)));
  const allSelected = $derived(
    selectable && keys.length > 0 && keys.every((item) => selected.has(item)),
  );
  const columnCount = $derived(columns.length + (selectable ? 1 : 0) + (actions ? 1 : 0));

  function key(row: unknown, index: number): string {
    return rowKey?.(row, index) ?? String(index);
  }

  function sortState(field: string): "ascending" | "descending" | "none" | undefined {
    if (!sortable.includes(field)) return undefined;
    if (sort === null || sort.field !== field) return "none";
    return sort.direction === "asc" ? "ascending" : "descending";
  }

  function toggle(field: string): void {
    if (sortable.includes(field)) onSort?.(field);
  }

  /** An identifier never wraps; the scroll container carries the width. */
  function isIdentifier(field: FieldSpec): boolean {
    return field.type === "digest" || field.type === "id";
  }

  function isNumeric(field: FieldSpec): boolean {
    return field.type === "integer" || field.type === "number";
  }

  function cellClass(field: FieldSpec, mono: boolean): string {
    const classes = [];
    if (mono) classes.push("mono");
    if (isNumeric(field)) classes.push("num");
    if (isIdentifier(field)) classes.push("nowrap");
    return classes.join(" ");
  }
</script>

<div class="table-scroll">
  <table class:dense={density === "compact"}>
    {#if caption}
      <caption>{caption}</caption>
    {/if}
    <thead>
      <tr>
        {#if selectable}
          <th scope="col" class="select">
            <input
              type="checkbox"
              aria-label="Select all rows"
              checked={allSelected}
              onchange={(event) => onSelectAll?.(event.currentTarget.checked)}
            />
          </th>
        {/if}
        {#each columns as column (column.field.name)}
          <th
            scope="col"
            data-column={column.field.name}
            aria-sort={sortState(column.field.name)}
            class:num={isNumeric(column.field)}
          >
            {#if sortable.includes(column.field.name) && onSort}
              <button type="button" class="sort" onclick={() => toggle(column.field.name)}>
                {column.label}
                <span aria-hidden="true" class="sort-mark">
                  {sort?.field === column.field.name ? (sort.direction === "asc" ? "▲" : "▼") : "↕"}
                </span>
              </button>
            {:else}
              {column.label}
            {/if}
          </th>
        {/each}
        {#if actions}
          <th scope="col" class="actions"><span class="visually-hidden">Actions</span></th>
        {/if}
      </tr>
    </thead>
    <tbody>
      {#if rows.length === 0}
        <tr>
          <td colspan={columnCount} class="empty-cell">
            <div class="empty">
              <p>{empty}</p>
              {#if emptyAction}{@render emptyAction()}{/if}
            </div>
          </td>
        </tr>
      {:else}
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
              {@const field = columns.find((column) => column.field.name === cell.field)?.field}
              <td
                data-field={fieldPrefix === undefined ? cell.field : `${fieldPrefix}[${index}].${cell.field}`}
                data-value={cell.dataValue}
                class={field ? cellClass(field, cell.mono) : cell.mono ? "mono" : ""}
              >
                {cell.display}
              </td>
            {/each}
            {#if actions}
              <td class="actions">{@render actions(row, index)}</td>
            {/if}
          </tr>
        {/each}
      {/if}
    </tbody>
  </table>
</div>

<style>
  table.dense th,
  table.dense td {
    padding: var(--space-1) var(--space-2);
    font-size: var(--text-xs);
  }

  th[aria-sort="ascending"],
  th[aria-sort="descending"] {
    color: var(--accent);
  }

  .sort {
    background: transparent;
    border: 0;
    padding: 0;
    color: inherit;
    font: inherit;
    text-transform: inherit;
    letter-spacing: inherit;
    cursor: pointer;
    display: inline-flex;
    gap: var(--space-1);
    align-items: center;
  }

  .sort-mark {
    color: var(--text-faint);
    font-size: 0.7em;
  }

  .select {
    width: 2rem;
    text-align: center;
  }

  td.actions {
    white-space: nowrap;
    text-align: right;
  }

  .empty-cell {
    padding: 0;
  }

  .empty-cell .empty {
    border: 0;
    border-radius: 0;
  }
</style>
