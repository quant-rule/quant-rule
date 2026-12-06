<script lang="ts">
  import { formatInteger } from "./format";

  /**
   * A signal document preview from the verified download bytes.
   *
   * The preview is a presentation of the document, not an evaluation: it
   * pretty-prints the JSON so a human can read the header and rows without
   * leaving the browser. The verified download remains the durable artifact.
   */
  let {
    text,
    loading,
    error,
    onLoad,
  }: {
    text: string | null;
    loading: boolean;
    error: string | null;
    onLoad: () => void;
  } = $props();

  const MAX_PREVIEW_CHARS = 200_000;

  function pretty(value: string): string {
    try {
      return JSON.stringify(JSON.parse(value) as unknown, null, 2);
    } catch {
      return value;
    }
  }

  const full = $derived(text === null ? null : pretty(text));
  const truncated = $derived(
    full !== null && full.length > MAX_PREVIEW_CHARS,
  );
  const preview = $derived(
    full === null
      ? null
      : truncated
        ? full.slice(0, MAX_PREVIEW_CHARS)
        : full,
  );
</script>

<details class="preview" data-testid="signal-preview-document" open>
  <summary>Signal document preview</summary>
  <div class="preview-body">
    {#if loading}
      <div class="notice">Downloading and verifying the signal document…</div>
    {:else if error}
      <div class="notice error" role="alert">{error}</div>
      <button type="button" class="ghost" data-testid="signal-preview-retry" onclick={onLoad}>
        Retry preview
      </button>
    {:else if preview !== null}
      <p class="muted xs">
        Rendered from the downloaded bytes after the catalog hash and byte count
        matched. The document is the signal; this view computes no action.
        {#if truncated}
          The preview is capped at {formatInteger(MAX_PREVIEW_CHARS)}
          characters; the verified download is complete.
        {/if}
      </p>
      <pre class="mono small" data-testid="signal-preview-json">{preview}</pre>
    {:else}
      <p class="muted small">
        The preview downloads the verified signal bytes and shows the document
        in place. The download remains a separate action.
      </p>
      <button type="button" data-testid="signal-preview" onclick={onLoad}>
        Preview document
      </button>
    {/if}
  </div>
</details>

<style>
  .preview {
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    background: var(--surface-sunken);
    padding: var(--space-2) var(--space-3);
  }

  summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-sm);
  }

  .preview-body {
    display: grid;
    gap: var(--space-2);
    padding-top: var(--space-2);
  }

  pre {
    margin: 0;
    max-height: 28rem;
    overflow: auto;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
    background: var(--field);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: var(--space-3);
    font-size: var(--text-xs);
  }
</style>
