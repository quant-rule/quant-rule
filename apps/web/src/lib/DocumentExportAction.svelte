<script lang="ts">
  /**
   * One verified server-document download action and its receipt.
   *
   * The button is the only trigger; the shared verifier decides whether bytes
   * may be saved. A failure never produces a receipt or a download.
   *
   * The shell export's `format` (pdf) and local `out` path options are local
   * adapters; the browser always receives the PDF and lets its download dialog
   * choose where the verified bytes are saved.
   */
  import {
    documentErrorText,
    downloadResearchComparisonPdf,
    downloadRunReportPdf,
    downloadSimulationReviewPdf,
    type DocumentKind,
    type EvidenceDigest,
    type VerifiedDocumentExport,
  } from "./documentExport";
  import DocumentExportReceipt from "./DocumentExportReceipt.svelte";

  let {
    kind,
    sourceId,
    baselineId = null,
    testId,
    errorTestId,
    evidence = [],
    disabled = false,
  }: {
    kind: DocumentKind;
    sourceId: string;
    baselineId?: string | null;
    testId: string;
    errorTestId: string;
    evidence?: EvidenceDigest[];
    disabled?: boolean;
  } = $props();

  let busy = $state(false);
  let result = $state<VerifiedDocumentExport | null>(null);
  let error = $state<string | null>(null);

  async function download(): Promise<void> {
    if (busy || disabled || sourceId.length === 0) return;
    busy = true;
    error = null;
    result = null;
    try {
      if (kind === "run_report") {
        result = await downloadRunReportPdf(sourceId, evidence);
      } else if (kind === "research_comparison") {
        result = await downloadResearchComparisonPdf(sourceId, baselineId, evidence);
      } else {
        result = await downloadSimulationReviewPdf(sourceId, evidence);
      }
    } catch (failure) {
      error = documentErrorText(failure);
    } finally {
      busy = false;
    }
  }
</script>

{#if testId === "research-export-pdf"}
  <button
    type="button"
    class="primary"
    data-testid="research-export-pdf"
    onclick={() => void download()}
    disabled={busy || disabled}
  >{busy ? "Downloading…" : "Download PDF"}</button>
{:else if testId === "simulation-export-pdf"}
  <button
    type="button"
    class="primary"
    data-testid="simulation-export-pdf"
    onclick={() => void download()}
    disabled={busy || disabled}
  >{busy ? "Downloading…" : "Download PDF"}</button>
{:else if testId === "run-report-pdf"}
  <button
    type="button"
    class="primary"
    data-testid="run-report-pdf"
    onclick={() => void download()}
    disabled={busy || disabled}
  >{busy ? "Downloading…" : "Download PDF"}</button>
{:else}
  <button
    type="button"
    class="primary"
    onclick={() => void download()}
    disabled={busy || disabled}
  >{busy ? "Downloading…" : "Download PDF"}</button>
{/if}

{#if error}
  <div class="notice error export-error" role="alert" data-testid={errorTestId}>
    <strong>PDF not saved.</strong> {error}
  </div>
{/if}

{#if result}
  <div class="receipt-wrap">
    <DocumentExportReceipt value={result} />
  </div>
{/if}

<style>
  .export-error {
    flex: 1 0 100%;
    margin-top: var(--space-2);
  }
  .receipt-wrap {
    flex: 1 0 100%;
    margin-top: var(--space-2);
    max-width: 58rem;
  }
</style>
