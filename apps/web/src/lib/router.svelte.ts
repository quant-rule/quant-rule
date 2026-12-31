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
const RECENT_KEY = "quantrule.recent";
const RECENT_LIMIT = 10;

/** One recently opened record. */
export interface RecentRecord {
  section: Section;
  id: string;
}

function readRecent(): RecentRecord[] {
  if (typeof window === "undefined") {
    return [];
  }
  try {
    const raw = window.localStorage.getItem(RECENT_KEY);
    if (raw === null) {
      return [];
    }
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) {
      return [];
    }
    return parsed.filter(
      (item): item is RecentRecord =>
        typeof item === "object" &&
        item !== null &&
        typeof (item as RecentRecord).section === "string" &&
        typeof (item as RecentRecord).id === "string",
    );
  } catch {
    return [];
  }
}

function recordRecent(section: Section, id: string): void {
  const next = [
    { section, id },
    ...readRecent().filter((item) => item.section !== section || item.id !== id),
  ].slice(0, RECENT_LIMIT);
  try {
    window.localStorage.setItem(RECENT_KEY, JSON.stringify(next));
  } catch {
    // A private or full store simply loses the convenience list.
  }
}

/** The recently opened records, newest first. */
export function recentRecords(): RecentRecord[] {
  return readRecent();
}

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
  if (id !== undefined && id !== "") {
    recordRecent(section, id);
  }
  if (window.location.hash !== next) {
    window.location.hash = next;
  }
  // Reflect the navigation immediately; waiting for hashchange lets a quick
  // follow-up click observe a stale record id and reopen the previous record.
  current = parseHash(next);
}

if (typeof window !== "undefined") {
  window.addEventListener("hashchange", () => {
    current = parseHash(window.location.hash);
  });
}
