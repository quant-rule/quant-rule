import { call, errorText, uploadDataset } from "./api";
import { createScopedStore } from "./scopedStore";
import type { DatasetSummary, QualityReport } from "./types";

/** What the Datasets screen knows. */
export interface Datasets {
  items: DatasetSummary[];
  loading: boolean;
  uploading: boolean;
  error: string | null;
  lastQuality: QualityReport | null;
}

const initial = (): Datasets => ({
  items: [],
  loading: false,
  uploading: false,
  error: null,
  lastQuality: null,
});

let current = $state<Datasets>(initial());
const scoped = createScopedStore(
  () => current,
  (next) => {
    current = next;
  },
  initial,
);

/** Drop every row; the next read belongs to the active profile. */
export function reset(): void {
  scoped.reset();
}

/** Read the current datasets state. */
export function datasets(): Datasets {
  return scoped.read();
}

/** Load the profile's datasets. A failure shows the code and drops stale rows. */
export async function load(): Promise<void> {
  const at = scoped.begin();
  current = { ...current, loading: true, error: null, lastQuality: null };
  try {
    const items = await call<DatasetSummary[]>("/catalog/datasets");
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, items, loading: false };
  } catch (error) {
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, items: [], loading: false, error: errorText(error) };
  }
}

/** Upload one CSV, then reload the list so the server's record is what shows. */
export async function upload(file: File, tolerant = false, name = ""): Promise<void> {
  const at = scoped.begin();
  current = { ...current, uploading: true, error: null, lastQuality: null };
  try {
    const record = await uploadDataset(file, { tolerant, name });
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, uploading: false };
    await load();
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, lastQuality: record.quality };
  } catch (error) {
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, uploading: false, error: errorText(error) };
  }
}
