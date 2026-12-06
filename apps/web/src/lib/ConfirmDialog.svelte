<script lang="ts">
  /**
   * A confirmation for a destructive action.
   *
   * The dialog states what will change and keeps the confirm button behind an
   * explicit click; the caller owns the action and its busy state.
   */
  import Dialog from "./Dialog.svelte";

  let {
    open,
    title,
    message,
    confirmLabel = "Confirm",
    danger = true,
    busy = false,
    error = null,
    onConfirm,
    onCancel,
    testId,
  }: {
    open: boolean;
    title: string;
    message: string;
    confirmLabel?: string;
    danger?: boolean;
    busy?: boolean;
    error?: string | null;
    onConfirm: () => void;
    onCancel: () => void;
    testId?: string;
  } = $props();
</script>

<Dialog {open} {title} onClose={onCancel} {testId}>
  <p>{message}</p>
  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {/if}
  {#snippet footer()}
    <button type="button" onclick={onCancel} disabled={busy}>Cancel</button>
    <button
      type="button"
      class:danger={danger}
      class:primary={!danger}
      onclick={onConfirm}
      disabled={busy}
    >
      {busy ? "Working…" : confirmLabel}
    </button>
  {/snippet}
</Dialog>
