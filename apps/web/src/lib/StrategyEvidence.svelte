<script module lang="ts">
  /**
   * Presentation of a strategy decision's published evidence.
   *
   * The evidence is an array of numeric event and state records. This module
   * maps the registry codes to generated words and turns each record into one
   * readable line; it never recomputes a condition, a state, or a decision.
   */
  import { directionName, eventName, eventSubtypeWord, eventType, sourceName } from "./chart/labels";
  import { formatInteger } from "./format";
  import { labelFor } from "./recordView";

  /** One readable evidence line and the published record it came from. */
  export interface EvidenceLine {
    readonly text: string;
    readonly raw: unknown;
  }

  function asRecord(value: unknown): Record<string, unknown> | null {
    if (value !== null && typeof value === "object" && !Array.isArray(value)) {
      return value as Record<string, unknown>;
    }
    return null;
  }

  function numberField(record: Record<string, unknown>, name: string): number | null {
    const value = record[name];
    return typeof value === "number" && Number.isFinite(value) ? value : null;
  }

  function stringField(record: Record<string, unknown>, name: string): string | null {
    const value = record[name];
    return typeof value === "string" ? value : null;
  }

  /** A published timeframe in seconds as the ladder code a trader reads. */
  export function timeframeCode(seconds: number): string {
    if (seconds % 86_400 === 0) return `${seconds / 86_400}d`;
    if (seconds % 3_600 === 0) return `${seconds / 3_600}h`;
    if (seconds % 60 === 0) return `${seconds / 60}m`;
    return `${seconds}s`;
  }

  /** A scalar or container as `key: value` text, never JSON. */
  export function structuredSummary(value: unknown): string {
    if (value === null || value === undefined) return "none";
    if (Array.isArray(value)) {
      return value.length === 0 ? "none" : value.map(structuredSummary).join("; ");
    }
    if (typeof value === "object") {
      const record = asRecord(value);
      if (record === null) return String(value);
      const entries = Object.entries(record);
      return entries.length === 0
        ? "none"
        : entries
            .map(([key, item]) => `${labelFor(key)}: ${structuredSummary(item)}`)
            .join(", ");
    }
    if (typeof value === "boolean") return value ? "true" : "false";
    return String(value);
  }

  function eventText(record: Record<string, unknown>): string {
    const code = numberField(record, "event_code");
    const type = numberField(record, "event_type");
    const subtype = numberField(record, "subtype");
    const source = numberField(record, "source");
    const direction = numberField(record, "direction");
    const occurred = numberField(record, "occurred_bar");
    const available = numberField(record, "available_bar");
    const parts: string[] = [];
    parts.push(type === null ? "Event" : eventType(type));
    if (code !== null) parts.push(eventName(code));
    if (type !== null && subtype !== null) parts.push(eventSubtypeWord(type, subtype));
    if (source !== null) parts.push(sourceName(source));
    if (direction !== null) parts.push(directionName(direction));
    if (occurred !== null) parts.push(`occurred bar ${formatInteger(occurred)}`);
    if (available !== null) parts.push(`available bar ${formatInteger(available)}`);
    return parts.join(" · ");
  }

  function stateText(record: Record<string, unknown>): string {
    const field = stringField(record, "field") ?? "state";
    const value = numberField(record, "value");
    const seconds = numberField(record, "timeframe_secs");
    const bar = numberField(record, "bar_index");
    const parts = [
      "State",
      `${field} = ${value === null ? "—" : formatInteger(value)}`,
    ];
    if (seconds !== null) parts.push(timeframeCode(seconds));
    if (bar !== null) parts.push(`bar ${formatInteger(bar)}`);
    return parts.join(" · ");
  }

  function evidenceText(entry: unknown): string {
    const record = asRecord(entry);
    if (record === null) return structuredSummary(entry);
    const kind = stringField(record, "kind");
    if (kind === "event") return eventText(record);
    if (kind === "state") return stateText(record);
    return structuredSummary(record);
  }

  /** One readable line per published evidence record. */
  export function evidenceLines(value: unknown): EvidenceLine[] {
    if (Array.isArray(value)) {
      return value.map((entry) => ({ text: evidenceText(entry), raw: entry }));
    }
    if (value === null || value === undefined) return [];
    return [{ text: structuredSummary(value), raw: value }];
  }

  /** One-line evidence summary for a table cell. */
  export function evidenceSummary(value: unknown): string {
    const lines = evidenceLines(value);
    return lines.length === 0
      ? "No evidence was published."
      : lines.map((line) => line.text).join("; ");
  }
</script>

<script lang="ts">
  let { value }: { value: unknown } = $props();

  const lines = $derived(evidenceLines(value));
  const dataValue = $derived(JSON.stringify(value === undefined ? null : value));
</script>

{#if lines.length === 0}
  <p class="muted small" data-field="evidence" data-value={dataValue}>
    No evidence values were published for this decision.
  </p>
{:else}
  <ul class="evidence" data-field="evidence" data-value={dataValue}>
    {#each lines as line, index (index)}
      <li
        data-field={`evidence.${index}`}
        data-value={JSON.stringify(line.raw === undefined ? null : line.raw)}
      >
        {line.text}
      </li>
    {/each}
  </ul>
{/if}

<style>
  .evidence {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    padding-left: var(--space-4);
  }

  li {
    overflow-wrap: anywhere;
  }
</style>
