<script lang="ts">
  /**
   * The raw JSON of one record, behind a disclosure.
   *
   * The text is `JSON.stringify` of the value the screen already holds; it is
   * never rebuilt or relabelled by hand, so it matches the wire shape.
   */
  let {
    value,
    label = "Raw JSON",
    testId,
  }: { value: unknown; label?: string; testId?: string } = $props();

  let copied = $state(false);
  const text = $derived(JSON.stringify(value, null, 2) ?? "null");

  async function copy(): Promise<void> {
    try {
      await navigator.clipboard.writeText(text);
      copied = true;
      setTimeout(() => {
        copied = false;
      }, 1500);
    } catch {
      copied = false;
    }
  }
</script>

<details class="raw-json" data-testid={testId}>
  <summary>{label}</summary>
  <div class="row">
    <button type="button" onclick={() => void copy()}>{copied ? "Copied" : "Copy"}</button>
  </div>
  <pre>{text}</pre>
</details>

<style>
  details {
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.5rem 0.7rem;
  }

  summary {
    cursor: pointer;
    color: var(--muted);
  }

  pre {
    max-height: 24rem;
    overflow: auto;
    font-size: 0.78rem;
    margin: 0.5rem 0 0;
  }
</style>
