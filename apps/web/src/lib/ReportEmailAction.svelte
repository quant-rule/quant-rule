<script lang="ts">
  /**
   * The run-report email action.
   *
   * Kept as the run-report wrapper over the shared document-email action so
   * existing run-report and research-decision embeds keep their contract.
   */
  import DocumentEmailAction from "./DocumentEmailAction.svelte";

  let {
    runId,
    disabledReason = null,
  }: { runId: string | null; disabledReason?: string | null } = $props();
</script>

<DocumentEmailAction
  documentKind="run_report"
  sourceId={runId}
  label="Email report to me"
  containerTestId="report-email"
  {disabledReason}
/>
