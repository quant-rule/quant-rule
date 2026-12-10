/**
 * The changed leaf paths between two inspected configs.
 *
 * The comparison walks every published section, including the recorded
 * references, and reports only the paths whose exact value differs. It names
 * what changed; it never decides whether the change is valid or preferable.
 */

import type { ConfigDetail } from "./types";

/** One changed leaf path. */
export interface DiffRow {
  readonly path: string;
  readonly status: "changed" | "added" | "removed";
  readonly left: unknown;
  readonly right: unknown;
  readonly leftPresent: boolean;
  readonly rightPresent: boolean;
}

const SECTIONS = [
  "run",
  "data",
  "model",
  "execution",
  "portfolio",
  "strategy",
  "references",
] as const;

function recordOf(value: unknown): Record<string, unknown> | null {
  return value !== null && typeof value === "object" && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : null;
}

function flatten(value: unknown, path: string, out: Map<string, unknown>): void {
  if (Array.isArray(value)) {
    if (value.length === 0) {
      out.set(path, value);
      return;
    }
    value.forEach((item, index) => flatten(item, `${path}[${index}]`, out));
    return;
  }
  const record = recordOf(value);
  if (record !== null) {
    const keys = Object.keys(record);
    if (keys.length === 0) {
      out.set(path, value);
      return;
    }
    for (const key of keys) {
      flatten(record[key], `${path}.${key}`, out);
    }
    return;
  }
  out.set(path, value);
}

function compareText(left: string, right: string): number {
  return left < right ? -1 : left > right ? 1 : 0;
}

function canonical(value: unknown): string {
  if (Array.isArray(value)) {
    return `[${value.map(canonical).join(",")}]`;
  }
  const record = recordOf(value);
  if (record !== null) {
    return `{${Object.entries(record)
      .sort(([leftKey], [rightKey]) => compareText(leftKey, rightKey))
      .map(([key, child]) => `${JSON.stringify(key)}:${canonical(child)}`)
      .join(",")}}`;
  }
  return JSON.stringify(value) ?? "null";
}

function sectionMap(detail: ConfigDetail): Map<string, unknown> {
  const values: Record<string, unknown> = {
    run: detail.run,
    data: detail.data,
    model: detail.model,
    execution: detail.execution,
    portfolio: detail.portfolio,
    strategy: detail.strategy,
    references: detail.references,
  };
  const out = new Map<string, unknown>();
  for (const name of SECTIONS) {
    flatten(values[name], `sections.${name}`, out);
  }
  return out;
}

/** Compare two inspected configs, including the recorded reference set. */
export function configDiffRows(left: ConfigDetail, right: ConfigDetail): DiffRow[] {
  const leftMap = sectionMap(left);
  const rightMap = sectionMap(right);
  const paths = new Set([...leftMap.keys(), ...rightMap.keys()]);
  const result: DiffRow[] = [];
  for (const path of [...paths].sort(compareText)) {
    const leftPresent = leftMap.has(path);
    const rightPresent = rightMap.has(path);
    const before = leftMap.get(path);
    const after = rightMap.get(path);
    if (leftPresent && rightPresent && canonical(before) === canonical(after)) {
      continue;
    }
    result.push({
      path,
      status: !leftPresent ? "added" : !rightPresent ? "removed" : "changed",
      left: before,
      right: after,
      leftPresent,
      rightPresent,
    });
  }
  return result;
}
