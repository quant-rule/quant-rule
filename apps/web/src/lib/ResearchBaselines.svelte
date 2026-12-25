<script lang="ts">
  /**
   * The accepted-baseline registry.
   *
   * The table and the per-tier control both read the same append-only rows.
   * A tier with no accepted baseline is an ordinary empty state, not an error.
   */
  import RecordTable from "./RecordTable.svelte";
  import { VIEWS } from "./generated/contract";
  import type { BaselineRecord, ImprovementTier } from "./research";
  import { showBaseline } from "./research.svelte";
  import type { Formatters, Labels } from "./recordView";

  let {
    baselines,
    tierValues,
  }: {
    baselines: readonly BaselineRecord[];
    tierValues: readonly string[];
  } = $props();

  let tier = $state<ImprovementTier>("model");

  const labels: Labels = {
    baseline_id: "Baseline",
    tier: "Tier",
    model_version: "Model version",
    run_id: "Run",
    improvement_id: "Improvement",
    accepted_by: "Accepted by",
    accepted_on: "Accepted on",
    scope: "Scope",
    supersedes: "Supersedes",
    created_at: "Created",
  };

  const formatters: Formatters = {
    created_at: (value) => utc(String(value)),
  };

  function utc(value: string): string {
    return value.replace("T", " ").replace(".000Z", "Z");
  }

  function show(value: ImprovementTier): void {
    tier = value;
    void showBaseline(value);
  }
</script>

<div class="baselines">
  <RecordTable
    view={VIEWS.BaselineRecord}
    rows={baselines}
    labels={labels}
    formatters={formatters}
    rowKey={(row) => (row as BaselineRecord).baseline_id}
    empty="No baseline has been accepted in this profile yet. An accepted research decision appends one."
  >
    {#snippet actions(row)}
      {@const item = row as BaselineRecord}
      <button class="ghost" onclick={() => show(item.tier)}>
        Show {item.tier}
      </button>
    {/snippet}
  </RecordTable>

  <div class="row">
    <label>
      <span class="muted small">Baseline tier</span>
      <select bind:value={tier} aria-label="Baseline tier">
        {#each tierValues as item (item)}
          <option value={item}>{item}</option>
        {/each}
      </select>
    </label>
    <button type="button" class="ghost" onclick={() => show(tier)}>Show baseline</button>
  </div>
</div>

<style>
  .baselines {
    display: grid;
    gap: var(--space-2);
  }

  .row label {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }
</style>
