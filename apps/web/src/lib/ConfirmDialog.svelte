<script lang="ts">
  /**
   * A confirmation for a destructive action.
   *
   * The dialog states what will change and keeps the confirm button behind an
   * explicit click; the caller owns the action and its busy state.
   */
  import CommandPreview from "./CommandPreview.svelte";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import Dialog from "./Dialog.svelte";
  import type { CommandSpec } from "./generated/contract";
  import type { FormValues } from "./optionForm";

  let {
    open,
    title,
    message,
    confirmLabel = "Confirm",
    danger = true,
    busy = false,
    error = null,
    command,
    previewValues,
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
    command?: CommandSpec;
    previewValues?: FormValues;
    onConfirm: () => void;
    onCancel: () => void;
    testId?: string;
  } = $props();

  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
</script>

<Dialog {open} {title} onClose={onCancel} {testId}>
  <p>{message}</p>
  {#if command !== undefined && previewValues !== undefined}
    <CommandPreview {command} values={previewValues} />
  {/if}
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
      disabled={busy || !mutable}
    >
      {busy ? "Working…" : confirmLabel}
    </button>
  {/snippet}
</Dialog>
