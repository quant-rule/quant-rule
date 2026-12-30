<script lang="ts">
  /**
   * One action control gated by the record's server-owned availability.
   *
   * A record without `allowed_actions` renders nothing; a record with the list
   * renders the control enabled only when the list names the action. The
   * predicate is never duplicated in the client. A disabled control states why
   * it is disabled instead of going silent.
   */
  import { actionLabel, actionState, type ActionRecord } from "./actions";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";

  let {
    record,
    action,
    onAction,
    label,
    testId,
    disabled = false,
    reason,
  }: {
    record: ActionRecord | null | undefined;
    action: string;
    onAction: (action: string) => void;
    label?: string;
    testId?: string;
    disabled?: boolean;
    /** What the reader can do instead, when the server withholds the action. */
    reason?: string;
  } = $props();

  const instanceId = $props.id();
  const reasonId = $derived(`${instanceId}-action-reason-${action}`);
  const state = $derived(actionState(record, action));
  const link = $derived(connection());
  const mutationAllowed = $derived(
    action === "fetch" || action === "compare" || canMutate(link.state),
  );
  const enabled = $derived(state === "enabled" && !disabled && mutationAllowed);
  const explanation = $derived(
    enabled
      ? undefined
      : !mutationAllowed
        ? "Writes are disabled while the gateway connection is blocked."
        : disabled
          ? "Another operation is in progress."
          : (reason ?? "The server does not allow this action for this record."),
  );
</script>

{#if state !== "hidden"}
  <button
    type="button"
    data-action={action}
    data-allowed={enabled}
    data-testid={testId}
    disabled={!enabled}
    title={explanation}
    aria-describedby={explanation ? reasonId : undefined}
    onclick={() => onAction(action)}
  >
    {label ?? actionLabel(action)}
  </button>
  {#if explanation}
    <span id={reasonId} class="visually-hidden">{explanation}</span>
  {/if}
{/if}
