import { call, errorText } from "./api";
import { selectionIsCurrent } from "./selection";
import { pollDelay } from "./runs";
import { createScopedStore } from "./scopedStore";
import type { RunDetail, RunState, RunSummary } from "./types";

/** What the runs inbox knows. */
export interface Runs {
  items: RunSummary[];
  loading: boolean;
  error: string | null;
  selected: string | null;
  detail: RunDetail | null;
  detailLoading: boolean;
}

const initial = (): Runs => ({
  items: [],
  loading: false,
  error: null,
  selected: null,
  detail: null,
  detailLoading: false,
});

let current = $state<Runs>(initial());
const scoped = createScopedStore(
  () => current,
  (next) => {
    current = next;
  },
  initial,
);

let filters: { status?: RunState; limit: number } = { limit: 50 };

/** Drop every row and the open detail; the next read belongs to the active profile. */
export function reset(): void {
  scoped.reset();
  filters = { limit: 50 };
}

/** Read the current runs state. */
export function runs(): Runs {
  return scoped.read();
}

/** Read the server's list; a failure drops the rows rather than showing stale ones. */
export async function load(): Promise<void> {
  const at = scoped.begin();
  const first = current.items.length === 0;
  current = { ...current, loading: first, error: null };
  try {
    const query = new URLSearchParams({ limit: String(filters.limit) });
    if (filters.status !== undefined) query.set("status", filters.status);
    const items = await call<RunSummary[]>(`/runs?${query.toString()}`);
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, items, loading: false, error: null };
  } catch (error) {
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, items: [], loading: false, error: errorText(error) };
  }
}

/** Read one run's detail. */
export async function loadDetail(runId: string): Promise<void> {
  const at = scoped.begin();
  current = { ...current, detailLoading: true, error: null };
  try {
    const detail = await call<RunDetail>(`/runs/${encodeURIComponent(runId)}`);
    if (!selectionIsCurrent(at, runId, scoped.generation(), current.selected)) {
      return;
    }
    current = { ...current, detail, detailLoading: false, error: null };
  } catch (error) {
    if (!selectionIsCurrent(at, runId, scoped.generation(), current.selected)) {
      return;
    }
    current = { ...current, detail: null, detailLoading: false, error: errorText(error) };
  }
}

/** Open one run. */
export async function select(runId: string): Promise<void> {
  current = { ...current, selected: runId, detail: null, detailLoading: true };
  await loadDetail(runId);
}

/** Return to the list. */
export function setFilters(
  next: { status?: RunState; limit: number },
  read = true,
): void {
  filters = next;
  if (read) {
    void load();
  }
}

export function clearSelection(): void {
  current = { ...current, selected: null, detail: null, detailLoading: false };
}

/**
 * Start the inbox poll.
 *
 * The next delay follows the current rows: 2 s while a run is active and 30 s
 * otherwise. The returned function stops the chain; call it on unmount.
 */
export function startPolling(): () => void {
  let stopped = false;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const tick = async (): Promise<void> => {
    if (stopped) {
      return;
    }
    await load();
    if (current.selected !== null) {
      await loadDetail(current.selected);
    }
    if (stopped) {
      return;
    }
    timer = setTimeout(() => {
      void tick();
    }, pollDelay(current.items));
  };

  void tick();
  return () => {
    stopped = true;
    if (timer !== undefined) {
      clearTimeout(timer);
      timer = undefined;
    }
  };
}

/** Cancel an active run, then read the server's new state. */
export async function cancel(runId: string): Promise<void> {
  const at = scoped.begin();
  try {
    await call(`/runs/${encodeURIComponent(runId)}/cancel`, { method: "POST" });
    if (!scoped.isCurrent(at)) {
      return;
    }
    await load();
    if (current.selected === runId) {
      await loadDetail(runId);
    }
  } catch (error) {
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, error: errorText(error) };
  }
}
