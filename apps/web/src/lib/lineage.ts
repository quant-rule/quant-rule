/**
 * Run lineage transport.
 *
 * A run with no recorded lineage is refused with the stable
 * `run.lineage_not_found` code, the same result the shell prints. The browser
 * shows that refusal instead of inventing an empty record; a substituted or
 * unavailable record must not look empty either.
 */

import { call } from "./api";
import type { Digest, RunLineage } from "./types";

/** Read one run's recorded references. */
export async function fetchRunLineage(runId: Digest): Promise<RunLineage> {
  return await call<RunLineage>(`/runs/${encodeURIComponent(runId)}/lineage`);
}
