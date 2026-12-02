/**
 * Run notes and tags transport.
 *
 * The server owns the append-only version sequence and the timestamp; the
 * browser only trims and splits the tags the operator typed. A note is text,
 * never HTML.
 */

import { call } from "./api";
import type { Digest } from "./types";

export interface RunAnnotation {
  run_id: Digest;
  version: number;
  owner: string;
  note: string;
  tags: string[];
  created_at: string;
}

export interface RunAnnotations {
  run_id: Digest;
  versions: RunAnnotation[];
}

/** Read one run's annotation history. */
export async function listAnnotations(runId: string): Promise<RunAnnotations> {
  return call<RunAnnotations>(
    `/runs/${encodeURIComponent(runId)}/annotations`,
  );
}

/** Append one annotation version. */
export async function annotateRun(
  runId: string,
  note: string,
  tags: readonly string[],
): Promise<RunAnnotation> {
  return call<RunAnnotation>(
    `/runs/${encodeURIComponent(runId)}/annotations`,
    {
      method: "POST",
      body: JSON.stringify({ note, tags }),
    },
  );
}

/** Split a comma-separated tag input into trimmed, unique, sorted tags. */
export function tagsFromInput(raw: string): string[] {
  return [...new Set(raw.split(",").map((tag) => tag.trim()).filter((tag) => tag !== ""))].sort();
}
