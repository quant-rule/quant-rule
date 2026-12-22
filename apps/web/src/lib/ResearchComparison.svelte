<script lang="ts">
  /**
   * The published-number comparison.
   *
   * Candidate, baseline, and delta are the server's numbers; unit and
   * improvement direction come from the published `RunMetrics` contract. The
   * outcome is the sign of the delta read against that direction, never a new
   * measurement. A metric outside `RunMetrics` is shown as a published number
   * with no declared direction.
   */
  import { connection } from "./connection.svelte";
  import CopyableId from "./CopyableId.svelte";
  import EmptyState from "./EmptyState.svelte";
  import RawJson from "./RawJson.svelte";
  import {
    formatDecimal,
    formatField,
    formatInteger,
    formatPercent,
  } from "./format";
  import { metricSpec, metricUnit } from "./criteria";
  import DocumentEmailAction from "./DocumentEmailAction.svelte";
  import DocumentExportAction from "./DocumentExportAction.svelte";
  import type { EvidenceDigest } from "./documentExport";
  import { printDocument } from "./printDocument";
  import type { CriteriaResult, ImprovementComparison } from "./research";

  let { comparison }: { comparison: ImprovementComparison } = $props();

  function comparisonEvidence(comparison: ImprovementComparison): EvidenceDigest[] {
    return [
      {
        label: "Candidate digest — published evidence, unchanged",
        value: comparison.candidate_digest,
        note: "The published comparison remains the evidence.",
      },
      {
        label: "Baseline digest — published evidence, unchanged",
        value: comparison.baseline_digest,
        note: "The selected baseline remains the evidence.",
      },
    ];
  }

  // The model comparison reads `model/report.json` fields that the generated
  // contract does not declare as portfolio metrics. These are presentation
  // units and directions for those published fields, not a second metric.
  const MODEL_UNITS: Readonly<Record<string, string>> = {
    bars: "bars",
    expected_bars: "bars",
    missing_bars: "bars",
    coverage_share: "fraction",
    session_expected_bars: "bars",
    session_missing_bars: "bars",
    session_coverage_share: "fraction",
  };

  const MODEL_DIRECTIONS: Readonly<Record<string, string>> = {
    coverage_share: "higher",
    session_coverage_share: "higher",
    missing_bars: "lower",
    session_missing_bars: "lower",
  };

  function modelField(name: string): string {
    const dot = name.lastIndexOf(".");
    return dot === -1 ? name : name.slice(dot + 1);
  }

  function unitFor(name: string): string {
    return metricSpec(name) !== undefined
      ? metricUnit(name)
      : (MODEL_UNITS[modelField(name)] ?? "number");
  }

  function directionOf(name: string): string {
    const spec = metricSpec(name);
    if (spec !== undefined) {
      return spec.direction ?? "—";
    }
    return MODEL_DIRECTIONS[modelField(name)] ?? "—";
  }

  function metricText(name: string, value: unknown): string {
    if (value === null || value === undefined) {
      return "—";
    }
    const spec = metricSpec(name);
    if (spec !== undefined) {
      return formatField(spec, value);
    }
    const field = modelField(name);
    if (MODEL_UNITS[field] === "fraction") {
      return formatPercent(value);
    }
    if (typeof value === "number") {
      return Number.isInteger(value) ? formatInteger(value) : formatDecimal(value);
    }
    return String(value);
  }

  function deltaText(name: string, value: unknown): string {
    const text = metricText(name, value);
    return typeof value === "number" && value > 0 && !text.startsWith("+")
      ? `+${text}`
      : text;
  }

  function outcome(name: string, value: unknown): string {
    if (typeof value !== "number" || !Number.isFinite(value)) {
      return "—";
    }
    if (value === 0) {
      return "unchanged";
    }
    const wanted = directionOf(name);
    if (wanted === "higher") {
      return value > 0 ? "better" : "worse";
    }
    if (wanted === "lower") {
      return value < 0 ? "better" : "worse";
    }
    return "changed";
  }

  function tone(result: string): string {
    if (result === "better") {
      return "ok";
    }
    if (result === "worse") {
      return "error";
    }
    return "";
  }

  function criterionText(
    criterion: CriteriaResult,
    value: number | null,
  ): string {
    if (value === null) {
      return "—";
    }
    const spec = metricSpec(criterion.metric);
    if (spec !== undefined) {
      return formatField(spec, value);
    }
    if (MODEL_UNITS[modelField(criterion.metric)] === "fraction") {
      return formatPercent(value);
    }
    return `${formatDecimal(value)}${criterion.unit ? ` ${criterion.unit}` : ""}`;
  }
</script>

<div class="comparison">
  <div class="row">
    <h4>Comparison</h4>
    <span class="badge">candidate vs baseline</span>
    <span class="spacer"></span>
    <span class="muted small">
      Unit and direction come from the published metric contract.
    </span>
  </div>
  <div class="action-groups" data-testid="research-export">
    <div class="action-group">
      <span class="action-group-label">Export</span>
      <div class="row action-row">
        <DocumentExportAction
          kind="research_comparison"
          sourceId={comparison.improvement_id}
          baselineId={comparison.baseline_id}
          testId="research-export-pdf"
          errorTestId="research-export-error"
          evidence={comparisonEvidence(comparison)}
        />
        <button
          type="button"
          data-testid="research-compare-print"
          onclick={() => printDocument()}
        >Print</button>
      </div>
      <p class="muted xs">
        Download PDF verifies the server-generated document before saving. Print opens your browser print dialog and is not the verified PDF.
      </p>
    </div>
    <div class="action-group share-group">
      <span class="action-group-label">Share</span>
      <DocumentEmailAction
        documentKind="research_comparison"
        sourceId={comparison.improvement_id}
        baselineId={comparison.baseline_id}
        label="Email comparison to me"
        containerTestId="research-email"
      />
    </div>
  </div>

  <div class="print-only print-header" data-testid="research-compare-print-header">
    <h1>QuantRule research comparison</h1>
    <p class="mono">Improvement {comparison.improvement_id}</p>
    <p class="mono">Candidate digest {comparison.candidate_digest ?? "not linked"}</p>
    <p class="mono">Baseline digest {comparison.baseline_digest ?? "not linked"}</p>
    <p class="mono">Image digest {connection().health?.image_digest ?? "unavailable"}</p>
    <p>Printed from the published comparison. No value is recomputed.</p>
    <p>Canonical evidence remains the published comparison; this printout is a presentation copy.</p>
  </div>

  <div class="meta" data-testid="research-compare-meta">
    <div>
      <span class="muted small">Improvement</span>
      <span class="mono" data-field="improvement_id" data-value={JSON.stringify(comparison.improvement_id)}>
        {comparison.improvement_id}
      </span>
    </div>
    <div>
      <span class="muted small">Tier</span>
      <span data-field="tier" data-value={JSON.stringify(comparison.tier)}>{comparison.tier}</span>
    </div>
    <div>
      <span class="muted small">Candidate run</span>
      <CopyableId
        value={comparison.candidate_run_id}
        label="Candidate run"
        field="candidate_run_id"
        dataValue={JSON.stringify(comparison.candidate_run_id)}
      />
    </div>
    <div>
      <span class="muted small">Candidate digest</span>
      {#if comparison.candidate_digest}
        <CopyableId
          value={comparison.candidate_digest}
          label="Candidate digest"
          field="candidate_digest"
          dataValue={JSON.stringify(comparison.candidate_digest)}
        />
      {:else}
        <span class="mono" data-field="candidate_digest" data-value="null">not linked</span>
      {/if}
    </div>
    <div>
      <span class="muted small">Baseline</span>
      <span class="mono" data-field="baseline_id" data-value={JSON.stringify(comparison.baseline_id)}>
        {comparison.baseline_id ?? "current accepted baseline"}
      </span>
    </div>
    <div>
      <span class="muted small">Baseline digest</span>
      {#if comparison.baseline_digest}
        <CopyableId
          value={comparison.baseline_digest}
          label="Baseline digest"
          field="baseline_digest"
          dataValue={JSON.stringify(comparison.baseline_digest)}
        />
      {:else}
        <span class="mono" data-field="baseline_digest" data-value="null">not available</span>
      {/if}
    </div>
  </div>

  {#if comparison.note}
    <p
      class="notice"
      role="status"
      data-testid="research-compare-note"
      data-field="note"
      data-value={JSON.stringify(comparison.note)}
    >
      {comparison.note}
    </p>
  {/if}

  {#if comparison.rows.length === 0}
    <div data-field="rows" data-value={JSON.stringify(comparison.rows)}>
      <EmptyState
        title="No metric rows"
        description="The comparison returned no published number to show."
      />
    </div>
  {:else}
    <div
      class="table-scroll"
      data-field="rows"
      data-value={JSON.stringify(comparison.rows)}
    >
      <table data-testid="research-compare-rows">
        <caption class="muted small">
          Direction is the improvement direction declared by the metric;
          outcome applies it to the signed delta.
        </caption>
        <thead>
          <tr>
            <th scope="col">Metric</th>
            <th scope="col">Unit</th>
            <th scope="col" class="num">Candidate</th>
            <th scope="col" class="num">Baseline</th>
            <th scope="col" class="num">Delta</th>
            <th scope="col">Direction</th>
            <th scope="col">Outcome</th>
          </tr>
        </thead>
        <tbody>
          {#each comparison.rows as row (row.metric)}
            {@const result = outcome(row.metric, row.delta)}
            <tr>
              <td class="mono">{row.metric}</td>
              <td class="muted small">{unitFor(row.metric)}</td>
              <td
                class="mono num"
                data-field={`rows.${row.metric}.candidate`}
                data-value={JSON.stringify(row.candidate)}
              >
                {metricText(row.metric, row.candidate)}
              </td>
              <td
                class="mono num"
                data-field={`rows.${row.metric}.baseline`}
                data-value={JSON.stringify(row.baseline)}
              >
                {metricText(row.metric, row.baseline)}
              </td>
              <td
                class="mono num"
                data-field={`rows.${row.metric}.delta`}
                data-value={JSON.stringify(row.delta)}
              >
                {deltaText(row.metric, row.delta)}
              </td>
              <td>{directionOf(row.metric)}</td>
              <td>
                <span
                  class="badge {tone(result)}"
                  data-field={`rows.${row.metric}.outcome`}
                  data-value={JSON.stringify(result)}
                >
                  {result}
                </span>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}

  {#if comparison.criteria_note}
    <p
      class="muted small"
      data-testid="research-criteria-note"
      data-field="criteria_note"
      data-value={JSON.stringify(comparison.criteria_note)}
    >
      {comparison.criteria_note}
    </p>
  {/if}

  {#if comparison.criteria.length > 0}
    <h4>Green criteria</h4>
    <div
      class="table-scroll"
      data-field="criteria"
      data-value={JSON.stringify(comparison.criteria)}
    >
      <table data-testid="research-criteria">
        <thead>
          <tr><th>Metric</th><th>Rule</th><th>Target</th><th>Observed</th><th>Passed</th><th>Reason</th></tr>
        </thead>
        <tbody>
          {#each comparison.criteria as criterion (criterion.metric + criterion.operator + criterion.target)}
            <tr>
              <td>{criterion.metric}</td>
              <td>{criterion.operator}</td>
              <td class="mono">{criterionText(criterion, criterion.target)}</td>
              <td class="mono">{criterionText(criterion, criterion.observed)}</td>
              <td><span class="badge {criterion.passed ? "ok" : "error"}">{criterion.passed ? "pass" : "fail"}</span></td>
              <td>{criterion.reason ?? "—"}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <div data-field="criteria" data-value={JSON.stringify(comparison.criteria)}>
      <p class="muted small">No structured green criteria were published.</p>
    </div>
  {/if}

  <RawJson value={comparison} label="Raw comparison" />
</div>

<style>
  .comparison {
    display: grid;
    gap: var(--space-2);
    border-top: 1px solid var(--line);
    padding-top: var(--space-3);
  }

  .meta {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(15rem, 1fr));
    gap: var(--space-2);
  }

  .meta > div {
    display: grid;
    gap: 2px;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: var(--space-2);
    min-width: 0;
  }
</style>
