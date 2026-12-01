/**
 * Action availability for one record.
 *
 * The server owns `allowed_actions`; the browser never duplicates the state
 * predicate. A record that does not publish the list renders no action, and a
 * record that publishes it enables only the actions it names.
 */

/** The part of a record an action control reads. */
export interface ActionRecord {
  readonly allowed_actions?: readonly string[];
}

/** How one action renders for one record. */
export type ActionState = "hidden" | "enabled" | "disabled";

/** Resolve one action against a record's server-owned availability list. */
export function actionState(
  record: ActionRecord | null | undefined,
  action: string,
): ActionState {
  if (record === null || record === undefined || !Array.isArray(record.allowed_actions)) {
    return "hidden";
  }
  return record.allowed_actions.includes(action) ? "enabled" : "disabled";
}

/** A stable label for an action id. */
export function actionLabel(action: string): string {
  const spaced = action.replace(/[-_]/g, " ");
  return spaced.length === 0 ? action : spaced[0]!.toUpperCase() + spaced.slice(1);
}
