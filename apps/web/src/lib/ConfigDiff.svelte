<script lang="ts">
  /**
   * The changed leaf paths between two inspected configs.
   *
   * The comparison walks the six published sections and reports only the
   * paths whose exact value differs. It names what changed; it never decides
   * whether the change is valid or preferable.
   */
  import type { ConfigDetail } from "./types";

  interface DiffRow {
    readonly path: string;
    readonly status: "changed" | "added" | "removed";
    readonly left: unknown;
    readonly right: unknown;
    readonly leftPresent: boolean;
    readonly rightPresent: boolean;
  }

  let {
    left,
    right,
  }: {
    left: ConfigDetail;
    right: ConfigDetail;
  } = $props();

  const SECTIONS = [
    "run",
    "data",
    "model",
    "execution",
    "portfolio",
    "strategy",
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
    };
    const out = new Map<string, unknown>();
    for (const name of SECTIONS) {
      flatten(values[name], `sections.${name}`, out);
    }
    return out;
  }

  const rows = $derived.by<DiffRow[]>(() => {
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
  });

  function display(value: unknown, present: boolean): string {
    if (!present) {
      return "—";
    }
    if (value === undefined) {
      return "undefined";
    }
    if (typeof value === "string") {
      return value;
    }
    if (typeof value === "number" || typeof value === "boolean") {
      return String(value);
    }
    return JSON.stringify(value) ?? "null";
  }
</script>

<div class="config-diff" data-testid="config-diff">
  <div class="row">
    <span class="badge">{rows.length} changed field{rows.length === 1 ? "" : "s"}</span>
    <span class="muted small">
      {left.summary.name} vs {right.summary.name}
    </span>
  </div>
  {#if rows.length === 0}
    <div class="notice">
      The run, data, model, execution, portfolio, and strategy sections are
      equal.
    </div>
  {:else}
    <div class="table-scroll">
      <table>
        <thead>
          <tr>
            <th>Field path</th>
            <th>{left.summary.name}</th>
            <th>{right.summary.name}</th>
            <th>Change</th>
          </tr>
        </thead>
        <tbody>
          {#each rows as row (row.path)}
            <tr>
              <td class="mono" data-field={`diff.${row.path}`}>{row.path}</td>
              <td class="mono">{display(row.left, row.leftPresent)}</td>
              <td class="mono">{display(row.right, row.rightPresent)}</td>
              <td>
                <span class="badge {row.status === "added" ? "ok" : row.status === "removed" ? "warn" : "info"}">
                  {row.status}
                </span>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</div>

<style>
  .config-diff {
    display: grid;
    gap: var(--space-3);
  }
</style>
