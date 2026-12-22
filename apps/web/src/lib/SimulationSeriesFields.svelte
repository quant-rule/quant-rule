<script lang="ts">
  /**
   * The published series fields for one simulation chart window.
   */
  import { VIEWS } from "./generated/contract";
  import { defaultDisplay, getPath, jsonValue, labelFor } from "./recordView";
  import type { ChartSeries } from "./chart/types";

  let { series }: { series: ChartSeries } = $props();
</script>

<details class="series-fields" data-testid="sim-series-fields">
  <summary>Series fields</summary>
  <table>
    <tbody>
      {#each VIEWS.SimulationSeries.fields as field (field.name)}
        {@const value = getPath(series, field.name)}
        <tr>
          <th>{labelFor(field.name)}</th>
          <td data-field={field.name} data-value={jsonValue(value)}>
            {defaultDisplay(value)}
          </td>
        </tr>
      {/each}
      {#each VIEWS.PanelView.fields as field (field.name)}
        {@const value = getPath(series.panel, field.name)}
        <tr>
          <th>Panel · {labelFor(field.name)}</th>
          <td data-field={`panel.${field.name}`} data-value={jsonValue(value)}>
            {defaultDisplay(value)}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</details>

<style>
  .series-fields {
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.4rem 0.6rem;
    background: var(--panel);
  }

  .series-fields summary {
    color: var(--muted);
    cursor: pointer;
  }

  .series-fields table {
    width: 100%;
    border-collapse: collapse;
    margin-top: 0.4rem;
    font-size: 0.85rem;
  }

  .series-fields th,
  .series-fields td {
    text-align: left;
    padding: 0.2rem 0.4rem;
    border-bottom: 1px solid var(--line);
    vertical-align: top;
  }
</style>
