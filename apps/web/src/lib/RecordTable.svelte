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

  let {
    view,
    rows,
    labels,
    formatters,
    rowKey,
    actions,
    caption,
  }: {
    view: ViewSpec;
    rows: readonly unknown[];
    labels?: Labels;
    formatters?: Formatters;
    rowKey?: (row: unknown, index: number) => string;
    actions?: Snippet<[unknown, number]>;
    caption?: string;
  } = $props();

  const columns = $derived(tableColumns(view, labels));

  function key(row: unknown, index: number): string {
    return rowKey?.(row, index) ?? String(index);
  }
</script>

<table>
  {#if caption}
    <caption>{caption}</caption>
  {/if}
  <thead>
    <tr>
      {#each columns as column (column.field.name)}
        <th>{column.label}</th>
      {/each}
      {#if actions}
        <th></th>
      {/if}
    </tr>
  </thead>
  <tbody>
    {#each rows as row, index (key(row, index))}
      <tr>
        {#each tableCells(view, row, formatters) as cell (cell.field)}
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

  td.actions {
    white-space: nowrap;
    text-align: right;
  }
</style>
