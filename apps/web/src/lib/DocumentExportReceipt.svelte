<script lang="ts">
  /**
   * A verified server document export receipt.
   *
   * The PDF checksum identifies the exported bytes. Published evidence digests
   * are shown in a separate block and are never implied to be validated by the
   * PDF checksum.
   */
  import type { VerifiedDocumentExport } from "./documentExport";

  let { value }: { value: VerifiedDocumentExport } = $props();
  let copied = $state<string | null>(null);

  async function copy(label: string, checksum: string): Promise<void> {
    try {
      await navigator.clipboard?.writeText(checksum);
      copied = label;
    } catch {
      copied = null;
    }
  }
</script>

<section
  class="receipt"
  data-testid="document-export-receipt"
  aria-live="polite"
  aria-label="PDF export receipt"
>
  <header class="receipt-head">
    <span class="mark" aria-hidden="true">✓</span>
    <h4>PDF export completed</h4>
    <span class="badge verified">Verified</span>
  </header>

  <dl class="receipt-summary">
    <div>
      <dt>Document</dt>
      <dd class="mono" data-field="receipt.filename" data-value={JSON.stringify(value.receipt.filename)}>
        {value.receipt.filename}
      </dd>
    </div>
    <div>
      <dt>Size</dt>
      <dd class="mono" data-field="receipt.bytes">{value.receipt.bytes.toLocaleString("en-US")} bytes</dd>
    </div>
    <div class="wide">
      <dt>Integrity</dt>
      <dd>SHA-256 verified against the server header</dd>
    </div>
  </dl>

  <details class="technical">
    <summary>Technical details</summary>
    <dl class="receipt-grid">
      <div>
        <dt>Media type</dt>
        <dd class="mono" data-field="receipt.media_type">{value.mediaType}</dd>
      </div>
      <div>
        <dt>Document schema</dt>
        <dd class="mono" data-field="receipt.document_schema">{value.receipt.document_schema}</dd>
      </div>
      <div>
        <dt>Renderer</dt>
        <dd class="mono" data-field="receipt.renderer_version">{value.receipt.renderer_version}</dd>
      </div>
      <div>
        <dt>Format</dt>
        <dd>PDF / A4 <span class="muted xs">renderer contract</span></dd>
      </div>
      <div class="wide">
        <dt>Document checksum (PDF bytes)</dt>
        <dd class="hash-row">
          <span class="mono hash" data-testid="document-export-checksum">{value.receipt.sha256}</span>
          <button type="button" class="ghost" onclick={() => void copy("checksum", value.receipt.sha256)}>
            {copied === "checksum" ? "Copied" : "Copy"}
          </button>
        </dd>
      </div>
    </dl>
  </details>

  {#if value.evidence.length > 0 || value.boundaryNote}
    <div class="evidence">
      <h5>Published evidence — unchanged</h5>
      {#if value.boundaryNote}
        <p class="notice" data-testid="document-export-boundary">{value.boundaryNote}</p>
      {/if}
      {#each value.evidence as item (item.label)}
        <div class="evidence-row">
          <div>
            <span class="evidence-label">{item.label}</span>
            <span class="muted xs">{item.note}</span>
          </div>
          {#if item.value}
            <div class="hash-row">
              <span class="mono hash" data-testid="document-export-evidence-digest">{item.value}</span>
              <button type="button" class="ghost" onclick={() => void copy(item.label, item.value ?? "")}>
                {copied === item.label ? "Copied" : "Copy"}
              </button>
            </div>
          {:else}
            <span class="mono">not available</span>
          {/if}
        </div>
      {/each}
      <p class="muted xs">
        The document checksum verifies this exported PDF only. It does not validate,
        replace, or reproduce the published evidence digest.
      </p>
    </div>
  {/if}

  <footer class="muted xs">
    Saved by your browser. The canonical record remains the evidence.
  </footer>
</section>

<style>
  .receipt {
    border: 1px solid var(--line-strong);
    background: var(--panel);
    display: grid;
    gap: var(--space-2);
    padding: var(--space-3);
    min-width: 0;
  }
  .receipt-head {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    border-bottom: 1px solid var(--line);
    padding-bottom: var(--space-2);
    flex-wrap: wrap;
  }
  .receipt-head h4 {
    margin: 0;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    font-size: var(--text-sm);
    color: var(--text);
  }
  .mark {
    color: var(--ok);
    font-weight: 700;
  }
  .verified {
    margin-left: auto;
  }
  .receipt-summary,
  .receipt-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-2) var(--space-4);
    margin: 0;
  }
  .receipt-summary > div,
  .receipt-grid > div {
    display: grid;
    gap: 2px;
    min-width: 0;
  }
  .receipt-summary .wide,
  .receipt-grid .wide {
    grid-column: 1 / -1;
  }
  .technical {
    border-top: 1px solid var(--line);
    padding-top: var(--space-1);
  }
  .technical summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .technical .receipt-grid {
    padding-top: var(--space-2);
  }
  dt {
    color: var(--muted);
    font-size: var(--text-xs);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  .hash-row {
    display: flex;
    align-items: flex-start;
    gap: var(--space-2);
    flex-wrap: wrap;
  }
  .hash {
    overflow-wrap: anywhere;
    font-size: var(--text-xs);
    flex: 1 1 16rem;
  }
  .evidence {
    border-top: 1px solid var(--line);
    padding-top: var(--space-2);
    display: grid;
    gap: var(--space-2);
  }
  .evidence h5 {
    margin: 0;
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .evidence-row {
    display: grid;
    gap: 2px;
  }
  .evidence-label {
    display: block;
    font-size: var(--text-xs);
  }
  .evidence p {
    margin: 0;
  }
  @media (max-width: 42rem) {
    .receipt-summary,
    .receipt-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
