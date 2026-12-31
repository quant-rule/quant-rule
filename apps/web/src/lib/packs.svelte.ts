import { errorText } from "./api";
import {
  createPack,
  fetchPack,
  freezePack,
  listPacks,
  retirePack,
  validatePack,
  type PackFilter,
  type PackRecord,
  type PackSummary,
} from "./packs";
import { createScopedStore } from "./scopedStore";

/** What the Packs screen knows. */
export interface Packs {
  items: PackSummary[];
  filter: PackFilter;
  loading: boolean;
  error: string | null;
  selected: string | null;
  detail: PackRecord | null;
  detailLoading: boolean;
  acting: string | null;
  created: PackRecord | null;
}

const EMPTY: Packs = {
  items: [],
  filter: {},
  loading: false,
  error: null,
  selected: null,
  detail: null,
  detailLoading: false,
  acting: null,
  created: null,
};

const initial = (): Packs => ({ ...EMPTY });

let current = $state<Packs>(initial());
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

/** Read the current packs state. */
export function packs(): Packs {
  return scoped.read();
}

/** Read the profile's packs, optionally changing the filter. */
export async function load(filter: PackFilter = current.filter): Promise<void> {
  const at = scoped.begin();
  current = {
    ...current,
    filter,
    loading: current.items.length === 0,
    error: null,
  };
  try {
    const items = await listPacks(filter);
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

/** Return to the pack list and drop the open record. */
export function clearSelection(): void {
  current = { ...current, selected: null, detail: null, detailLoading: false };
}

/** Read one pack record. */
export async function select(packId: string): Promise<void> {
  const at = scoped.begin();
  current = { ...current, selected: packId, detailLoading: true, error: null };
  try {
    const detail = await fetchPack(packId);
    if (!scoped.isCurrent(at) || current.selected !== packId) {
      return;
    }
    current = { ...current, detail, detailLoading: false };
  } catch (error) {
    if (!scoped.isCurrent(at) || current.selected !== packId) {
      return;
    }
    current = { ...current, detail: null, detailLoading: false, error: errorText(error) };
  }
}

/** Register one local document, then show the server's record. */
export async function create(file: File): Promise<void> {
  const at = scoped.begin();
  current = { ...current, acting: "create", created: null, error: null };
  try {
    const record = await createPack(file);
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = {
      ...current,
      acting: null,
      created: record,
      detail: record,
      selected: record.summary.pack_id,
    };
    await load();
  } catch (error) {
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, acting: null, error: errorText(error) };
  }
}

/** Re-validate, freeze, or retire one pack and keep the returned record. */
export async function transition(
  packId: string,
  action: "validate" | "freeze" | "retire",
): Promise<void> {
  const at = scoped.begin();
  current = { ...current, acting: `${action}:${packId}`, error: null };
  try {
    const record =
      action === "validate"
        ? await validatePack(packId)
        : action === "freeze"
          ? await freezePack(packId)
          : await retirePack(packId);
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = {
      ...current,
      acting: null,
      detail: record,
      selected: record.summary.pack_id,
    };
    await load();
  } catch (error) {
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, acting: null, error: errorText(error) };
  }
}
