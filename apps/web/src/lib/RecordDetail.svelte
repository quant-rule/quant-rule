<script lang="ts">
  /**
   * A label/value detail rendered from a generated `ViewSpec`.
   *
   * Nested objects expand through their declared view and arrays through their
   * item view, so every published field appears as a path with its raw value in
   * `data-value`.
   */
  import type { ViewSpec } from "./generated/contract";
  import { detailRows, type Formatters, type Labels } from "./recordView";

  let {
    view,
    value,
    labels,
    formatters,
    testIds,
  }: {
    view: ViewSpec;
    value: unknown;
    labels?: Labels;
    formatters?: Formatters;
    testIds?: Readonly<Record<string, string>>;
  } = $props();

  const rows = $derived(detailRows(view, value, { labels, formatters, testIds }));
</script>

<table class="record-detail">
  <tbody>
    {#each rows as row (row.path)}
      <tr class:container={row.container} data-testid={row.testId}>
        <th style={`padding-left: ${0.55 + row.depth * 1.1}rem`}>{row.label}</th>
        <td data-field={row.path} data-value={row.dataValue} class:mono={row.mono}>
          {row.display}
        </td>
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
    padding: 0.35rem 0.5rem;
    border-bottom: 1px solid var(--line);
    vertical-align: top;
  }

  th {
    color: var(--muted);
    font-weight: 500;
    white-space: nowrap;
  }

  tr.container td {
    color: var(--muted);
  }
</style>
