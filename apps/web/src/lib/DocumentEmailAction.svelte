<script lang="ts">
  /**
   * Self-email action, server-authoritative preview, and receipt for one
   * published document. The recipient is always the signed-in account.
   */
  import { tick } from "svelte";
  import { errorText } from "./api";
  import { auth } from "./auth.svelte";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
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

  type EmailFailure = { phase: "preview" | "send"; message: string };

  let sending = $state(false);
  let previewBusy = $state(false);
  let preview = $state<ReportEmailPreview | null>(null);
  let receipt = $state<ReportEmailReceiptData | null>(null);
  let failure = $state<EmailFailure | null>(null);
  let previewButton = $state<HTMLButtonElement | null>(null);

  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const unavailable = $derived(sourceId === null || disabledReason !== null);
  const sendUnavailable = $derived(unavailable || !mutable);
  const verifiedRecipient = $derived(
    auth().session?.user.email_verified_at ? auth().session?.user.email : null,
  );
  const dialogOpenFailure = $derived(
    preview !== null && failure?.phase === "send" ? failure.message : null,
  );

  async function send(): Promise<void> {
    if (sourceId === null || !mutable) return;
    const wasPreviewOpen = preview !== null;
    sending = true;
    failure = null;
    try {
      if (documentKind === "run_report") {
        receipt = await sendReportEmail(sourceId);
      } else if (documentKind === "research_comparison") {
        receipt = await sendResearchEmail(sourceId, baselineId);
      } else {
        receipt = await sendSimulationEmail(sourceId);
      }
      preview = null;
      if (wasPreviewOpen) void tick().then(() => previewButton?.focus());
    } catch (error) {
      failure = { phase: "send", message: errorText(error) };
    } finally {
      sending = false;
    }
  }

  async function openPreview(): Promise<void> {
    if (sourceId === null || previewBusy) return;
    previewBusy = true;
    failure = null;
    try {
      if (documentKind === "run_report") {
        preview = await previewReportEmail(sourceId);
      } else if (documentKind === "research_comparison") {
        preview = await previewResearchEmail(sourceId, baselineId);
      } else {
        preview = await previewSimulationEmail(sourceId);
      }
    } catch (error) {
      failure = { phase: "preview", message: errorText(error) };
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
        bind:this={previewButton}
        disabled={unavailable || previewBusy || sending}
        title={disabledReason ?? undefined}
        onclick={() => void openPreview()}
      >{previewBusy ? "Loading preview…" : "Preview email"}</button>
    {:else if documentKind === "research_comparison"}
      <button
        type="button"
        class="secondary"
        data-testid="research-email-preview"
        bind:this={previewButton}
        disabled={unavailable || previewBusy || sending}
        title={disabledReason ?? undefined}
        onclick={() => void openPreview()}
      >{previewBusy ? "Loading preview…" : "Preview email"}</button>
    {:else}
      <button
        type="button"
        class="secondary"
        data-testid="simulation-email-preview"
        bind:this={previewButton}
        disabled={unavailable || previewBusy || sending}
        title={disabledReason ?? undefined}
        onclick={() => void openPreview()}
      >{previewBusy ? "Loading preview…" : "Preview email"}</button>
    {/if}
    <button
      type="button"
      class="primary"
      disabled={sendUnavailable || sending}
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

{#if failure && dialogOpenFailure === null}
  <div class="notice error" role="alert" data-testid="report-email-error" data-phase={failure.phase}>
    {#if failure.phase === "preview"}
      <strong>Preview not available.</strong> {failure.message}
      {#if !unavailable}
        <button
          type="button"
          class="secondary"
          data-testid="report-email-retry"
          disabled={sending || previewBusy}
          onclick={() => void openPreview()}
        >Try preview again</button>
      {/if}
    {:else}
      <strong>Email not accepted.</strong> {failure.message} Nothing was sent.
      {#if !sendUnavailable}
        <button
          type="button"
          class="secondary"
          data-testid="report-email-retry"
          disabled={sending || previewBusy}
          onclick={() => void send()}
        >Try sending again</button>
      {/if}
    {/if}
  </div>
{/if}

<EmailPreviewDialog
  {preview}
  error={dialogOpenFailure}
  {sending}
  testId={`${containerTestId}-preview-dialog`}
  onClose={() => {
    if (!sending) {
      preview = null;
      if (failure?.phase === "send") failure = null;
      void tick().then(() => previewButton?.focus());
    }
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
