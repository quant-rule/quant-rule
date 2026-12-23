<script lang="ts">
  /**
   * Shared document output surface for run report, research comparison, and
   * simulation review. It owns only presentation; verification, email
   * planning, ownership, and receipts remain in the server and child actions.
   */
  import type { Snippet } from "svelte";
  import DocumentExportAction from "./DocumentExportAction.svelte";
  import DocumentEmailAction from "./DocumentEmailAction.svelte";
  import { printDocument } from "./printDocument";
  import type { DocumentKind, EvidenceDigest } from "./documentExport";
  import type { EmailDocumentKind } from "./reportEmail";

  let {
    documentKind,
    sourceId,
    baselineId = null,
    exportTestId,
    exportErrorTestId,
    evidence = [],
    exportDisabled = false,
    printTestId,
    printDisabled = false,
    formats,
    emailLabel,
    emailContainerTestId,
    emailDisabledReason = null,
  }: {
    documentKind: DocumentKind;
    sourceId: string;
    baselineId?: string | null;
    exportTestId: string;
    exportErrorTestId: string;
    evidence?: EvidenceDigest[];
    exportDisabled?: boolean;
    printTestId: string;
    printDisabled?: boolean;
    formats?: Snippet;
    emailLabel: string;
    emailContainerTestId: string;
    emailDisabledReason?: string | null;
  } = $props();

  const emailKind: EmailDocumentKind = $derived(
    documentKind === "run_report"
      ? "run_report"
      : documentKind === "research_comparison"
        ? "research_comparison"
        : "simulation_review",
  );
</script>

<section
  class="document-output no-print"
  aria-label="Document output"
>
  <div class="document-output-head">
    <div>
      <h4>Document output</h4>
      <p class="muted small">
        Server-generated documents are integrity verified before save. Email copies go only to
        your verified account.
      </p>
    </div>
    <span class="badge ok">Verified workflow</span>
  </div>

  <div class="document-output-grid">
    <div class="action-group export-group">
      <span class="action-group-label">Export</span>
      <DocumentExportAction
        kind={documentKind}
        {sourceId}
        {baselineId}
        testId={exportTestId}
        errorTestId={exportErrorTestId}
        {evidence}
        disabled={exportDisabled}
      />
      <div class="secondary-actions">
        <button
          type="button"
          class="secondary"
          data-testid={printTestId}
          onclick={() => printDocument()}
          disabled={printDisabled}
        >Print</button>
        {#if formats}
          {@render formats()}
        {/if}
      </div>
      <p class="muted xs">
        Download PDF verifies the server-generated document before saving. Print opens your
        browser print dialog and is not the verified PDF.
      </p>
    </div>

    <div class="action-group email-copy-group">
      <span class="action-group-label">Email a copy</span>
      <DocumentEmailAction
        documentKind={emailKind}
        {sourceId}
        {baselineId}
        label={emailLabel}
        containerTestId={emailContainerTestId}
        disabledReason={emailDisabledReason}
      />
    </div>
  </div>
</section>
