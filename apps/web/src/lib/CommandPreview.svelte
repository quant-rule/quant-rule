<script lang="ts">
  /**
   * The equivalent CLI command for a configured action.
   *
   * The text is generated from the same `CommandSpec` the shell uses. It is
   * presentation only: copying it never runs it, and a file positional remains
   * a placeholder because the browser sends bytes, never a path.
   */
  import type { CommandSpec } from "./generated/contract";
  import type { FormValues } from "./optionForm";
  import { previewCommand } from "./commandPreview";

  let {
    command,
    values,
    label = "Equivalent command",
    collapsible = false,
    defaultOpen = true,
  }: {
    command: CommandSpec;
    values: FormValues;
    label?: string;
    collapsible?: boolean;
    defaultOpen?: boolean;
  } = $props();

  let copied = $state(false);
  const text = $derived(previewCommand(command, values));

  async function copy(): Promise<void> {
    if (!navigator.clipboard) {
      return;
    }
    try {
      await navigator.clipboard.writeText(text);
      copied = true;
    } catch {
      // The visible text remains the fallback.
    }
  }
</script>

{#snippet preview()}
  <div class="command-preview" data-testid="command-preview">
    {#if !collapsible}<span class="label">{label}</span>{/if}
    <code>{text}</code>
    <button
      type="button"
      data-testid="command-preview-copy"
      aria-label="Copy equivalent command"
      onclick={() => void copy()}
    >
      {copied ? "Copied" : "Copy"}
    </button>
  </div>
{/snippet}

{#if collapsible}
  <details class="preview-details" open={defaultOpen}>
    <summary>{label}</summary>
    {@render preview()}
  </details>
{:else}
  {@render preview()}
{/if}

<style>
  .command-preview {
    flex-basis: 100%;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    border: 1px solid var(--line);
    background: var(--surface-sunken);
    padding: var(--space-2) var(--space-3);
    font-size: var(--text-xs);
  }

  .label {
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.06em;
    font-size: 0.65rem;
    font-weight: 700;
  }

  code {
    flex: 1 1 20rem;
    min-width: 0;
    overflow-wrap: anywhere;
    font-family: var(--mono);
  }

  button {
    padding: var(--space-1) var(--space-2);
    font-size: 0.72rem;
  }

  .preview-details {
    border: 0;
    padding: 0;
    display: grid;
    gap: var(--space-1);
  }

  .preview-details summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
</style>