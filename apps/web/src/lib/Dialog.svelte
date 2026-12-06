<script lang="ts">
  /**
   * A modal dialog.
   *
   * The native `<dialog>` element supplies the focus trap, the inert
   * background, and Escape. The component adds the open/close wiring and a
   * labelled heading, so a destructive action cannot run from a stray click.
   */
  import type { Snippet } from "svelte";

  let {
    open,
    title,
    onClose,
    children,
    footer,
    testId,
  }: {
    open: boolean;
    title: string;
    onClose: () => void;
    children?: Snippet;
    footer?: Snippet;
    testId?: string;
  } = $props();

  let dialog = $state<HTMLDialogElement | null>(null);

  $effect(() => {
    const element = dialog;
    if (element === null) return;
    if (open && !element.open) element.showModal();
    if (!open && element.open) element.close();
  });

  function dismiss(): void {
    onClose();
  }
</script>

<dialog
  bind:this={dialog}
  data-testid={testId}
  aria-labelledby="dialog-title"
  oncancel={(event) => {
    event.preventDefault();
    dismiss();
  }}
  onclick={(event) => {
    if (event.target === dialog) dismiss();
  }}
>
  <header class="section-head">
    <h3 id="dialog-title">{title}</h3>
    <span class="spacer"></span>
    <button type="button" class="ghost" onclick={dismiss} aria-label="Close dialog">Close</button>
  </header>
  <div class="body">
    {#if children}{@render children()}{/if}
  </div>
  {#if footer}
    <footer class="row end">{@render footer()}</footer>
  {/if}
</dialog>

<style>
  dialog {
    border: 1px solid var(--line);
    border-radius: var(--radius-3);
    background: var(--panel);
    color: var(--text);
    padding: var(--space-5);
    width: min(36rem, calc(100vw - 2rem));
    box-shadow: var(--shadow-3);
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  .body {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-3) 0;
  }
</style>
