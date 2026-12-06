<script lang="ts">
  /**
   * The published event batch as a filterable, paged table.
   *
   * The filters only choose among records the gateway already returned. The
   * client maps numeric codes to words through the generated label table and
   * formats the published numbers; it never derives an event or a value.
   */
  import {
    directionName,
    eventName,
    eventSubtypeWord,
    eventType,
    sourceName,
  } from "./chart/labels";
  import { formatDecimal, formatInteger } from "./format";
  import { clampOffset, pageRows } from "./tableState";
  import type { InspectEvent, InspectEvents } from "./types";

  let { events }: { events: InspectEvents } = $props();

  interface IndexedEvent {
    readonly event: InspectEvent;
    readonly index: number;
  }

  const PAGE_SIZE = 50;
  let typeFilter = $state("all");
  let sourceFilter = $state("all");
  let directionFilter = $state("all");
  let offset = $state(0);

  function eventCode(event: InspectEvent): number {
    return event.event_code ?? event.type ?? -1;
  }

  function eventKind(event: InspectEvent): number {
    return event.event_type ?? event.type ?? -1;
  }

  function eventSource(event: InspectEvent): number {
    return event.source ?? -1;
  }

  function eventSubtypeCode(event: InspectEvent): number {
    return event.event_subtype ?? -1;
  }

  function eventDirection(event: InspectEvent): number {
    return event.direction ?? 0;
  }

  function bar(event: InspectEvent): number | null {
    return event.occurred_bar ?? event.bar ?? null;
  }

  function distinct(values: readonly number[]): number[] {
    return [...new Set(values)].sort((left, right) => left - right);
  }

  function matches(event: InspectEvent): boolean {
    if (typeFilter !== "all" && String(eventKind(event)) !== typeFilter) {
      return false;
    }
    if (sourceFilter !== "all" && String(eventSource(event)) !== sourceFilter) {
      return false;
    }
    return directionFilter === "all" || String(eventDirection(event)) === directionFilter;
  }

  function setType(value: string): void {
    typeFilter = value;
    offset = 0;
  }

  function setSource(value: string): void {
    sourceFilter = value;
    offset = 0;
  }

  function setDirection(value: string): void {
    directionFilter = value;
    offset = 0;
  }

  function clearFilters(): void {
    typeFilter = "all";
    sourceFilter = "all";
    directionFilter = "all";
    offset = 0;
  }

  function setPage(next: number): void {
    offset = Math.max(next, 0);
  }

  function numberText(value: number | null | undefined): string {
    return value === null || value === undefined ? "—" : formatDecimal(value);
  }

  function barText(value: number | null): string {
    return value === null ? "—" : formatInteger(value);
  }

  const typeValues = $derived(distinct(events.events.map(eventKind)));
  const sourceValues = $derived(distinct(events.events.map(eventSource)));
  const directionValues = $derived(distinct(events.events.map(eventDirection)));
  const indexed = $derived<IndexedEvent[]>(
    events.events.map((event, index) => ({ event, index })),
  );
  const filtered = $derived(indexed.filter((item) => matches(item.event)));
  const safeOffset = $derived(clampOffset(offset, filtered.length, PAGE_SIZE));
  const page = $derived(pageRows(filtered, safeOffset, PAGE_SIZE));
  const pageCount = $derived(
    filtered.length === 0 ? 0 : Math.floor((filtered.length - 1) / PAGE_SIZE) + 1,
  );
</script>

<div class="event-view">
  <div class="row filters" data-testid="inspect-event-filters">
    <label>
      <span class="muted small">Type</span>
      <select
        value={typeFilter}
        aria-label="Type"
        data-field="event_type_filter"
        data-value={JSON.stringify(typeFilter)}
        onchange={(event) => setType(event.currentTarget.value)}
      >
        <option value="all">All types</option>
        {#each typeValues as code (code)}
          <option value={String(code)}>{eventType(code)}</option>
        {/each}
      </select>
    </label>
    <label>
      <span class="muted small">Source</span>
      <select
        value={sourceFilter}
        aria-label="Source"
        data-field="event_source_filter"
        data-value={JSON.stringify(sourceFilter)}
        onchange={(event) => setSource(event.currentTarget.value)}
      >
        <option value="all">All sources</option>
        {#each sourceValues as code (code)}
          <option value={String(code)}>{sourceName(code)}</option>
        {/each}
      </select>
    </label>
    <label>
      <span class="muted small">Direction</span>
      <select
        value={directionFilter}
        aria-label="Direction"
        data-field="event_direction_filter"
        data-value={JSON.stringify(directionFilter)}
        onchange={(event) => setDirection(event.currentTarget.value)}
      >
        <option value="all">All directions</option>
        {#each directionValues as code (code)}
          <option value={String(code)}>{directionName(code)}</option>
        {/each}
      </select>
    </label>
    <span class="badge">{filtered.length} of {events.events.length} events</span>
    <button
      type="button"
      class="ghost"
      disabled={typeFilter === "all" && sourceFilter === "all" && directionFilter === "all"}
      onclick={clearFilters}
    >Clear filters</button>
  </div>

  {#if filtered.length === 0}
    <div class="notice" role="status">
      No events match these filters.
      <button type="button" class="link" onclick={clearFilters}>Clear filters</button>
    </div>
  {:else}
    <div class="table-scroll">
      <table data-testid="inspect-event-table">
        <thead>
          <tr>
            <th>Event</th>
            <th>Type</th>
            <th>Subtype</th>
            <th>Source</th>
            <th>Direction</th>
            <th class="num">Occurred bar</th>
            <th class="num">Available bar</th>
            <th class="num">Reference</th>
            <th class="num">Primary value</th>
            <th class="num">Reference value</th>
          </tr>
        </thead>
        <tbody>
          {#each page as item (item.index)}
            {@const event = item.event}
            <tr>
              <td
                class="mono"
                data-field={`events[${item.index}].event_code`}
                data-value={eventCode(event)}
              >
                {eventName(eventCode(event))}
              </td>
              <td data-field={`events[${item.index}].event_type`} data-value={eventKind(event)}>
                {eventType(eventKind(event))}
              </td>
              <td
                data-field={`events[${item.index}].event_subtype`}
                data-value={eventSubtypeCode(event)}
              >
                {eventSubtypeWord(eventKind(event), eventSubtypeCode(event))}
              </td>
              <td data-field={`events[${item.index}].source`} data-value={eventSource(event)}>
                {sourceName(eventSource(event))}
              </td>
              <td
                data-field={`events[${item.index}].direction`}
                data-value={eventDirection(event)}
              >
                {directionName(eventDirection(event))}
              </td>
              <td
                class="num"
                data-field={`events[${item.index}].occurred_bar`}
                data-value={bar(event)}
              >
                {barText(bar(event))}
              </td>
              <td
                class="num"
                data-field={`events[${item.index}].available_bar`}
                data-value={event.available_bar}
              >
                {barText(event.available_bar ?? null)}
              </td>
              <td
                class="num"
                data-field={`events[${item.index}].reference_code`}
                data-value={event.reference_code ?? null}
              >
                {barText(event.reference_code ?? null)}
              </td>
              <td
                class="num"
                data-field={`events[${item.index}].primary_value`}
                data-value={event.primary_value ?? null}
              >
                {numberText(event.primary_value)}
              </td>
              <td
                class="num"
                data-field={`events[${item.index}].reference_value`}
                data-value={event.reference_value ?? null}
              >
                {numberText(event.reference_value)}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>

    <div class="row pager" data-testid="inspect-events-pager">
      <button
        type="button"
        disabled={safeOffset === 0}
        onclick={() => setPage(safeOffset - PAGE_SIZE)}
      >Previous</button>
      <span class="muted small">
        Page {pageCount === 0 ? 0 : Math.floor(safeOffset / PAGE_SIZE) + 1} of {pageCount}
        · rows {safeOffset + 1}–{safeOffset + page.length}
      </span>
      <button
        type="button"
        disabled={safeOffset + PAGE_SIZE >= filtered.length}
        onclick={() => setPage(safeOffset + PAGE_SIZE)}
      >Next</button>
    </div>
  {/if}
</div>

<style>
  .event-view {
    display: grid;
    gap: var(--space-3);
  }

  .filters {
    align-items: end;
  }

  .filters label {
    display: grid;
    gap: var(--space-1);
    min-width: 10rem;
  }

  .pager {
    align-items: center;
  }
</style>
