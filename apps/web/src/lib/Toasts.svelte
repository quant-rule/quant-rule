<script lang="ts">
  /**
   * The toast region.
   *
   * One live region for the whole client: a screen reports an outcome once and
   * the reader hears it without the screen having to own a banner.
   */
  import { dismiss, toasts } from "./toast.svelte";

  const items = $derived(toasts());
</script>

<div class="toasts" role="log" aria-live="polite" aria-atomic="false">
  {#each items as toast (toast.id)}
    <div class="toast {toast.tone}">
      <span>{toast.message}</span>
      <button type="button" class="ghost xs" onclick={() => dismiss(toast.id)} aria-label="Dismiss">
        Dismiss
      </button>
    </div>
  {/each}
</div>

<style>
  .toasts {
    position: fixed;
    right: var(--space-5);
    bottom: var(--space-5);
    display: grid;
    gap: var(--space-2);
    z-index: 60;
    max-width: min(28rem, calc(100vw - 2rem));
  }

  .toast {
    display: flex;
    gap: var(--space-3);
    align-items: baseline;
    justify-content: space-between;
    background: var(--panel);
    border: 1px solid var(--line);
    border-left-width: 3px;
    border-radius: var(--radius-2);
    padding: var(--space-3);
    box-shadow: var(--shadow-2);
    font-size: var(--text-sm);
  }

  .toast.ok { border-left-color: var(--ok); }
  .toast.error { border-left-color: var(--error); color: var(--error-text); }
  .toast.info { border-left-color: var(--info); }
</style>
