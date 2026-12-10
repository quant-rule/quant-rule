<script lang="ts">
  import { configDiffRows } from "./configDiff";
  import type { ConfigDetail } from "./types";

  let {
    left,
    right,
  }: {
    left: ConfigDetail;
    right: ConfigDetail;
  } = $props();

  const rows = $derived(configDiffRows(left, right));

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
      The run, data, model, execution, portfolio, strategy, and reference
      sections are equal.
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
