/**
 * Runtime history over the shared client API.
 *
 * The row shape is the generated `HistoryRow` view. The server also publishes
 * `allowed_actions` on each summary, so the browser enables archive and erase
 * from the same list the gateway enforces instead of re-deriving a predicate.
 */

import { call, callVoid } from "./api";
import { normalizedLimit } from "./commandFilters";
import { commandById } from "./generated/contract";
import type { DatasetSummary, RunSummary, StageRunSummary } from "./types";
import type { ImprovementRunSummary } from "./research";
import type { SimulationSummary } from "./simulation";

/** The runtime kinds the History screen lists. */
export type HistoryKind = "run" | "stage" | "research" | "simulation" | "dataset";

/** The action a history preview describes. */
export type HistoryAction = "archive" | "erase";

/** One normalized history row, shaped like the generated `HistoryRow`. */
export interface HistoryEntry {
  kind: HistoryKind;
  id: string;
  state: string;
  timestamp: string | null;
  archived_at: string | null;
  bytes: number | null;
  /** The server-owned actions this record allows. */
  allowed_actions: string[];
}

/** The dry-run result the generated `HistoryActionResult` view describes. */
export interface HistoryActionResult {
  kind: HistoryKind;
  id: string;
  dry_run: boolean;
  bytes: number | null;
}

/** The label shown on a tab. */
export const HISTORY_KINDS: { id: HistoryKind; label: string }[] = [
  { id: "run", label: "Runs" },
  { id: "stage", label: "Stages" },
  { id: "research", label: "Research" },
  { id: "simulation", label: "Simulations" },
  { id: "dataset", label: "Datasets" },
];

/**
 * The list limit the generated `history list` command declares.
 *
 * The browser therefore omits `--limit` with the same value the shell uses
 * when the option is absent.
 */
export const HISTORY_LIST_LIMIT = Number(
  commandById("history.list")?.options.find((option) => option.name === "limit")
    ?.default ?? "50",
);

/** Whether a kind can be archived. */
export function canArchive(kind: HistoryKind): boolean {
  return kind !== "stage";
}

/**
 * The intent of one archive or erase, without calling the server.
 *
 * The shell's `--dry-run` prints the same sentence and returns a record with
 * `dry_run: true`, so the browser reaches that behavior from the same row.
 */
export function previewAction(
  action: HistoryAction,
  kind: HistoryKind,
  id: string,
): HistoryActionResult {
  // The action is part of the printed sentence, not the result view; the
  // signature keeps both call sites explicit about which intent they preview.
  void action;
  return { kind, id, dry_run: true, bytes: null };
}

/** The sentence a dry run prints; it names the action, kind, and record. */
export function previewText(
  action: HistoryAction,
  kind: HistoryKind,
  id: string,
): string {
  return `would ${action} ${kind} ${id}`;
}

/** Read one kind. */
export async function list(
  kind: HistoryKind,
  includeArchived: boolean,
  limit = HISTORY_LIST_LIMIT,
): Promise<HistoryEntry[]> {
  const safeLimit = normalizedLimit(commandById("history.list"), limit);
  switch (kind) {
    case "run": {
      const rows = await call<RunSummary[]>(
        `/runs?limit=${safeLimit}${includeArchived ? "&include_archived=true" : ""}`,
      );
      return rows.map((row) => ({
        kind,
        id: row.run_id,
        state: row.status,
        timestamp: row.submitted_at,
        archived_at: row.archived_at ?? null,
        bytes: null,
        allowed_actions: row.allowed_actions ?? [],
      }));
    }
    case "stage": {
      const rows = await call<StageRunSummary[]>(`/stages/runs?limit=${safeLimit}`);
      return rows.map((row) => ({
        kind,
        id: row.stage_run_id,
        state: row.state,
        timestamp: row.submitted_at,
        archived_at: null,
        bytes: null,
        allowed_actions: row.allowed_actions ?? [],
      }));
    }
    case "research": {
      const rows = await call<ImprovementRunSummary[]>(
        `/research/runs?limit=${safeLimit}${includeArchived ? "&include_archived=true" : ""}`,
      );
      return rows.map((row) => ({
        kind,
        id: row.improvement_id,
        state: row.state,
        timestamp: row.created_at,
        archived_at: row.archived_at ?? null,
        bytes: null,
        allowed_actions: row.allowed_actions ?? [],
      }));
    }
    case "simulation": {
      const rows = await call<SimulationSummary[]>(
        `/simulation/runs?limit=${safeLimit}${includeArchived ? "&include_archived=true" : ""}`,
      );
      return rows.map((row) => ({
        kind,
        id: row.sim_id,
        state: row.status,
        timestamp: null,
        archived_at: row.archived_at ?? null,
        bytes: null,
        allowed_actions: row.allowed_actions ?? [],
      }));
    }
    case "dataset": {
      const rows = await call<DatasetSummary[]>(
        `/catalog/datasets${includeArchived ? "?include_archived=true" : ""}`,
      );
      // The dataset list has no limit parameter, so the shell truncates
      // locally; the browser applies the same declared, bounded limit.
      return rows.slice(0, safeLimit).map((row) => ({
        kind,
        id: row.data_version,
        state: row.name,
        timestamp: null,
        archived_at: row.archived_at ?? null,
        bytes: row.bytes,
        allowed_actions: row.allowed_actions ?? [],
      }));
    }
  }
}

/** Archive one record. */
export async function archive(kind: HistoryKind, id: string): Promise<void> {
  const path =
    kind === "run"
      ? `/runs/${encodeURIComponent(id)}/archive`
      : kind === "research"
        ? `/research/runs/${encodeURIComponent(id)}/archive`
        : kind === "simulation"
          ? `/simulation/runs/${encodeURIComponent(id)}/archive`
          : `/catalog/datasets/${encodeURIComponent(id)}/archive`;
  await call(path, { method: "POST" });
}

/** Erase one archived record. */
export async function erase(kind: HistoryKind, id: string, confirm: string): Promise<void> {
  if (confirm !== id) {
    throw new Error("the confirmation must equal the record id");
  }
  if (kind === "stage") {
    await callVoid(`/stages/runs/${encodeURIComponent(id)}`, { method: "DELETE" });
    return;
  }
  const path =
    kind === "run"
        ? `/runs/${encodeURIComponent(id)}?confirm=${encodeURIComponent(confirm)}`
        : kind === "research"
          ? `/research/runs/${encodeURIComponent(id)}?confirm=${encodeURIComponent(confirm)}`
          : kind === "simulation"
            ? `/simulation/runs/${encodeURIComponent(id)}?confirm=${encodeURIComponent(confirm)}`
            : `/catalog/datasets/${encodeURIComponent(id)}?confirm=${encodeURIComponent(confirm)}`;
  await call(path, { method: "DELETE" });
}
