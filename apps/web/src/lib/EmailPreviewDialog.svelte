<script lang="ts">
  /** Server-authoritative preview of one document email. */
  import Dialog from "./Dialog.svelte";
  import EmailAttachmentTable from "./EmailAttachmentTable.svelte";
  import { exactBytes } from "./emailLabels";
  import type { ReportEmailPreview } from "./reportEmail";

  let {
    preview,
    sending = false,
    testId = "email-preview-dialog",
    onClose,
    onSend,
  }: {
    preview: ReportEmailPreview | null;
    sending?: boolean;
    testId?: string;
    onClose: () => void;
    onSend: () => void;
  } = $props();
</script>

<Dialog
  open={preview !== null}
  title="Preview email — not sent"
  {onClose}
  {testId}
>
  {#if preview}
    <dl class="meta-grid">
      <div>
        <dt>Recipient</dt>
        <dd data-testid="email-preview-recipient">{preview.recipient}</dd>
      </div>
      <div>
        <dt>Subject</dt>
        <dd data-testid="email-preview-subject">{preview.subject}</dd>
      </div>
    </dl>
    <EmailAttachmentTable
      attachments={preview.attachments}
      testId="email-preview-attachments"
      countTestId="email-preview-attachment-counts"
      tableTestId="email-preview-attachment-table"
    />
    <p class="mono small" data-testid="email-preview-size">
      Encoded message size: {exactBytes(preview.message_bytes)} / 10 MiB cap
    </p>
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
      This preview uses the server attachment planner. It has not created a send claim,
      changed email history, or dispatched a message.
    </p>
  {/if}
  {#snippet footer()}
    <button type="button" onclick={onClose} disabled={sending}>Cancel</button>
    <button
      type="button"
      class="primary"
      data-testid="email-preview-send"
      onclick={onSend}
      disabled={sending || preview === null || preview.already_sent}
    >{sending ? "Sending…" : preview?.already_sent ? "Already accepted" : "Send email"}</button>
  {/snippet}
</Dialog>

<style>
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
