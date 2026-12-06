<script lang="ts">
  /**
   * The pre-registered cells and the lifecycle state each one publishes.
   *
   * The state is read from the programme record. The client never turns a
   * missing state into "passed", and it never infers a result from the links.
   */
  import StatusBadge from "./StatusBadge.svelte";
  import type { ProgrammeCell } from "./programme";

  type CellView = ProgrammeCell & {
    state?: string | null;
    cell_state?: string | null;
    status?: string | null;
    result?: string | null;
    family_state?: string | null;
  };

  let { cells }: { cells: readonly CellView[] } = $props();

  function stateOf(cell: CellView): string | null {
    const value =
      cell.state ?? cell.cell_state ?? cell.status ?? cell.result ?? null;
    return typeof value === "string" && value.trim() !== "" ? value : null;
  }

  function toneOf(state: string): "ok" | "warn" | "error" | "info" | "neutral" {
    const code = state.trim().toLowerCase();
    if (["passed", "pass", "accepted", "succeeded", "survives"].includes(code)) {
      return "ok";
    }
    if (["failed", "fail", "no_edge", "no-edge", "rejected", "invalidated"].includes(code)) {
      return "error";
    }
    if (["retired", "stopped", "development_only", "underpowered", "blocked"].includes(code)) {
      return "warn";
    }
    if (["pending", "untested", "pre_registered", "queued", "running", "submitted"].includes(code)) {
      return "info";
    }
    return "neutral";
  }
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
            <th>State</th>
            <th>Primary</th>
          </tr>
        </thead>
        <tbody>
          {#each cells as cell (cell.cell_id)}
            {@const state = stateOf(cell)}
            <tr>
              <td class="mono nowrap">{cell.cell_id}</td>
              <td>{cell.hypothesis}</td>
              <td class="mono small">
                {cell.family}
                {#if cell.family_state}
                  <span class="badge">{cell.family_state}</span>
                {/if}
              </td>
              <td data-field="state" data-value={JSON.stringify(state)}>
                {#if state}
                  <StatusBadge status={state} tone={toneOf(state)} />
                {:else}
                  <span class="badge">not published</span>
                {/if}
              </td>
              <td>{cell.primary ? "yes" : "no"}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="muted xs">
      A cell state is published by the programme record. When the record carries
      none, this screen says so instead of inferring a pass or a failure from a
      linked run.
    </p>
  {/if}
</section>

<style>
  td[data-field="state"] {
    min-width: 8rem;
  }
</style>
