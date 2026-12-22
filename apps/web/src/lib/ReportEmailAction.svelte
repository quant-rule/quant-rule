<script lang="ts">
  /**
   * The report-email action.
   *
   * The control sends the published report to the signed-in account. It never
   * accepts a recipient and never reports a send the server did not confirm.
   * The same component is embedded in the run report and the research decision.
   */
  import { errorText } from "./api";
  import { sendReportEmail, type ReportEmailReceipt } from "./reportEmail";

  let {
    runId,
    disabledReason = null,
  }: { runId: string | null; disabledReason?: string | null } = $props();

  let sending = $state(false);
  let receipt = $state<ReportEmailReceipt | null>(null);
  let error = $state<string | null>(null);

  async function send(): Promise<void> {
    if (runId === null) return;
    sending = true;
    error = null;
    receipt = null;
    try {
      receipt = await sendReportEmail(runId);
    } catch (failure) {
      error = errorText(failure);
    } finally {
      sending = false;
    }
  }
</script>

<div class="row" data-testid="report-email">
  <button
    type="button"
    class="ghost"
    disabled={runId === null || disabledReason !== null || sending}
    title={disabledReason ?? undefined}
    onclick={() => void send()}
  >
    {sending ? "Sending…" : "Email report to me"}
  </button>
  {#if receipt}
    <span class="muted small" data-testid="report-email-status">
      {receipt.sent
        ? `Accepted by the mail transport for ${receipt.recipient}`
        : `Already accepted; no new message sent to ${receipt.recipient}`}
    </span>
    {#if receipt.email_id !== null}
      <span class="muted xs mono" data-testid="report-email-id" data-field="email_id" data-value={JSON.stringify(receipt.email_id)}>
        {receipt.email_id}
      </span>
    {/if}
    {#if receipt.sent_at !== null}
      <span class="muted xs" data-testid="report-email-sent-at" data-field="sent_at" data-value={JSON.stringify(receipt.sent_at)}>
        {receipt.sent_at}
      </span>
    {/if}
    {#if receipt.message_bytes !== null}
      <span class="muted xs mono" data-testid="report-email-message-bytes" data-field="message_bytes" data-value={JSON.stringify(receipt.message_bytes)}>
        {receipt.message_bytes} bytes
      </span>
    {/if}
    {#if receipt.attachments.length > 0}
      {@const included = receipt.attachments.filter((attachment) => attachment.included).length}
      <span
        class="muted xs"
        data-testid="report-email-attachments"
        data-field="attachments"
        data-value={JSON.stringify(receipt.attachments)}
      >
        {included} of {receipt.attachments.length} attachments included
      </span>
    {/if}
  {/if}
  {#if disabledReason}
    <span class="muted xs">{disabledReason}</span>
  {/if}
</div>

{#if error}
  <div class="notice error" role="alert" data-testid="report-email-error">{error}</div>
{/if}
