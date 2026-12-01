/**
 * Hash routing for the browser client.
 *
 * The shell addresses a record by id; the browser uses the same idea in the URL
 * fragment so a run, stage, simulation, research record, pack, dataset, or
 * config can be reopened and shared. The router is presentation only: a panel
 * still reads the gateway and owns its selection.
 */

import { parseHash, type Route } from "./router";
import type { Section } from "./capabilities";

export { parseHash, type Route } from "./router";

const initialHash = typeof window === "undefined" ? "" : window.location.hash;
let current = $state<Route>(parseHash(initialHash));

/** Read the current route. */
export function route(): Route {
  return current;
}

/** The record id in the current route, if any. */
export function recordId(): string | null {
  return current.id;
}

/** Move to a section, optionally opening one record. */
export function navigate(
  section: Section,
  id?: string,
  query?: URLSearchParams,
): void {
  const suffix = query === undefined || query.toString() === "" ? "" : `?${query.toString()}`;
  const next = `#/${section}${id === undefined || id === "" ? "" : `/${encodeURIComponent(id)}`}${suffix}`;
  if (window.location.hash === next) {
    current = parseHash(next);
    return;
  }
  window.location.hash = next;
}

if (typeof window !== "undefined") {
  window.addEventListener("hashchange", () => {
    current = parseHash(window.location.hash);
  });
}
