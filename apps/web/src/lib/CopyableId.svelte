<script lang="ts">
  /**
   * An identifier with a copy action.
   *
   * A content digest is the only name a dataset, a run, or an artifact has, so
   * it must be readable in full and copyable without a triple-click. The text
   * span carries `data-field` and `data-value` so the conformance seam still
   * addresses the value alone, not the value plus the button.
   */
  let {
    value,
    display = value,
    label = "identifier",
    field,
    dataValue,
  }: {
    value: string;
    display?: string;
    label?: string;
    field?: string;
    dataValue?: string;
  } = $props();

  let copied = $state(false);
  let failure = $state<string | null>(null);

  async function copy(): Promise<void> {
    if (!navigator.clipboard) {
      failure = "Copying needs HTTPS or localhost";
      return;
    }
    try {
      await navigator.clipboard.writeText(value);
      copied = true;
      failure = null;
      setTimeout(() => (copied = false), 1500);
    } catch {
      failure = "The browser refused the copy";
    }
  }
</script>

<span class="copyable">
  <span class="mono" title={value} data-field={field} data-value={dataValue}>{display}</span>
  <button type="button" class="ghost xs" onclick={() => void copy()} aria-label={`Copy value: ${label}`}>
    {copied ? "Copied" : "Copy"}
  </button>
  {#if failure}
    <span class="xs" role="alert">{failure}</span>
  {/if}
</span>

<style>
  .copyable {
    display: inline-flex;
    align-items: baseline;
    gap: var(--space-2);
  }
</style>
