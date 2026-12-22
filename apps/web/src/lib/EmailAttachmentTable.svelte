<script lang="ts">
  /** Server attachment candidates rendered with shared labels. */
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
    <h5>Attachments</h5>
    <span class="mono small" data-testid={countTestId}>
      {included} included · {omitted} omitted · {attachments.length} considered
    </span>
  </div>
  {#if attachments.length === 0}
    <p class="muted small">The server receipt listed no attachment candidates.</p>
  {:else}
    <div class="table-scroll">
      <table data-testid={tableTestId}>
        <thead>
          <tr>
            <th scope="col">Attachment</th>
            <th scope="col">Kind</th>
            <th scope="col" class="num">Size</th>
            <th scope="col">Result</th>
            <th scope="col">Reason</th>
          </tr>
        </thead>
        <tbody>
          {#each attachments as attachment (attachment.name)}
            <tr data-testid="report-email-attachment-row">
              <td class="mono">
                {attachment.name}
                <details class="xs">
                  <summary>Details</summary>
                  <span class="mono">{attachment.content_type}</span><br>
                  <span class="mono">{attachment.sha256}</span>
                </details>
              </td>
              <td>{attachmentKindLabel(attachment.kind)}</td>
              <td class="mono num">{exactBytes(attachment.bytes)}</td>
              <td>
                <span class="badge {attachment.included ? "ok" : "warn"}">
                  {attachment.included ? "Included" : "Omitted"}
                </span>
              </td>
              <td>
                {#if attachment.included}
                  —
                {:else}
                  {omissionReasonLabel(attachment.reason)}
                  {#if attachment.reason}
                    <span class="mono xs">({attachment.reason})</span>
                  {/if}
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>

<style>
  .attachments {
    border-top: 1px solid var(--line);
    display: grid;
    gap: var(--space-2);
    padding-top: var(--space-2);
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
  details {
    margin-top: 2px;
  }
  summary {
    cursor: pointer;
  }
</style>
