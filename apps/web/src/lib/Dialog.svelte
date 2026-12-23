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
    titleBadge = null,
    size = "default",
    onClose,
    children,
    footer,
    testId,
  }: {
    open: boolean;
    title: string;
    titleBadge?: string | null;
    size?: "default" | "wide";
    onClose: () => void;
    children?: Snippet;
    footer?: Snippet;
    testId?: string;
  } = $props();

  let dialog = $state<HTMLDialogElement | null>(null);
  const titleId = $props.id();
  let returnFocus: HTMLElement | null = null;

  $effect(() => {
    const element = dialog;
    if (element === null) return;
    if (open && !element.open) {
      returnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      element.showModal();
    }
    if (!open) {
      if (element.open) element.close();
      const target = returnFocus;
      returnFocus = null;
      if (target !== null && target.isConnected) target.focus();
    }
  });

  function dismiss(): void {
    onClose();
  }
</script>

<dialog
  bind:this={dialog}
  class:wide={size === "wide"}
  data-testid={testId}
  aria-labelledby={titleId}
  oncancel={(event) => {
    event.preventDefault();
    dismiss();
  }}
  onclick={(event) => {
    if (event.target === dialog) dismiss();
  }}
>
  <header class="section-head">
    <h3 id={titleId}>{title}</h3>
    {#if titleBadge !== null}
      <span class="badge warn dialog-badge" data-testid="dialog-title-badge">{titleBadge}</span>
    {/if}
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
    max-height: calc(100vh - 2rem);
    box-shadow: var(--shadow-3);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  dialog.wide {
    width: min(50rem, calc(100vw - 2rem));
    padding: 0;
  }

  dialog.wide > header {
    padding: var(--space-3) var(--space-4);
    border-bottom: 1px solid var(--line);
    flex: 0 0 auto;
  }

  dialog.wide > .body {
    padding: var(--space-4);
    overflow: auto;
    min-height: 0;
    flex: 1 1 auto;
  }

  dialog.wide > footer {
    padding: var(--space-3) var(--space-4);
    border-top: 1px solid var(--line);
    background: var(--panel);
    flex: 0 0 auto;
  }

  dialog::backdrop {
    background: var(--scrim);
  }

  .dialog-badge {
    margin-left: var(--space-2);
  }

  .body {
    display: grid;
    gap: var(--space-3);
    padding: var(--space-3) 0;
    min-height: 0;
  }

  @media (max-width: 42rem) {
    dialog.wide {
      width: calc(100vw - 1rem);
      max-height: calc(100dvh - 1rem);
    }
    dialog.wide > header,
    dialog.wide > .body,
    dialog.wide > footer {
      padding-left: var(--space-3);
      padding-right: var(--space-3);
    }
  }
</style>
