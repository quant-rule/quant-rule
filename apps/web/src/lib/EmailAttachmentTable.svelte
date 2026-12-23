<script lang="ts">
  /** Server attachment candidates rendered as readable audit rows. */
  import { attachmentKindLabel, exactBytes, omissionReasonLabel } from "./emailLabels";
  import type { ReportEmailAttachment } from "./reportEmail";

  let {
    attachments,
    testId = "report-email-attachments",
    countTestId = "report-email-attachment-counts",
    tableTestId = "report-email-attachment-table",
  }: {
    attachments: ReportEmailAttachment[];
    testId?: string;
    countTestId?: string;
    tableTestId?: string;
  } = $props();

  const included = $derived(attachments.filter((item) => item.included).length);
  const omitted = $derived(attachments.length - included);
</script>

<div
  class="attachments"
  data-testid={testId}
  data-field="attachments"
  data-value={JSON.stringify(attachments)}
>
  <div class="attachments-head">
    <h5>Attachment audit</h5>
    <span class="mono small" data-testid={countTestId}>
      {included} included · {omitted} omitted · {attachments.length} considered
    </span>
  </div>
  {#if attachments.length === 0}
    <p class="muted small">The server receipt listed no attachment candidates.</p>
  {:else}
    <ul class="attachment-rows" data-testid={tableTestId}>
      {#each attachments as attachment (attachment.name)}
        <li class="attachment-row" data-testid="report-email-attachment-row">
          <div class="attachment-primary">
            <div class="attachment-main">
              <span class="mono attachment-name">{attachment.name}</span>
              <span class="muted small">{attachmentKindLabel(attachment.kind)}</span>
            </div>
            <span class="mono attachment-size">{exactBytes(attachment.bytes)}</span>
            <span class="badge {attachment.included ? "ok" : "warn"}">
              {attachment.included ? "Included" : "Omitted"}
            </span>
          </div>
          {#if !attachment.included}
            <p class="omission small">
              Reason: {omissionReasonLabel(attachment.reason)}
              {#if attachment.reason}
                <span class="mono xs">({attachment.reason})</span>
              {/if}
            </p>
          {/if}
          <details class="attachment-details">
            <summary>Technical details</summary>
            <dl>
              <dt>Content type</dt>
              <dd class="mono xs">{attachment.content_type}</dd>
              <dt>SHA-256</dt>
              <dd class="mono xs">{attachment.sha256}</dd>
            </dl>
          </details>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .attachments {
    border-top: 1px solid var(--line);
    display: grid;
    gap: var(--space-2);
    padding-top: var(--space-2);
    min-width: 0;
  }
  .attachments-head {
    display: flex;
    align-items: baseline;
    gap: var(--space-3);
    flex-wrap: wrap;
  }
  .attachments-head h5 {
    margin: 0;
    font-size: var(--text-xs);
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }
  .attachment-rows {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: var(--space-2);
  }
  .attachment-row {
    border: 1px solid var(--line);
    background: var(--surface-sunken);
    padding: var(--space-2) var(--space-3);
    display: grid;
    gap: var(--space-1);
    min-width: 0;
  }
  .attachment-primary {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: var(--space-2);
    align-items: center;
    min-width: 0;
  }
  .attachment-main {
    display: grid;
    gap: 1px;
    min-width: 0;
  }
  .attachment-name {
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
  }
  .attachment-size {
    text-align: right;
    white-space: nowrap;
    font-size: var(--text-sm);
  }
  .omission {
    margin: 0;
    color: var(--warn);
  }
  .attachment-details {
    border-top: 0;
    padding-top: 0;
  }
  .attachment-details summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-xs);
  }
  .attachment-details dl {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: 2px var(--space-2);
    margin: var(--space-1) 0 0;
  }
  .attachment-details dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  @media (max-width: 42rem) {
    .attachment-primary {
      grid-template-columns: minmax(0, 1fr) auto;
    }
    .attachment-primary .badge {
      grid-column: 2;
      justify-self: end;
    }
  }
</style>
