<script lang="ts">
  import type { StageState } from "./types";

  let {
    status = $bindable(""),
    limit = $bindable(50),
    busy = false,
    apply,
  }: {
    status: "" | StageState;
    limit: number;
    busy: boolean;
    apply: () => void;
  } = $props();

  const states: StageState[] = [
    "queued",
    "running",
    "succeeded",
    "failed",
    "cancelled",
  ];
</script>

<div class="row filters" aria-label="Stage filters">
  <label>
    <span class="muted small">Status</span>
    <select bind:value={status} onchange={apply} disabled={busy} aria-label="Stage status">
      <option value="">all</option>
      {#each states as state (state)}<option value={state}>{state}</option>{/each}
    </select>
  </label>
  <label>
    <span class="muted small">Limit</span>
    <input
      bind:value={limit}
      type="number"
      min="1"
      max="200"
      onchange={apply}
      disabled={busy}
      aria-label="Stage limit"
      class="mono"
      data-field="limit"
      data-value={JSON.stringify(limit)}
    />
  </label>
</div>

<style>
  .filters {
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  label {
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }

  select,
  input {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.25rem 0.45rem;
  }

  input {
    width: 5rem;
  }
</style>
