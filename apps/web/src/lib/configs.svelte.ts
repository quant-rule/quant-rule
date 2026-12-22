import { call, errorText } from "./api";
import { createScopedStore } from "./scopedStore";
import type { ConfigSummary, Digest, SubmitRunResponse } from "./types";

/** What the Configs screen knows. */
export interface Configs {
  items: ConfigSummary[];
  loading: boolean;
  error: string | null;
  submitting: string | null;
  lastRun: Digest | null;
}

const initial = (): Configs => ({
  items: [],
  loading: false,
  error: null,
  submitting: null,
  lastRun: null,
});

let current = $state<Configs>(initial());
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

/** Read the current configs state. */
export function configs(): Configs {
  return scoped.read();
}

/** Read the server's config catalog. */
export async function load(): Promise<void> {
  const at = scoped.begin();
  current = { ...current, loading: current.items.length === 0, error: null };
  try {
    const items = await call<ConfigSummary[]>("/catalog/configs");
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

/** Submit a run for one valid config and dataset. */
export async function submit(
  configId: string,
  dataVersion: Digest,
  modelArtifactId: Digest | null = null,
): Promise<void> {
  const at = scoped.begin();
  current = { ...current, submitting: configId, error: null, lastRun: null };
  try {
    const response = await call<SubmitRunResponse>("/runs", {
      method: "POST",
      body: JSON.stringify({
        data_version: dataVersion,
        config_id: configId,
        ...(modelArtifactId === null
          ? {}
          : { model_artifact_id: modelArtifactId }),
      }),
    });
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, submitting: null, lastRun: response.run_id };
  } catch (error) {
    if (!scoped.isCurrent(at)) {
      return;
    }
    current = { ...current, submitting: null, error: errorText(error) };
  }
}
