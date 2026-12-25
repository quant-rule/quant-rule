<script lang="ts">
  /**
   * One accepted baseline, rendered from its generated view.
   *
   * The raw JSON stays behind a disclosure; the labelled fields carry the
   * `data-field`/`data-value` seam.
   */
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import { VIEWS } from "./generated/contract";
  import type { BaselineRecord } from "./research";
  import type { Formatters, Labels } from "./recordView";

  let { baseline }: { baseline: BaselineRecord } = $props();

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
</script>

<div class="baseline-detail">
  <RecordDetail
    view={VIEWS.BaselineRecord}
    value={baseline}
    labels={labels}
    formatters={formatters}
  />
  <RawJson value={baseline} label="Raw baseline" />
</div>

<style>
  .baseline-detail {
    display: grid;
    gap: var(--space-2);
    margin-top: var(--space-2);
    border-top: 1px solid var(--line);
    padding-top: var(--space-2);
  }
</style>
