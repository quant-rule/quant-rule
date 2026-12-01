<script lang="ts">
  /**
   * The structured green-criteria editor.
   *
   * The server validates the schema; this editor only produces the documented
   * `{ criteria: [...] }` object. A legacy free-form object is still accepted by
   * the shell, but the browser preflight always submits the structured shape.
   */

  import {
    CRITERIA_OPERATORS,
    emptyCriterion,
    type CriterionRow,
  } from "./criteria";

  let { rows = $bindable() }: { rows: CriterionRow[] } = $props();

  function add(): void {
    rows = [...rows, emptyCriterion()];
  }

  function remove(index: number): void {
    rows = rows.filter((_, at) => at !== index);
  }
</script>

<div class="criteria" data-testid="criteria-editor">
  <div class="head">
    <h4>Green criteria</h4>
    <button type="button" class="ghost" onclick={add}>Add criterion</button>
  </div>
  <p class="muted small">
    Each row is one pre-registered rule. The server evaluates it against the
    published comparison; a legacy object is accepted but not scored.
  </p>
  <table>
    <thead>
      <tr><th>Metric</th><th>Operator</th><th>Target</th><th>Unit</th><th></th></tr>
    </thead>
    <tbody>
      {#each rows as row, index (index)}
        <tr>
          <td>
            <input
              aria-label={`Criterion ${index + 1} metric`}
              placeholder="profit_factor"
              bind:value={row.metric}
            />
          </td>
          <td>
            <select aria-label={`Criterion ${index + 1} operator`} bind:value={row.operator}>
              {#each CRITERIA_OPERATORS as operator (operator)}<option value={operator}>{operator}</option>{/each}
            </select>
          </td>
          <td>
            <input
              aria-label={`Criterion ${index + 1} target`}
              type="text"
              inputmode="decimal"
              placeholder="1.2"
              bind:value={row.target}
            />
          </td>
          <td>
            <input
              aria-label={`Criterion ${index + 1} unit`}
              placeholder="ratio"
              bind:value={row.unit}
            />
          </td>
          <td>
            <button type="button" class="ghost" aria-label={`Remove criterion ${index + 1}`} onclick={() => remove(index)}>
              Remove
            </button>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .criteria { display: grid; gap: 0.5rem; }
  .head { display: flex; justify-content: space-between; align-items: center; gap: 0.5rem; }
  h4 { margin: 0; }
  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; padding: 0.3rem 0.4rem; vertical-align: middle; }
  th { color: var(--muted); font-weight: 500; font-size: 0.78rem; }
  input, select { width: 100%; background: #0d1219; color: var(--text); border: 1px solid var(--line); border-radius: 8px; padding: 0.35rem 0.45rem; font: inherit; }
  .ghost { background: transparent; border-color: var(--line); }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; }
</style>
