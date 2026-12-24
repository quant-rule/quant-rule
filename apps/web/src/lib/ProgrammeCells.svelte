<script lang="ts">
  /**
   * The pre-registered cells and their contract fields.
   *
   * The programme cell view publishes identity, hypothesis, family, and
   * primary flag. The client never invents a lifecycle state or reads an
   * undeclared alias; a cell outcome is read from a linked improvement record.
   */
  import type { ProgrammeCell } from "./programme";

  let { cells }: { cells: readonly ProgrammeCell[] } = $props();
</script>

<section class="card" data-testid="programme-cells">
  <div class="row">
    <h3>Pre-registered cells</h3>
    <span class="spacer"></span>
    <span class="badge">pre-registered</span>
  </div>

  {#if cells.length === 0}
    <p class="muted small">No cells are declared by this programme record.</p>
  {:else}
    <div class="table-scroll">
      <table>
        <thead>
          <tr>
            <th>Cell</th>
            <th>Hypothesis</th>
            <th>Family</th>
            <th>Primary</th>
          </tr>
        </thead>
        <tbody>
          {#each cells as cell (cell.cell_id)}
            <tr>
              <td class="mono nowrap">{cell.cell_id}</td>
              <td>{cell.hypothesis}</td>
              <td class="mono small">{cell.family}</td>
              <td>{cell.primary ? "yes" : "no"}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="muted xs">
      A cell's result is read from its linked improvement run records, not
      invented from the programme cell definition.
    </p>
  {/if}
</section>
