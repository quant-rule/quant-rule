import { call } from "./api";
import type { RunComparison, RunState, RunSummary } from "./types";

/** Whether a run still expects to change. */
export function isActive(status: RunState): boolean {
  return status === "queued" || status === "running";
}

/** The contract bounds for `run watch`. */
export const WATCH_INTERVAL_MIN = 1;
/** The contract upper bound for `run watch --interval`. */
export const WATCH_INTERVAL_MAX = 60;
/** The contract lower bound for `run watch --timeout`. */
export const WATCH_TIMEOUT_MIN = 1;
/** The contract upper bound for `run watch --timeout`. */
export const WATCH_TIMEOUT_MAX = 3600;

/** Clamp one user-entered watch value to the contract bounds. */
export function clampWatch(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) {
    return min;
  }
  return Math.min(max, Math.max(min, Math.trunc(value)));
}

/** The next poll delay: fast while a run is active, slow otherwise. */
export function pollDelay(items: RunSummary[]): number {
  return items.some((item) => isActive(item.status)) ? 2_000 : 30_000;
}

/** A compact run or data id for a table cell. */
export function shortId(value: string): string {
  return value.length > 18 ? `${value.slice(0, 15)}…` : value;
}

/** A duration from the control plane, or an em dash when unfinished. */
export function elapsed(milliseconds: number | null): string {
  if (milliseconds === null) {
    return "—";
  }
  const seconds = milliseconds / 1_000;
  return seconds < 10 ? `${seconds.toFixed(1)}s` : `${Math.round(seconds)}s`;
}

/** An RFC 3339 instant as a UTC table value. */
export function submitted(iso: string): string {
  return iso.replace("T", " ").replace(".000Z", "Z");
}

/** A Unix-second bar time as a UTC table value. */
export function barTime(seconds: number): string {
  return new Date(seconds * 1_000)
    .toISOString()
    .replace(".000Z", "Z")
    .replace("T", " ");
}

/** A byte count in a fixed, locale-independent form. */
export function bytes(count: number): string {
  if (count < 1_024) {
    return `${count} B`;
  }
  const kib = count / 1_024;
  return kib < 1_024 ? `${kib.toFixed(1)} KiB` : `${(kib / 1_024).toFixed(1)} MiB`;
}

/** Compare two runs' published metrics; the server computes every delta. */
export async function compareRun(
  candidate: string,
  baseline: string,
): Promise<RunComparison> {
  return call<RunComparison>(
    `/runs/${encodeURIComponent(candidate)}/compare?baseline=${encodeURIComponent(baseline)}`,
  );
}

/** Find one run summary in the profile's recent list. */
export async function findRunSummary(id: string): Promise<RunSummary | null> {
  const rows = await call<RunSummary[]>("/runs?limit=200");
  return rows.find((row) => row.run_id === id) ?? null;
}
