<script lang="ts">
  /**
   * One improvement run's detail and comparison control.
   *
   * The generated `ImprovementRunDetail` view supplies every field; the
   * emphasis above it makes the canonical digest, the pipeline run, and the
   * baseline visible before the long manifest. Archive and erase read the
   * list row's server-owned `allowed_actions`, while compare reads the detail's.
   */
  import ActionButton from "./ActionButton.svelte";
  import CopyableId from "./CopyableId.svelte";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import StatusBadge from "./StatusBadge.svelte";
  import { VIEWS } from "./generated/contract";
  import type {
    BaselineRecord,
    ImprovementRunDetail,
    ImprovementRunSummary,
  } from "./research";
  import { compare } from "./research.svelte";
  import type { Formatters, Labels } from "./recordView";

  let {
    detail,
    summary,
    baselines,
    archiving,
    erasing,
    onArchive,
    onErase,
    onStep,
  }: {
    detail: ImprovementRunDetail;
    summary: ImprovementRunSummary | null;
    baselines: readonly BaselineRecord[];
    archiving: boolean;
    erasing: boolean;
    onArchive: () => void;
    onErase: () => void;
    onStep: (id: string) => void;
  } = $props();

  let compareBaseline = $state("");
  let currentId: string | null = null;

  $effect(() => {
    if (detail.improvement_id !== currentId) {
      currentId = detail.improvement_id;
      compareBaseline = "";
    }
  });

  const labels: Labels = {
    improvement_id: "Improvement",
    tier: "Tier",
    state: "State",
    decision: "Decision",
    decision_note: "Decision note",
    manifest: "Manifest",
    "manifest.schema": "Schema",
    "manifest.improvement_id": "Manifest improvement",
    "manifest.tier": "Manifest tier",
    "manifest.hypothesis": "Hypothesis",
    "manifest.created_utc": "Manifest created",
    "manifest.changed": "Changed",
    "manifest.frozen": "Frozen",
    "manifest.partition": "Partition",
    "manifest.data_version": "Data version",
    "manifest.config_id": "Config id",
    "manifest.criteria_id": "Criteria id",
    "manifest.green_criteria": "Green criteria",
    "manifest.holdout_access": "Holdout access",
    "manifest.baseline": "Baseline",
    "manifest.code_commit": "Code commit",
    "manifest.seed": "Seed",
    "manifest.command": "Command",
    "manifest.analytics": "Analytics",
    pipeline_run_id: "Pipeline run",
    canonical_digest: "Canonical digest",
    created_at: "Created",
    submitted_at: "Submitted",
    decided_at: "Decided",
    allowed_actions: "Allowed actions",
  };

  const dateFormatters: Formatters = {
    created_at: (value) => utc(String(value)),
    submitted_at: (value) => utc(String(value)),
    decided_at: (value) => utc(String(value)),
    "manifest.created_utc": (value) => utc(String(value)),
    "manifest.green_criteria": (value) => JSON.stringify(value),
    "manifest.frozen": (value) =>
      Array.isArray(value) ? value.join(", ") : String(value),
  };

  function utc(value: string): string {
    return value.replace("T", " ").replace(".000Z", "Z");
  }

  async function compareSelected(): Promise<void> {
    const baseline = compareBaseline.trim();
    await compare(
      detail.improvement_id,
      baseline === "" ? undefined : baseline,
    );
  }
</script>

<div class="detail">
  <header class="row">
    <div>
      <div class="row tight">
        <h3>{detail.improvement_id}</h3>
        <StatusBadge status={detail.state} />
      </div>
      <p class="muted">{detail.manifest.hypothesis}</p>
    </div>
    <span class="spacer"></span>
    <div class="row">
      {#if detail.allowed_actions?.includes("submit")}
        <button type="button" class="ghost" onclick={() => onStep("submit")}>
          Submit in step 3
        </button>
      {/if}
      {#if summary}
        <ActionButton
          record={summary}
          action="archive"
          label={archiving ? "Archiving…" : "Archive"}
          testId="research-archive"
          onAction={() => void onArchive()}
          disabled={archiving || erasing}
        />
        <ActionButton
          record={summary}
          action="erase"
          label={erasing ? "Erasing…" : "Erase"}
          testId="research-erase"
          onAction={() => void onErase()}
          disabled={archiving || erasing}
        />
      {/if}
    </div>
  </header>

  <div class="run-meta" data-testid="research-run-meta">
    <div>
      <span class="muted small">Canonical digest</span>
      {#if detail.canonical_digest}
        <CopyableId
          value={detail.canonical_digest}
          label="Canonical digest"
        />
      {:else}
        <span class="mono">not linked yet</span>
      {/if}
    </div>
    <div>
      <span class="muted small">Pipeline run</span>
      {#if detail.pipeline_run_id}
        <CopyableId
          value={detail.pipeline_run_id}
          label="Pipeline run"
        />
      {:else}
        <span class="mono">not submitted</span>
      {/if}
    </div>
    <div>
      <span class="muted small">Baseline</span>
      <span class="mono">
        {detail.manifest.baseline ?? "current accepted baseline"}
      </span>
    </div>
  </div>

  <div data-testid="research-detail-fields">
    <RecordDetail
      view={VIEWS.ImprovementRunDetail}
      value={detail}
      labels={labels}
      formatters={dateFormatters}
    />
  </div>
  <RawJson value={detail} label="Raw improvement run" testId="research-raw" />

  <div class="row compare">
    <label>
      <span class="muted small">Comparison baseline</span>
      <select bind:value={compareBaseline} aria-label="Comparison baseline">
        <option value="">Current accepted baseline</option>
        {#each baselines as baseline (baseline.baseline_id)}
          <option value={baseline.baseline_id}>
            {baseline.baseline_id} · {baseline.tier}
          </option>
        {/each}
      </select>
    </label>
    <ActionButton
      record={detail}
      action="compare"
      label="Compare with baseline"
      testId="research-compare-action"
      onAction={() => void compareSelected()}
    />
    <span class="muted small">
      The comparison reads published numbers; it never recomputes a metric.
    </span>
  </div>
</div>

<style>
  .detail {
    display: grid;
    gap: var(--space-3);
  }

  .run-meta {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(15rem, 1fr));
    gap: var(--space-2);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: var(--space-2);
  }

  .run-meta > div {
    display: grid;
    gap: 2px;
    min-width: 0;
  }

  .compare {
    align-items: end;
  }

  .compare label {
    display: grid;
    gap: var(--space-1);
  }

  .compare select {
    min-width: 18rem;
  }
</style>
