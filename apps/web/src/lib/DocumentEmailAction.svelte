<script lang="ts">
  /**
   * Self-email action, server-authoritative preview, and receipt for one
   * published document. The recipient is always the signed-in account.
   */
  import { errorText } from "./api";
  import { auth } from "./auth.svelte";
  import EmailPreviewDialog from "./EmailPreviewDialog.svelte";
  import ReportEmailReceipt from "./ReportEmailReceipt.svelte";
  import {
    previewReportEmail,
    previewResearchEmail,
    previewSimulationEmail,
    sendReportEmail,
    sendResearchEmail,
    sendSimulationEmail,
    type EmailDocumentKind,
    type ReportEmailPreview,
    type ReportEmailReceipt as ReportEmailReceiptData,
  } from "./reportEmail";

  let {
    documentKind,
    sourceId,
    baselineId = null,
    label,
    containerTestId,
    disabledReason = null,
  }: {
    documentKind: EmailDocumentKind;
    sourceId: string | null;
    baselineId?: string | null;
    label: string;
    containerTestId: string;
    disabledReason?: string | null;
  } = $props();

  let sending = $state(false);
  let previewBusy = $state(false);
  let preview = $state<ReportEmailPreview | null>(null);
  let receipt = $state<ReportEmailReceiptData | null>(null);
  let error = $state<string | null>(null);

  const unavailable = $derived(sourceId === null || disabledReason !== null);
  const verifiedRecipient = $derived(
    auth().session?.user.email_verified_at ? auth().session?.user.email : null,
  );

  async function send(): Promise<void> {
    if (sourceId === null) return;
    sending = true;
    error = null;
    try {
      if (documentKind === "run_report") {
        receipt = await sendReportEmail(sourceId);
      } else if (documentKind === "research_comparison") {
        receipt = await sendResearchEmail(sourceId, baselineId);
      } else {
        receipt = await sendSimulationEmail(sourceId);
      }
      preview = null;
    } catch (failure) {
      error = errorText(failure);
    } finally {
      sending = false;
    }
  }

  async function openPreview(): Promise<void> {
    if (sourceId === null || previewBusy) return;
    previewBusy = true;
    error = null;
    try {
      if (documentKind === "run_report") {
        preview = await previewReportEmail(sourceId);
      } else if (documentKind === "research_comparison") {
        preview = await previewResearchEmail(sourceId, baselineId);
      } else {
        preview = await previewSimulationEmail(sourceId);
      }
    } catch (failure) {
      error = errorText(failure);
    } finally {
      previewBusy = false;
    }
  }
</script>

{#snippet body()}
  <div class="recipient-block">
    <span class="muted xs">Recipient</span>
    <span class="mono small recipient-email" data-testid="report-email-recipient">
      {verifiedRecipient ?? "Your verified account email"}
    </span>
    <span class="muted xs" data-testid="report-email-recipient-hint">
      Verified account email · no arbitrary recipients
    </span>
  </div>
  <div class="email-actions">
    {#if documentKind === "run_report"}
      <button
        type="button"
        class="secondary"
        data-testid="run-email-preview"
        disabled={unavailable || previewBusy || sending}
        title={disabledReason ?? undefined}
        onclick={() => void openPreview()}
      >{previewBusy ? "Loading preview…" : "Preview email"}</button>
    {:else if documentKind === "research_comparison"}
      <button
        type="button"
        class="secondary"
        data-testid="research-email-preview"
        disabled={unavailable || previewBusy || sending}
        title={disabledReason ?? undefined}
        onclick={() => void openPreview()}
      >{previewBusy ? "Loading preview…" : "Preview email"}</button>
    {:else}
      <button
        type="button"
        class="secondary"
        data-testid="simulation-email-preview"
        disabled={unavailable || previewBusy || sending}
        title={disabledReason ?? undefined}
        onclick={() => void openPreview()}
      >{previewBusy ? "Loading preview…" : "Preview email"}</button>
    {/if}
    <button
      type="button"
      class="primary"
      disabled={unavailable || sending}
      title={disabledReason ?? undefined}
      onclick={() => void send()}
    >
      {sending ? "Sending…" : label}
    </button>
  </div>
  {#if disabledReason}
    <span class="muted xs" data-testid="report-email-disabled-reason">{disabledReason}</span>
  {/if}
  {#if receipt}
    <ReportEmailReceipt {receipt} />
  {/if}
{/snippet}

{#if containerTestId === "report-email"}
  <div class="document-email" data-testid="report-email">{@render body()}</div>
{:else if containerTestId === "research-email"}
  <div class="document-email" data-testid="research-email">{@render body()}</div>
{:else if containerTestId === "simulation-email"}
  <div class="document-email" data-testid="simulation-email">{@render body()}</div>
{:else}
  <div class="document-email">{@render body()}</div>
{/if}

{#if error}
  <div class="notice error" role="alert" data-testid="report-email-error">
    <strong>Email not accepted.</strong> {error}
    {#if !unavailable}
      <button
        type="button"
        class="secondary"
        data-testid="report-email-retry"
        disabled={sending || previewBusy}
        onclick={() => void openPreview()}
      >Try preview again</button>
    {/if}
  </div>
{/if}

<EmailPreviewDialog
  {preview}
  {sending}
  testId={`${containerTestId}-preview-dialog`}
  onClose={() => {
    if (!sending) preview = null;
  }}
  onSend={() => void send()}
/>

<style>
  .document-email {
    display: grid;
    gap: var(--space-2);
    min-width: 0;
  }
  .recipient-block {
    display: grid;
    gap: 1px;
    border: 1px solid var(--line);
    background: var(--surface-sunken);
    padding: var(--space-2) var(--space-3);
    min-width: 0;
  }
  .recipient-email {
    overflow-wrap: anywhere;
  }
  .email-actions {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2);
  }
  .email-actions button {
    width: 100%;
    min-height: 2.75rem;
  }
  .notice.error {
    display: grid;
    gap: var(--space-2);
    justify-items: start;
  }
  @media (max-width: 42rem) {
    .email-actions {
      grid-template-columns: 1fr;
    }
  }
</style>
