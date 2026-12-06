/**
 * The simulation runs list.
 *
 * The store holds one server resource. A failed read drops the rows instead of
 * presenting stale research, and the create call re-reads the list so the
 * screen shows what the server recorded.
 *
 * The list endpoint publishes a summary. The premise and decision columns need
 * the decision and the creation time, which the run detail already publishes;
 * a missing summary field is read from that detail once and cached for the
 * profile scope. The browser never infers a decision from a status word.
 */

import { errorText } from "./api";
import {
  createRun,
  fetchRun,
  listRuns,
  SIMULATION_LIST_LIMIT,
  type SimulationCreate,
  type SimulationDecision,
  type SimulationSummary,
} from "./simulation";

/** What the simulation runs screen knows. */
export interface Simulations {
  items: SimulationSummary[];
  loading: boolean;
  error: string | null;
  creating: boolean;
}

let current = $state<Simulations>({
  items: [],
  loading: false,
  error: null,
  creating: false,
});

/** A counter that makes an in-flight read from a previous profile stale. */
let generation = 0;

/** The detail fields the summary projection may omit, cached per sim id. */
const detailFields = new Map<
  string,
  {
    status: SimulationSummary["status"];
    decision: SimulationDecision | null;
    created_at: string | undefined;
  }
>();

let filters: { status?: import("./simulation").SimulationStatus; limit: number } = { limit: SIMULATION_LIST_LIMIT };

/** Drop every row; the next read belongs to the active profile. */
export function reset(): void {
  generation += 1;
  detailFields.clear();
  filters = { limit: SIMULATION_LIST_LIMIT };
  current = { items: [], loading: false, error: null, creating: false };
}

/** Read the current runs state. */
export function simulations(): Simulations {
  return current;
}

/** Read the server's list; a failure clears the rows. */
export function setFilters(next: { status?: import("./simulation").SimulationStatus; limit: number }): void {
  filters = next;
  void load();
}

function needsDetail(item: SimulationSummary): boolean {
  if (item.decision !== undefined && item.created_at !== undefined) {
    return false;
  }
  const cached = detailFields.get(item.sim_id);
  return cached === undefined || cached.status !== item.status;
}

function mergeDetail(item: SimulationSummary, detail: {
  decision: SimulationDecision | null;
  created_at: string | undefined;
}): SimulationSummary {
  return {
    ...item,
    decision: item.decision === undefined ? detail.decision : item.decision,
    created_at: item.created_at === undefined ? detail.created_at : item.created_at,
  };
}

/**
 * Read the published detail for rows whose summary omits a decision or time.
 *
 * The read is a presentation fill for a column the list endpoint does not
 * carry; a failed fill leaves an em dash rather than inventing a value.
 */
async function fillDetails(
  items: readonly SimulationSummary[],
  at: number,
): Promise<void> {
  const wanted = items.filter(needsDetail);
  if (wanted.length === 0) {
    return;
  }
  const results = await Promise.allSettled(
    wanted.map(async (item) => {
      const run = await fetchRun(item.sim_id);
      const detail = {
        status: run.status,
        decision: run.decision ?? null,
        created_at: run.created_at,
      };
      return { simId: item.sim_id, detail };
    }),
  );
  if (at !== generation) {
    return;
  }
  const filled = new Map<
    string,
    {
      status: SimulationSummary["status"];
      decision: SimulationDecision | null;
      created_at: string | undefined;
    }
  >();
  for (const result of results) {
    if (result.status === "fulfilled") {
      detailFields.set(result.value.simId, result.value.detail);
      filled.set(result.value.simId, result.value.detail);
    }
  }
  if (filled.size === 0) {
    return;
  }
  current = {
    ...current,
    items: current.items.map((item) => {
      const detail = filled.get(item.sim_id) ?? detailFields.get(item.sim_id);
      return detail === undefined ? item : mergeDetail(item, detail);
    }),
  };
}

export async function load(): Promise<void> {
  const at = generation;
  const first = current.items.length === 0;
  current = { ...current, loading: first, error: null };
  try {
    const items = await listRuns({ limit: filters.limit, ...(filters.status === undefined ? {} : { status: filters.status }) });
    if (at !== generation) {
      return;
    }
    current = { ...current, items, loading: false, error: null };
    const cached = items.map((item) => {
      const detail = detailFields.get(item.sim_id);
      return detail === undefined ? item : mergeDetail(item, detail);
    });
    current = { ...current, items: cached };
    await fillDetails(cached, at);
  } catch (error) {
    if (at !== generation) {
      return;
    }
    current = { ...current, items: [], loading: false, error: errorText(error) };
  }
}

/** Create one run, re-read the list, and return the new id or null. */
export async function create(input: SimulationCreate): Promise<string | null> {
  const at = generation;
  current = { ...current, creating: true, error: null };
  try {
    const simId = await createRun(input);
    if (at !== generation) {
      return null;
    }
    current = { ...current, creating: false };
    await load();
    return simId;
  } catch (error) {
    if (at !== generation) {
      return null;
    }
    current = { ...current, creating: false, error: errorText(error) };
    return null;
  }
}
