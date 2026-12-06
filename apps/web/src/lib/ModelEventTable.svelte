<script lang="ts">
  /**
   * The published event rows of one model stage.
   *
   * The table keeps every artifact column reachable through `data-field`, while
   * the visible headers and the event type, subtype, source, and direction are
   * mapped through the generated label table. Filtering, paging, and the
   * timeframe code are presentation over published rows; nothing is recomputed.
   */
  import { directionName, eventName, eventSubtypeWord, eventType, sourceName } from "./chart/labels";
  import { formatDecimal, formatInteger } from "./format";
  import { labelFor } from "./recordView";
  import { timeframeCode } from "./StrategyEvidence.svelte";
  import type { StageEventRow, StageEventView } from "./types";

  const KNOWN_COLUMNS = new Set([
    "timeframe_secs",
    "event_index",
    "event_code",
    "event_type_code",
    "event_subtype_code",
    "source_code",
    "occurred_bar_index",
    "available_bar_index",
    "direction_code",
    "reference_code",
    "primary_value",
    "reference_value",
    "data_completeness",
  ]);

  interface DecoratedRow {
    readonly row: StageEventRow;
    readonly event: string;
    readonly type: string;
    readonly subtype: string;
    readonly source: string;
    readonly direction: string;
  }

  let { events }: { events: StageEventView } = $props();

  let typeFilter = $state("");
  let sourceFilter = $state("");
  let directionFilter = $state("");
  let page = $state(0);
  let pageSize = $state(25);
  let seen = $state<StageEventView | null>(null);

  const decorated = $derived(events.events.map(decorate));
  const typeCodes = $derived(codes(events.events, "event_type_code"));
  const sourceCodes = $derived(codes(events.events, "source_code"));
  const directionCodes = $derived(codes(events.events, "direction_code"));
  const extraColumns = $derived(
    events.columns.filter((column) => !KNOWN_COLUMNS.has(column)),
  );
  const filtered = $derived(
    decorated.filter((item) => {
      if (typeFilter !== "" && item.row.event_type_code !== typeFilter) return false;
      if (sourceFilter !== "" && item.row.source_code !== sourceFilter) return false;
      if (directionFilter !== "" && item.row.direction_code !== directionFilter) return false;
      return true;
    }),
  );
  const pageCount = $derived(Math.max(1, Math.ceil(filtered.length / pageSize)));
  const currentPage = $derived(Math.min(page, pageCount - 1));
  const visible = $derived(
    filtered.slice(currentPage * pageSize, currentPage * pageSize + pageSize),
  );
  const firstShown = $derived(filtered.length === 0 ? 0 : currentPage * pageSize + 1);
  const lastShown = $derived(Math.min(filtered.length, (currentPage + 1) * pageSize));

  $effect(() => {
    if (events === seen) return;
    seen = events;
    page = 0;
  });

  function number(value: string | undefined): number | null {
    if (value === undefined || value.trim() === "") return null;
    const parsed = Number(value);
    return Number.isFinite(parsed) ? parsed : null;
  }

  function decorate(row: StageEventRow): DecoratedRow {
    const type = number(row.event_type_code);
    const subtype = number(row.event_subtype_code);
    const code = number(row.event_code);
    const source = number(row.source_code);
    const direction = number(row.direction_code);
    return {
      row,
      event: code === null ? "unknown" : eventName(code),
      type: type === null ? "unknown" : eventType(type),
      subtype:
        type === null || subtype === null ? "unknown" : eventSubtypeWord(type, subtype),
      source: source === null ? "unknown" : sourceName(source),
      direction: direction === null ? "unknown" : directionName(direction),
    };
  }

  function codes(rows: readonly StageEventRow[], field: string): number[] {
    const found = new Set<number>();
    for (const row of rows) {
      const value = number(row[field]);
      if (value !== null) found.add(value);
    }
    return [...found].sort((left, right) => left - right);
  }

  function resetPage(): void {
    page = 0;
  }

  function timeframeText(row: StageEventRow): string {
    const seconds = number(row.timeframe_secs);
    return seconds === null ? "—" : timeframeCode(seconds);
  }

  function integerText(value: string | undefined): string {
    return value === undefined || value.trim() === "" ? "—" : formatInteger(value);
  }

  function decimalText(value: string | undefined): string {
    return value === undefined || value.trim() === "" ? "—" : formatDecimal(value);
  }

  function rawText(value: string | undefined): string {
    return value === undefined || value === "" ? "—" : value;
  }

  function pageSizeChanged(value: string): void {
    pageSize = Number(value);
    page = 0;
  }
</script>

<section class="stack tight">
  <div class="row filters" aria-label="Event filters">
    <label>
      <span class="muted small">Event type</span>
      <select bind:value={typeFilter} onchange={resetPage} aria-label="Event type">
        <option value="">all</option>
        {#each typeCodes as code (code)}
          <option value={String(code)}>{eventType(code)}</option>
        {/each}
      </select>
    </label>
    <label>
      <span class="muted small">Source</span>
      <select bind:value={sourceFilter} onchange={resetPage} aria-label="Event source">
        <option value="">all</option>
        {#each sourceCodes as code (code)}
          <option value={String(code)}>{sourceName(code)}</option>
        {/each}
      </select>
    </label>
    <label>
      <span class="muted small">Direction</span>
      <select bind:value={directionFilter} onchange={resetPage} aria-label="Event direction">
        <option value="">all</option>
        {#each directionCodes as code (code)}
          <option value={String(code)}>{directionName(code)}</option>
        {/each}
      </select>
    </label>
    <label>
      <span class="muted small">Rows per page</span>
      <select
        value={String(pageSize)}
        onchange={(eventItem) => pageSizeChanged(eventItem.currentTarget.value)}
        aria-label="Event rows per page"
      >
        <option value="10">10</option>
        <option value="25">25</option>
        <option value="50">50</option>
        <option value="100">100</option>
      </select>
    </label>
  </div>

  <p class="muted small" data-testid="stage-event-count">
    {filtered.length} of {events.events.length} event(s) shown
    {#if filtered.length > 0}
      (rows {firstShown}–{lastShown})
    {/if}.
  </p>

  <div class="table-scroll">
    <table data-testid="stage-event-table">
      <thead>
        <tr>
          <th scope="col">Timeframe</th>
          <th scope="col" class="num">#</th>
          <th scope="col">Event</th>
          <th scope="col">Type</th>
          <th scope="col">Subtype</th>
          <th scope="col">Source</th>
          <th scope="col">Direction</th>
          <th scope="col" class="num">Occurred bar</th>
          <th scope="col" class="num">Available bar</th>
          <th scope="col" class="num">Code</th>
          <th scope="col" class="num">Reference</th>
          <th scope="col" class="num">Primary value</th>
          <th scope="col" class="num">Reference value</th>
          <th scope="col" class="num">Completeness</th>
          {#each extraColumns as column (column)}
            <th scope="col">{labelFor(column)}</th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#if visible.length === 0}
          <tr>
            <td colspan={14 + extraColumns.length}>
              <p class="muted small">No events match these filters at {events.timeframe}.</p>
            </td>
          </tr>
        {:else}
          {#each visible as item, index (index)}
            <tr>
              <td
                class="mono"
                data-field="timeframe_secs"
                data-value={JSON.stringify(item.row.timeframe_secs ?? null)}
              >
                {timeframeText(item.row)}
              </td>
              <td
                class="num"
                data-field="event_index"
                data-value={JSON.stringify(item.row.event_index ?? null)}
              >
                {rawText(item.row.event_index)}
              </td>
              <td data-field="event_name" data-value={JSON.stringify(item.row.event_code ?? null)}>
                {item.event}
              </td>
              <td
                data-field="event_type_code"
                data-value={JSON.stringify(item.row.event_type_code ?? null)}
              >
                {item.type}
              </td>
              <td
                data-field="event_subtype_code"
                data-value={JSON.stringify(item.row.event_subtype_code ?? null)}
              >
                {item.subtype}
              </td>
              <td
                data-field="source_code"
                data-value={JSON.stringify(item.row.source_code ?? null)}
              >
                {item.source}
              </td>
              <td
                data-field="direction_code"
                data-value={JSON.stringify(item.row.direction_code ?? null)}
              >
                {item.direction}
              </td>
              <td
                class="num"
                data-field="occurred_bar_index"
                data-value={JSON.stringify(item.row.occurred_bar_index ?? null)}
              >
                {integerText(item.row.occurred_bar_index)}
              </td>
              <td
                class="num"
                data-field="available_bar_index"
                data-value={JSON.stringify(item.row.available_bar_index ?? null)}
              >
                {integerText(item.row.available_bar_index)}
              </td>
              <td
                class="num"
                data-field="event_code"
                data-value={JSON.stringify(item.row.event_code ?? null)}
              >
                {rawText(item.row.event_code)}
              </td>
              <td
                class="num"
                data-field="reference_code"
                data-value={JSON.stringify(item.row.reference_code ?? null)}
              >
                {rawText(item.row.reference_code)}
              </td>
              <td
                class="num"
                data-field="primary_value"
                data-value={JSON.stringify(item.row.primary_value ?? null)}
              >
                {decimalText(item.row.primary_value)}
              </td>
              <td
                class="num"
                data-field="reference_value"
                data-value={JSON.stringify(item.row.reference_value ?? null)}
              >
                {decimalText(item.row.reference_value)}
              </td>
              <td
                class="num"
                data-field="data_completeness"
                data-value={JSON.stringify(item.row.data_completeness ?? null)}
              >
                {decimalText(item.row.data_completeness)}
              </td>
              {#each extraColumns as column (column)}
                <td
                  class="mono"
                  data-field={column}
                  data-value={JSON.stringify(item.row[column] ?? null)}
                >
                  {rawText(item.row[column])}
                </td>
              {/each}
            </tr>
          {/each}
        {/if}
      </tbody>
    </table>
  </div>

  <div class="row pager">
    <button
      type="button"
      onclick={() => (page = Math.max(0, currentPage - 1))}
      disabled={currentPage === 0}
    >
      Previous
    </button>
    <span class="muted small">Page {currentPage + 1} of {pageCount}</span>
    <button
      type="button"
      onclick={() => (page = Math.min(pageCount - 1, currentPage + 1))}
      disabled={currentPage >= pageCount - 1}
    >
      Next
    </button>
  </div>
</section>

<style>
  .filters {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  label {
    display: flex;
    align-items: center;
    gap: var(--space-1);
  }

  select {
    width: auto;
  }

  .pager {
    justify-content: flex-end;
  }
</style>
