<script lang="ts">
  import { evidenceLines } from "./strategyEvidence";

  let { value }: { value: unknown } = $props();

  const lines = $derived(evidenceLines(value));
  const dataValue = $derived(JSON.stringify(value === undefined ? null : value));
</script>

{#if lines.length === 0}
  <p class="muted small" data-field="evidence" data-value={dataValue}>
    No evidence values were published for this decision.
  </p>
{:else}
  <ul class="evidence" data-field="evidence" data-value={dataValue}>
    {#each lines as line, index (index)}
      <li
        data-field={`evidence.${index}`}
        data-value={JSON.stringify(line.raw === undefined ? null : line.raw)}
      >
        {line.text}
      </li>
    {/each}
  </ul>
{/if}

<style>
  .evidence {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    padding-left: var(--space-4);
  }

  li {
    overflow-wrap: anywhere;
  }
</style>
