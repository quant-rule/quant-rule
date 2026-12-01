<script lang="ts">
  /**
   * One action control gated by the record's server-owned availability.
   *
   * A record without `allowed_actions` renders nothing; a record with the list
   * renders the control enabled only when the list names the action. The
   * predicate is never duplicated in the client. Record responses from #1364
   * carry the list; D2 wires the remaining action controls to this component.
   */
  import { actionLabel, actionState, type ActionRecord } from "./actions";

  let {
    record,
    action,
    onAction,
    label,
    testId,
    disabled = false,
  }: {
    record: ActionRecord | null | undefined;
    action: string;
    onAction: (action: string) => void;
    label?: string;
    testId?: string;
    disabled?: boolean;
  } = $props();

  const state = $derived(actionState(record, action));
  const enabled = $derived(state === "enabled" && !disabled);
</script>

{#if state !== "hidden"}
  <button
    type="button"
    data-action={action}
    data-allowed={enabled}
    data-testid={testId}
    disabled={!enabled}
    onclick={() => onAction(action)}
  >
    {label ?? actionLabel(action)}
  </button>
{/if}
