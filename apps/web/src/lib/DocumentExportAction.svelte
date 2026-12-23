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

<div class="export-action">
  {#if testId === "research-export-pdf"}
    <button type="button" class="primary document-primary" data-testid="research-export-pdf" onclick={() => void download()} disabled={busy || disabled}>{busy ? "Downloading…" : "Download PDF"}</button>
  {:else if testId === "simulation-export-pdf"}
    <button type="button" class="primary document-primary" data-testid="simulation-export-pdf" onclick={() => void download()} disabled={busy || disabled}>{busy ? "Downloading…" : "Download PDF"}</button>
  {:else if testId === "run-report-pdf"}
    <button type="button" class="primary document-primary" data-testid="run-report-pdf" onclick={() => void download()} disabled={busy || disabled}>{busy ? "Downloading…" : "Download PDF"}</button>
  {:else}
    <button type="button" class="primary document-primary" data-testid={testId} onclick={() => void download()} disabled={busy || disabled}>{busy ? "Downloading…" : "Download PDF"}</button>
  {/if}
  <span class="muted xs export-support">Server-generated, integrity verified</span>
</div>

{#if error}
  <div class="notice error export-error" role="alert" data-testid={errorTestId}>
    <strong>PDF not saved.</strong> {error}
    <button
      type="button"
      class="secondary export-retry"
      data-testid={`${testId}-retry`}
      onclick={() => void download()}
      disabled={busy || disabled}
    >Try again</button>
  </div>
{/if}

{#if result}
  <div class="receipt-wrap">
    <DocumentExportReceipt value={result} />
  </div>
{/if}

<style>
  .export-action {
    display: grid;
    gap: var(--space-1);
  }
  .document-primary {
    width: 100%;
    min-height: 2.75rem;
    padding: var(--space-3) var(--space-4);
    font-size: var(--text-base);
  }
  .export-error {
    flex: 1 0 100%;
    margin-top: var(--space-2);
  }
  .export-retry {
    margin-top: var(--space-2);
  }
  .receipt-wrap {
    margin-top: var(--space-1);
    min-width: 0;
  }
</style>
