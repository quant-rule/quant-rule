import { ApiError, errorText } from "./api";
import { createScopedStore } from "./scopedStore";
import {
  createSignal,
  DEFAULT_SIGNAL_LIMIT,
  fetchSignal,
  listSignals,
  type ArtifactRecord,
  type SignalRequest,
  type SignalResponse,
} from "./signals";

/** What the Signals screen knows. */
export interface Signals {
  items: ArtifactRecord[];
  loading: boolean;
  error: string | null;
  selected: string | null;
  detail: ArtifactRecord | null;
  detailLoading: boolean;
  creating: boolean;
  created: SignalResponse | null;
  unavailable: boolean;
  /** The page size the user asked for; 50 matches the server default. */
  limit: number;
}

const EMPTY: Signals = {
  items: [],
  loading: false,
  error: null,
  selected: null,
  detail: null,
  detailLoading: false,
  creating: false,
  created: null,
  unavailable: false,
  limit: DEFAULT_SIGNAL_LIMIT,
};

const initial = (): Signals => ({ ...EMPTY });

let current = $state<Signals>(initial());
const scoped = createScopedStore(
  () => current,
  (next) => {
    current = next;
  },
  initial,
);

/** Drop every row and the open detail; the next read belongs to the active profile. */
export function reset(): void {
  scoped.reset();
}

/** Read the current signals state. */
export function signals(): Signals {
  return scoped.read();
}

/**
 * Replace the page size and re-read the list.
 *
 * The shell's `signal list --limit` is a positive integer; anything else falls
 * back to the server default rather than sending a query the API rejects.
 */
export function setLimit(limit: number): void {
  const next =
    Number.isInteger(limit) && limit > 0 ? Math.min(limit, 200) : DEFAULT_SIGNAL_LIMIT;
  if (next === current.limit) {
    return;
  }
  current = { ...current, limit: next };
  void load();
}

/** Read the profile's signal metadata. */
export async function load(): Promise<void> {
  const at = scoped.begin();
  current = { ...current, loading: current.items.length === 0, error: null };
  try {
    const items = await listSignals(current.limit);
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = {
      ...current,
      items,
      loading: false,
      error: null,
      unavailable: false,
    };
  } catch (error) {
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, items: [], loading: false, error: errorText(error) };
  }
}

/** Read one signal record. */
export async function select(signalId: string): Promise<void> {
  const at = scoped.begin();
  current = { ...current, selected: signalId, detailLoading: true, error: null };
  try {
    const detail = await fetchSignal(signalId);
    if (!scoped.isCurrent(at) || current.selected !== signalId) {
      return;
    }
    current = { ...current, detail, detailLoading: false };
  } catch (error) {
    if (!scoped.isCurrent(at) || current.selected !== signalId) {
      return;
    }
    current = { ...current, detail: null, detailLoading: false, error: errorText(error) };
  }
}

/**
 * Ask the strategy service for one signal.
 *
 * A deployment without the strategy service answers 503. That is a recorded
 * deployment gap, not a malformed request, so the screen disables create and
 * states it; every other failure keeps its stable code.
 */
export async function create(request: SignalRequest): Promise<void> {
  const at = scoped.begin();
  current = { ...current, creating: true, created: null, error: null };
  try {
    const created = await createSignal(request);
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = {
      ...current,
      creating: false,
      created,
      detail: created.artifact,
      selected: created.artifact.summary.artifact_id,
    };
    await load();
  } catch (error) {
    if (!scoped.isCurrent(at)) {
      return;
    }
    if (
      error instanceof ApiError &&
      (error.status === 503 || error.code === "service.unavailable")
    ) {
      current = {
        ...current,
        creating: false,
        unavailable: true,
        error:
          "signal create is unavailable: this deployment does not run the strategy service (503 service.unavailable)",
      };
      return;
    }
    current = { ...current, creating: false, error: errorText(error) };
  }
}
