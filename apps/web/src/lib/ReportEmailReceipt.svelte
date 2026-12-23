<script lang="ts">
  /**
   * The server receipt for one document-email request.
   *
   * Accepted and already-accepted are distinct states. Every attachment row
   * comes from the server receipt; the browser never decides which candidate
   * was included or omitted.
   */
  import EmailAttachmentTable from "./EmailAttachmentTable.svelte";
  import { exactBytes } from "./emailLabels";
  import type { ReportEmailReceipt } from "./reportEmail";

  let { receipt }: { receipt: ReportEmailReceipt } = $props();
</script>

{#if receipt.sent}
  <section
    class="email-receipt"
    data-testid="report-email-receipt"
    aria-live="polite"
    aria-label="Email transport acceptance receipt"
  >
    <header class="receipt-head">
      <span class="mark" aria-hidden="true">✓</span>
      <h4>Accepted by the mail transport</h4>
      <span class="badge ok">Accepted</span>
    </header>

    <dl class="meta-grid">
      <div>
        <dt>Recipient</dt>
        <dd data-testid="report-email-status">
          Accepted by the mail transport for {receipt.recipient}
        </dd>
      </div>
      <div>
        <dt>Email ID</dt>
        <dd class="mono" data-testid="report-email-id" data-field="email_id" data-value={JSON.stringify(receipt.email_id)}>
          {receipt.email_id ?? "—"}
        </dd>
      </div>
      <div>
        <dt>Accepted at</dt>
        <dd class="mono" data-testid="report-email-sent-at" data-field="sent_at" data-value={JSON.stringify(receipt.sent_at)}>
          {receipt.sent_at ?? "—"}
        </dd>
      </div>
      <div>
        <dt>Message size</dt>
        <dd class="mono" data-testid="report-email-message-bytes" data-field="message_bytes" data-value={JSON.stringify(receipt.message_bytes)}>
          {receipt.message_bytes === null ? "—" : `${exactBytes(receipt.message_bytes)} encoded`}
        </dd>
      </div>
    </dl>

    <EmailAttachmentTable attachments={receipt.attachments} />

    <footer class="muted xs">
      Transport acceptance does not guarantee delivery or that the email was read.
      The canonical record remains the evidence.
    </footer>
  </section>
{:else}
  <section
    class="email-receipt already"
    data-testid="report-email-receipt"
    data-state="already-accepted"
    aria-live="polite"
    aria-label="Email already accepted receipt"
  >
    <header class="receipt-head">
      <span class="mark" aria-hidden="true">•</span>
      <h4>Already accepted — no new email sent</h4>
      <span class="badge">No new send</span>
    </header>
    <dl class="meta-grid">
      <div>
        <dt>Recipient</dt>
        <dd data-testid="report-email-status">
          Already accepted; no new message sent to {receipt.recipient}
        </dd>
      </div>
      <div>
        <dt>Reason</dt>
        <dd class="mono">{receipt.reason ?? "already_sent"}</dd>
      </div>
    </dl>
    <p class="small">
      No new message was dispatched. The earlier accepted message is unchanged.
      This response does not include its attachment list.
    </p>
  </section>
{/if}

<style>
  .email-receipt {
    border: 1px solid var(--line-strong);
    background: var(--panel);
    display: grid;
    gap: var(--space-2);
    margin-top: var(--space-2);
    max-width: none;
    padding: var(--space-3);
    min-width: 0;
  }
  .email-receipt.already {
    border-color: var(--line);
  }
  .receipt-head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    border-bottom: 1px solid var(--line);
    padding-bottom: var(--space-2);
  }
  .receipt-head h4 {
    margin: 0;
    font-size: var(--text-sm);
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .receipt-head .badge {
    margin-left: auto;
  }
  .mark {
    color: var(--ok);
    font-weight: 700;
  }
  .meta-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2) var(--space-4);
    margin: 0;
  }
  .meta-grid > div {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  dt {
    color: var(--muted);
    font-size: var(--text-xs);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .email-receipt p {
    margin: 0;
  }
  @media (max-width: 42rem) {
    .meta-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
