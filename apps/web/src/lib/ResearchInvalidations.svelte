<script lang="ts">
  /**
   * The append-only invalidation tombstones.
   *
   * A tombstone survives artifact cleanup, so an empty list is a real state:
   * no invalidation has been recorded for this profile.
   */
  import RawJson from "./RawJson.svelte";
  import RecordTable from "./RecordTable.svelte";
  import { VIEWS } from "./generated/contract";
  import type { InvalidationRecord } from "./research";
  import type { Formatters, Labels } from "./recordView";

  let { invalidations }: { invalidations: readonly InvalidationRecord[] } = $props();

  const labels: Labels = {
    invalidation_id: "Invalidation",
    date: "Date",
    commit: "Commit",
    removed: "Removed",
    reason: "Reason",
    superseded_by: "Superseded by",
    created_at: "Created",
  };

  const formatters: Formatters = {
    created_at: (value) => utc(String(value)),
  };

  function utc(value: string): string {
    return value.replace("T", " ").replace(".000Z", "Z");
  }
</script>

<div class="invalidations">
  <RecordTable
    view={VIEWS.InvalidationRecord}
    rows={invalidations}
    labels={labels}
    formatters={formatters}
    rowKey={(row) => (row as InvalidationRecord).invalidation_id}
    empty="No invalidation tombstone has been recorded in this profile."
  />
  <RawJson value={invalidations} label="Raw invalidation rows" />
</div>

<style>
  .invalidations {
    display: grid;
    gap: var(--space-2);
  }
</style>
