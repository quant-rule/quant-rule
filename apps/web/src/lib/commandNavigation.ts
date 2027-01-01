/**
 * Route and focus helpers shared by the command palette and Help intentions.
 *
 * A command binding names the screen and control; it may also name the tab or
 * query that reveals that control and whether the control lives in a record
 * view. Both discovery surfaces use this one resolution so a command does not
 * land on a different tab depending on where it was chosen.
 */

import type { CommandId } from "./generated/contract";
import { navigate, recentRecords, route } from "./router.svelte";
import { bindingFor, type ScreenBinding } from "./screens";

/** The query parameters a binding needs to reveal its control. */
export function bindingQuery(
  binding: ScreenBinding,
): URLSearchParams | undefined {
  if (binding.query === undefined) return undefined;
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(binding.query)) {
    query.set(key, value);
  }
  return query;
}

/**
 * The record id a record-bound command should open.
 *
 * Keep the currently open record of the same screen when there is one;
 * otherwise reopen the most recently opened record for that screen. A command
 * that is not record-bound always lands on its screen list.
 */
export function bindingRecordId(binding: ScreenBinding): string | undefined {
  if (binding.record !== true) return undefined;
  const current = route();
  if (current.section === binding.section && current.id !== null) {
    return current.id;
  }
  const recent = recentRecords().find(
    (record) => record.section === binding.section,
  );
  return recent?.id;
}

/** Navigate to a command's owning screen, tab, and record target. */
export function navigateToBinding(command: CommandId): ScreenBinding {
  const binding = bindingFor(command);
  navigate(binding.section, bindingRecordId(binding), bindingQuery(binding));
  return binding;
}

/**
 * Focus a mounted control by its stable test id.
 *
 * A record or tab panel can mount asynchronously after navigation, so this
 * polls briefly. The target receives a negative tabindex when it is a panel
 * wrapper, making the wrapper programmatically focusable without adding it to
 * the tab order.
 */
export function focusControl(testId: string): void {
  const selector = `[data-testid="${testId}"]`;
  let remaining = 60;
  const attempt = (): void => {
    const target = document.querySelector<HTMLElement>(selector);
    if (target !== null && target.getClientRects().length > 0) {
      if (!target.hasAttribute("tabindex")) {
        target.setAttribute("tabindex", "-1");
      }
      target.focus({ preventScroll: true });
      target.scrollIntoView({ block: "center", inline: "nearest" });
      return;
    }
    remaining -= 1;
    if (remaining > 0) {
      window.setTimeout(attempt, 50);
    }
  };
  window.setTimeout(attempt, 0);
}
