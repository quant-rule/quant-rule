<script lang="ts">
  /** Server-authoritative preview of one document email. */
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import Dialog from "./Dialog.svelte";
  import EmailAttachmentTable from "./EmailAttachmentTable.svelte";
  import { exactBytes } from "./emailLabels";
  import type { EmailDocumentKind, ReportEmailPreview } from "./reportEmail";

  let {
    preview,
    error = null,
    sending = false,
    testId = "email-preview-dialog",
    onClose,
    onSend,
  }: {
    preview: ReportEmailPreview | null;
    error?: string | null;
    sending?: boolean;
    testId?: string;
    onClose: () => void;
    onSend: () => void;
  } = $props();

  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));

  const documentLabel: Record<EmailDocumentKind, string> = {
    run_report: "Run report",
    research_comparison: "Research comparison",
    simulation_review: "Simulation review",
  };
</script>

<Dialog
  open={preview !== null}
  title="Email preview"
  titleBadge="Not sent"
  size="wide"
  {onClose}
  {testId}
>
  {#if preview}
    {#if error}
      <div class="notice error" role="alert" data-testid="report-email-error" data-phase="send">
        <strong>Email not accepted.</strong> {error} Nothing was sent.
      </div>
    {/if}
    <div class="preview-context">
      <span class="muted xs">Document</span>
      <span class="small">{documentLabel[preview.document_kind]}</span>
      <span class="mono muted xs">{preview.baseline_id ? `${preview.source_id} · ${preview.baseline_id}` : preview.source_id}</span>
    </div>
    <dl class="meta-grid">
      <div>
        <dt>Recipient</dt>
        <dd data-testid="email-preview-recipient">{preview.recipient}</dd>
      </div>
      <div>
        <dt>Subject</dt>
        <dd class="preview-subject" data-testid="email-preview-subject">{preview.subject}</dd>
      </div>
    </dl>
    <EmailAttachmentTable
      attachments={preview.attachments}
      testId="email-preview-attachments"
      countTestId="email-preview-attachment-counts"
      tableTestId="email-preview-attachment-table"
    />
    <div class="message-size" data-testid="email-preview-size">
      <span class="small muted">Message size</span>
      <strong class="mono">{exactBytes(preview.message_bytes)}</strong>
      <span class="small muted">of 10 MiB maximum</span>
    </div>
    {#if preview.already_sent}
      <div class="notice warn" role="status" data-testid="email-preview-already-sent">
        An earlier request for this document was already accepted. Sending again will not
        dispatch another message.
      </div>
    {/if}
    <details data-testid="email-preview-body">
      <summary>Message body</summary>
      <pre>{preview.body_text}</pre>
    </details>
    <p class="muted xs">
      Preview only. No send claim, email history entry, or message dispatch has occurred.
      Sending re-plans on the server using the same ownership, verified-email,
      mail-configuration, and attachment rules.
    </p>
  {/if}
  {#snippet footer()}
    <button type="button" onclick={onClose} disabled={sending}>Cancel</button>
    <button
      type="button"
      class="primary"
      data-testid="email-preview-send"
      onclick={onSend}
      disabled={sending || preview === null || preview.already_sent || !mutable}
    >{sending ? "Sending…" : preview?.already_sent ? "Already accepted" : "Send email"}</button>
  {/snippet}
</Dialog>

<style>
  .preview-context {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: baseline;
    min-width: 0;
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
  .preview-subject {
    overflow-wrap: anywhere;
  }
  dt {
    color: var(--muted);
    font-size: var(--text-xs);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .message-size {
    border: 1px solid var(--line);
    background: var(--surface-sunken);
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: baseline;
    padding: var(--space-2) var(--space-3);
  }
  .message-size strong {
    font-size: var(--text-lg);
  }
  .notice.error {
    margin: 0;
  }
  details {
    border-top: 1px solid var(--line);
    padding-top: var(--space-1);
  }
  summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  pre {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    font-family: var(--mono);
    font-size: var(--text-xs);
    border: 1px solid var(--line);
    background: var(--surface-sunken);
    padding: var(--space-2);
    margin: var(--space-2) 0 0;
  }
  p {
    margin: 0;
  }
  @media (max-width: 42rem) {
    .meta-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
