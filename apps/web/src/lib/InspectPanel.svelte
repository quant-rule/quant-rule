<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import {
    directionName,
    eventName,
    eventSubtypeWord,
    eventType,
    sourceName,
  } from "./chart/labels";
  import { datasets, load as loadDatasets } from "./datasets.svelte";
  import { VIEWS } from "./generated/contract";
  import { inspectCandles, inspectCoverage, inspectEvents, inspectTimeframes } from "./inspect";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import type {
    DatasetSummary,
    CoverageReport,
    InspectEvent,
    InspectEvents,
    TimeframeInspection,
  } from "./types";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";

  type Mode = "candles" | "timeframes" | "coverage" | "events";

  const data = $derived(datasets());
  const active = $derived(profiles().active);
  let dataVersion = $state("");
  let mode = $state<Mode>("candles");
  let timeframe = $state("5m");
  let loading = $state(false);
  let error = $state<string | null>(null);
  let candles = $state<DatasetSummary | null>(null);
  let ladder = $state<TimeframeInspection | null>(null);
  let events = $state<InspectEvents | null>(null);
  let coverage = $state<CoverageReport | null>(null);
  let scope = $state<string | null>(null);
  let seenRevision = $state(scopeRevision());
  let readGeneration = 0;

  onMount(() => {
    void loadDatasets();
  });

  $effect(() => {
    if (!data.items.some((item) => item.data_version === dataVersion)) {
      dataVersion = data.items[0]?.data_version ?? "";
    }
  });

  // Inspection reads a profile-scoped dataset; a profile switch or a lost
  // gateway drops the previous result instead of presenting it under the new
  // scope, and an older response may not overwrite the newer one.
  $effect(() => {
    const profile = active;
    const revision = scopeRevision();
    if (profile === scope && revision === seenRevision) {
      return;
    }
    const profileChanged = profile !== scope;
    scope = profile;
    seenRevision = revision;
    readGeneration += 1;
    if (profileChanged) {
      dataVersion = "";
    }
    candles = null;
    ladder = null;
    events = null;
    coverage = null;
    loading = false;
    error = null;
  });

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

  function text(value: number | null | undefined): string {
    return value === null || value === undefined ? "none" : String(value);
  }

  async function run(): Promise<void> {
    const at = ++readGeneration;
    loading = true;
    error = null;
    candles = null;
    ladder = null;
    events = null;
    coverage = null;
    try {
      if (mode === "candles") {
        const next = await inspectCandles(dataVersion);
        if (at === readGeneration) candles = next;
      } else if (mode === "timeframes") {
        const next = await inspectTimeframes(dataVersion);
        if (at === readGeneration) ladder = next;
      } else if (mode === "coverage") {
        const next = await inspectCoverage(dataVersion);
        if (at === readGeneration) coverage = next;
      } else {
        const next = await inspectEvents(dataVersion, timeframe);
        if (at === readGeneration) events = next;
      }
    } catch (failure) {
      if (at === readGeneration) error = errorText(failure);
    } finally {
      if (at === readGeneration) loading = false;
    }
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Inspect</h2>
    <span class="badge">read-only</span>
  </div>
  <p class="muted small">
    Inspect reads the stored bytes and the published event records. It never
    starts a run and never changes a dataset.
  </p>

  <form
    class="controls"
    onsubmit={(event) => {
      event.preventDefault();
      void run();
    }}
  >
    <label>
      <span class="muted small">Data version</span>
      <input
        bind:value={dataVersion}
        placeholder="sha256:…"
        spellcheck="false"
        aria-label="Data version"
        data-field="data_version"
        data-value={JSON.stringify(dataVersion)}
      />
    </label>
    <label>
      <span class="muted small">Inspection</span>
      <select bind:value={mode} aria-label="Inspection" data-field="mode" data-value={JSON.stringify(mode)}>
        <option value="candles">Candles</option>
        <option value="timeframes">Timeframes</option>
        <option value="coverage">Coverage</option>
        <option value="events">Events</option>
      </select>
    </label>
    {#if mode === "events"}
      <label>
        <span class="muted small">Timeframe</span>
        <input bind:value={timeframe} aria-label="Timeframe" data-field="timeframe" data-value={JSON.stringify(timeframe)} />
      </label>
    {/if}
    <button type="submit" disabled={loading || dataVersion === ""}>
      {loading ? "Inspecting…" : "Inspect"}
    </button>
  </form>

  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {/if}

  {#if candles}
    <h3>Candles</h3>
    <div data-testid="inspect-candles">
      <RecordDetail view={VIEWS.DatasetSummary} value={candles} />
      <RawJson value={candles} label="Raw candle inspection" />
    </div>
  {:else if coverage}
    <h3>Coverage</h3>
    <div data-testid="inspect-coverage">
      {#if coverage.holdout_covered}<div class="notice warn" role="status">The dataset overlaps the portfolio holdout (2025). Confirm a one-shot holdout before a portfolio run.</div>{/if}
      {#if coverage.excluded_2023}<div class="notice warn" role="status">The dataset overlaps 2023, which is excluded from every partition.</div>{/if}
      <p class="muted small">First bar {coverage.first_bar} · last bar {coverage.last_bar}</p>
      <table>
        <thead><tr><th>Timeframe</th><th>Bars</th><th>Partial</th><th>Gaps</th><th>Missing</th><th>Coverage</th></tr></thead>
        <tbody>
          {#each coverage.timeframes as frame (frame.timeframe)}
            <tr>
              <td>{frame.timeframe}</td>
              <td class="mono">{frame.bars}</td>
              <td class="mono">{frame.partial_buckets}</td>
              <td class="mono">{frame.gaps}</td>
              <td class="mono">{frame.missing}</td>
              <td class="mono">{frame.coverage_share === null ? "—" : `${(frame.coverage_share * 100).toFixed(2)}%`}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <h4>Partitions</h4>
      <table data-testid="inspect-partitions">
        <thead><tr><th>Partition</th><th>Window</th><th>Overlap</th><th>Days</th><th>Covered</th></tr></thead>
        <tbody>
          {#each coverage.partitions as row (row.partition)}
            <tr>
              <td>{row.partition}</td>
              <td>{row.from}..{row.to}</td>
              <td class="mono">{row.overlap_from === null ? "—" : `${row.overlap_from}..${row.overlap_to}`}</td>
              <td class="mono">{row.overlap_days}</td>
              <td><span class="badge {row.covered ? "ok" : ""}">{row.covered ? "covered" : "outside"}</span></td>
            </tr>
          {/each}
        </tbody>
      </table>
      <RawJson value={coverage} label="Raw coverage report" testId="inspect-coverage-raw" />
    </div>
  {:else if ladder}
    <h3>Timeframes</h3>
    <div data-testid="inspect-timeframes">
      <RecordDetail view={VIEWS.TimeframeInspection} value={ladder} />
      <RawJson value={ladder} label="Raw timeframe ladder" />
    </div>
  {:else if events}
    <h3>Events — {events.timeframe}</h3>
    {#if events.events.length === 0}
      <div class="notice">No events were published for this timeframe.</div>
    {:else}
      <div data-testid="inspect-events">
        <table data-testid="inspect-event-table">
          <thead>
            <tr>
              <th>Event</th>
              <th>Type</th>
              <th>Subtype</th>
              <th>Source</th>
              <th>Direction</th>
              <th>Occurred</th>
              <th>Available</th>
              <th>Reference</th>
              <th>Primary value</th>
              <th>Reference value</th>
            </tr>
          </thead>
          <tbody>
            {#each events.events as event, index (index)}
              <tr>
                <td
                  class="mono"
                  data-field={`events[${index}].event_code`}
                  data-value={eventCode(event)}
                >
                  {eventName(eventCode(event))}
                </td>
                <td data-field={`events[${index}].event_type`} data-value={eventKind(event)}>
                  {eventType(eventKind(event))}
                </td>
                <td
                  data-field={`events[${index}].event_subtype`}
                  data-value={eventSubtypeCode(event)}
                >
                  {eventSubtypeWord(eventKind(event), eventSubtypeCode(event))}
                </td>
                <td data-field={`events[${index}].source`} data-value={eventSource(event)}>
                  {sourceName(eventSource(event))}
                </td>
                <td
                  data-field={`events[${index}].direction`}
                  data-value={eventDirection(event)}
                >
                  {directionName(eventDirection(event))}
                </td>
                <td class="mono" data-field={`events[${index}].occurred_bar`} data-value={bar(event)}>
                  {text(bar(event))}
                </td>
                <td
                  class="mono"
                  data-field={`events[${index}].available_bar`}
                  data-value={event.available_bar}
                >
                  {text(event.available_bar)}
                </td>
                <td
                  class="mono"
                  data-field={`events[${index}].reference_code`}
                  data-value={event.reference_code ?? null}
                >
                  {text(event.reference_code)}
                </td>
                <td
                  class="mono"
                  data-field={`events[${index}].primary_value`}
                  data-value={event.primary_value ?? null}
                >
                  {text(event.primary_value)}
                </td>
                <td
                  class="mono"
                  data-field={`events[${index}].reference_value`}
                  data-value={event.reference_value ?? null}
                >
                  {text(event.reference_value)}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
        <RawJson value={events} label="Raw event batch" />
      </div>
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .controls {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 0.6rem;
  }

  label {
    display: grid;
    gap: 0.25rem;
    min-width: 12rem;
  }

  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; padding: 0.35rem 0.5rem; border-bottom: 1px solid var(--line); vertical-align: top; }
  th { color: var(--muted); font-weight: 500; white-space: nowrap; }

  input,
  select {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.4rem 0.55rem;
  }
</style>
