<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import { datasets, load as loadDatasets } from "./datasets.svelte";
  import {
    formatEpochSeconds,
    formatInteger,
    formatPercent,
    formatTimestamp,
  } from "./format";
  import { VIEWS } from "./generated/contract";
  import InspectEventsTable from "./InspectEventsTable.svelte";
  import {
    inspectCandles,
    inspectCoverage,
    inspectEvents,
    inspectTimeframes,
  } from "./inspect";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { route } from "./router.svelte";
  import type {
    DatasetSummary,
    CoverageReport,
    InspectEvents,
    TimeframeInspection,
  } from "./types";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import StatTile from "./StatTile.svelte";
  import { shortId } from "./runs";

  type Mode = "candles" | "timeframes" | "coverage" | "events";

  function isMode(value: string | null): value is Mode {
    return (
      value === "candles" ||
      value === "timeframes" ||
      value === "coverage" ||
      value === "events"
    );
  }

  const initialMode = route().query.get("mode");
  const data = $derived(datasets());
  const active = $derived(profiles().active);
  let dataVersion = $state("");
  let mode = $state<Mode>(isMode(initialMode) ? initialMode : "candles");
  let seenModeQuery = route().query.get("mode");
  let autoRunKey = "";
  let timeframe = $state("5m");
  let loading = $state(false);
  let error = $state<string | null>(null);
  let candles = $state<DatasetSummary | null>(null);
  let ladder = $state<TimeframeInspection | null>(null);
  let ladderLoading = $state(false);
  let ladderError = $state<string | null>(null);
  let ladderFor = $state<string | null>(null);
  let events = $state<InspectEvents | null>(null);
  let coverage = $state<CoverageReport | null>(null);
  let scope = $state<string | null>(null);
  let seenRevision = $state(scopeRevision());
  let seenDataVersion = $state("");
  let readGeneration = 0;
  let ladderGeneration = 0;

  const timeframes = $derived(ladder?.timeframes.map((frame) => frame.timeframe) ?? []);
  const firstBar = $derived(coverage?.first_bar ?? 0);
  const lastBar = $derived(coverage?.last_bar ?? 0);

  onMount(() => {
    void loadDatasets();
  });

  $effect(() => {
    if (!data.items.some((item) => item.data_version === dataVersion)) {
      dataVersion = data.items[0]?.data_version ?? "";
    }
  });

  // A new dataset invalidates every result read for the previous one. The
  // ladder is also re-read because the timeframe picker only offers published
  // frames, never a typed identifier.
  $effect(() => {
    if (dataVersion === seenDataVersion) {
      return;
    }
    seenDataVersion = dataVersion;
    readGeneration += 1;
    candles = null;
    events = null;
    coverage = null;
    error = null;
    loading = false;
    if (ladderFor !== dataVersion) {
      ladder = null;
      ladderFor = null;
    }
    if (dataVersion !== "") {
      void loadLadder(dataVersion);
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
    ladderGeneration += 1;
    if (profileChanged) {
      dataVersion = "";
    }
    candles = null;
    ladder = null;
    ladderFor = null;
    ladderLoading = false;
    ladderError = null;
    events = null;
    coverage = null;
    loading = false;
    error = null;
    autoRunKey = "";
  });

  // A command binding or Help intention can open a specific inspection mode.
  // Only a query change switches the mode; a manual mode click remains local.
  $effect(() => {
    const requested = route().query.get("mode");
    if (requested === seenModeQuery) {
      return;
    }
    seenModeQuery = requested;
    if (isMode(requested)) {
      selectMode(requested);
    }
  });

  // Auto-run a mode opened through the URL once the dataset list resolves, so
  // the bound result control appears instead of an empty prompt.
  $effect(() => {
    const requested = route().query.get("mode");
    if (!isMode(requested) || dataVersion === "") {
      return;
    }
    const key = `${dataVersion}:${requested}`;
    if (autoRunKey === key) {
      return;
    }
    autoRunKey = key;
    void run(requested);
  });

  async function loadLadder(version: string): Promise<void> {
    const at = ++ladderGeneration;
    ladderLoading = true;
    ladderError = null;
    try {
      const next = await inspectTimeframes(version);
      if (at !== ladderGeneration) {
        return;
      }
      ladder = next;
      ladderFor = version;
      const frames = next.timeframes.map((frame) => frame.timeframe);
      if (!frames.includes(timeframe)) {
        timeframe = frames.includes("5m") ? "5m" : (frames[0] ?? "");
      }
    } catch (failure) {
      if (at !== ladderGeneration) {
        return;
      }
      ladderError = errorText(failure);
    } finally {
      if (at === ladderGeneration) {
        ladderLoading = false;
      }
    }
  }

  function selectMode(next: Mode): void {
    mode = next;
    if (next === "events" && dataVersion !== "" && ladderFor !== dataVersion && !ladderLoading) {
      void loadLadder(dataVersion);
    }
  }

  async function run(nextMode: Mode = mode): Promise<void> {
    mode = nextMode;
    const at = ++readGeneration;
    loading = true;
    error = null;
    candles = null;
    events = null;
    coverage = null;
    try {
      if (nextMode === "candles") {
        const next = await inspectCandles(dataVersion);
        if (at === readGeneration) candles = next;
      } else if (nextMode === "timeframes") {
        const next = await inspectTimeframes(dataVersion);
        if (at === readGeneration) {
          ladder = next;
          ladderFor = dataVersion;
        }
      } else if (nextMode === "coverage") {
        const next = await inspectCoverage(dataVersion);
        if (at === readGeneration) coverage = next;
      } else {
        if (timeframe === "") {
          error = "The published ladder names no timeframe to inspect.";
          return;
        }
        const next = await inspectEvents(dataVersion, timeframe);
        if (at === readGeneration) events = next;
      }
    } catch (failure) {
      if (at === readGeneration) error = errorText(failure);
    } finally {
      if (at === readGeneration) loading = false;
    }
  }

  function coverageShare(value: number | null): string {
    return value === null ? "—" : formatPercent(value);
  }

  function overlapText(from: string | null, to: string | null): string {
    if (from === null) {
      return "—";
    }
    return `${formatTimestamp(from)}..${to === null ? "—" : formatTimestamp(to)}`;
  }

  function windowText(from: string, to: string): string {
    return `${from}..${to}`;
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Inspect</h2>
    <PanelGuide panel="inspect" />
    <span class="badge">read-only</span>
  </div>
  <p class="muted small">
    Inspect reads the stored bytes and the published event records. It never
    starts a run and never changes a dataset.
  </p>

  <div class="inspect-modes" role="group" aria-label="Inspect modes" data-testid="inspect-modes">
    {#each [["candles", "Candles"], ["timeframes", "Timeframes"], ["coverage", "Coverage"], ["events", "Events"]] as [id, label] (id)}
      <button
        type="button"
        class:active={mode === id}
        aria-pressed={mode === id}
        data-testid={`inspect-mode-${id}`}
        onclick={() => selectMode(id as Mode)}
      >
        {label}
      </button>
    {/each}
  </div>

  <form
    class="controls"
    onsubmit={(event) => {
      event.preventDefault();
      void run();
    }}
  >
    <label>
      <span class="muted small">Data version</span>
      <select
        value={dataVersion}
        aria-label="Data version"
        data-field="data_version"
        data-value={JSON.stringify(dataVersion)}
        disabled={data.items.length === 0}
        onchange={(event) => (dataVersion = event.currentTarget.value)}
      >
        {#if data.items.length === 0}
          <option value="">No datasets — upload one</option>
        {/if}
        {#each data.items as item (item.data_version)}
          <option value={item.data_version}>
            {item.name} · {formatInteger(item.candles)} candles · {shortId(item.data_version)}
          </option>
        {/each}
      </select>
    </label>
    <label>
      <span class="muted small">Inspection</span>
      <select
        value={mode}
        aria-label="Inspection"
        data-field="mode"
        data-value={JSON.stringify(mode)}
        onchange={(event) => selectMode(event.currentTarget.value as Mode)}
      >
        <option value="candles">Candles</option>
        <option value="timeframes">Timeframes</option>
        <option value="coverage">Coverage</option>
        <option value="events">Events</option>
      </select>
    </label>
    {#if mode === "events"}
      <label>
        <span class="muted small">Timeframe</span>
        <select
          bind:value={timeframe}
          aria-label="Timeframe"
          data-field="timeframe"
          data-value={JSON.stringify(timeframe)}
        >
          {#if timeframe !== "" && !timeframes.includes(timeframe)}
            <option value={timeframe}>
              {ladderLoading ? `${timeframe} (loading ladder…)` : `${timeframe} (not published)`}
            </option>
          {/if}
          {#each timeframes as frame (frame)}
            <option value={frame}>{frame}</option>
          {/each}
          {#if timeframes.length === 0 && timeframe === ""}
            <option value="">No published timeframe</option>
          {/if}
        </select>
        {#if ladderLoading}
          <small class="muted small">Reading the published ladder…</small>
        {:else if ladderError}
          <small class="muted small" role="status">
            The ladder is unavailable: {ladderError}
          </small>
        {:else if timeframes.length > 0}
          <small class="muted small">
            {timeframes.length} published timeframe{timeframes.length === 1 ? "" : "s"}.
          </small>
        {/if}
      </label>
    {/if}
    <button type="submit" disabled={loading || dataVersion === "" || (mode === "events" && timeframe === "")}>
      {loading ? "Inspecting…" : "Inspect"}
    </button>
  </form>

  {#if data.items.length === 0}
    <div class="notice">Upload a dataset before inspecting.</div>
  {/if}
  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {/if}

  {#if mode === "candles" && candles}
    <h3>Candles</h3>
    <div class="stack tight" data-testid="inspect-candles">
      <div class="grid three">
        <StatTile label="Candles" value={formatInteger(candles.candles)} />
        <StatTile label="First bar (UTC)" value={formatEpochSeconds(candles.first_bar)} />
        <StatTile label="Last bar (UTC)" value={formatEpochSeconds(candles.last_bar)} />
        <StatTile label="Stored bytes" value={formatInteger(candles.bytes)} />
      </div>
      <RecordDetail
        view={VIEWS.DatasetSummary}
        value={candles}
        formatters={{ first_bar: formatEpochSeconds, last_bar: formatEpochSeconds }}
      />
      <p class="muted small" data-testid="inspect-candle-preview-note">
        Candle preview is not available: the candle inspection publishes the
        count, the first and last bar, and the stored bytes, not OHLCV rows.
      </p>
      <RawJson value={candles} label="Raw candle inspection" />
    </div>
  {:else if mode === "coverage"}
    <h3>Coverage</h3>
    <div class="stack tight" data-testid="inspect-coverage">
      {#if coverage}
        {#if coverage.holdout_covered}
          <div class="notice warn" role="status" data-testid="inspect-coverage-holdout">
            The dataset overlaps the portfolio holdout (2025). Confirm a one-shot
            holdout before a portfolio run.
          </div>
        {/if}
        <div class="grid three">
          <StatTile label="First bar (UTC)" value={formatEpochSeconds(firstBar)} />
          <StatTile label="Last bar (UTC)" value={formatEpochSeconds(lastBar)} />
          <StatTile label="Timeframes" value={formatInteger(coverage.timeframes.length)} />
        </div>
        <div class="table-scroll">
          <table>
            <thead><tr><th>Timeframe</th><th class="num">Bars</th><th class="num">Partial</th><th class="num">Gaps</th><th class="num">Missing</th><th class="num">Coverage</th></tr></thead>
            <tbody>
              {#each coverage.timeframes as frame (frame.timeframe)}
                <tr>
                  <td>{frame.timeframe}</td>
                  <td class="num">{formatInteger(frame.bars)}</td>
                  <td class="num">{formatInteger(frame.partial_buckets)}</td>
                  <td class="num">{formatInteger(frame.gaps)}</td>
                  <td class="num">{formatInteger(frame.missing)}</td>
                  <td class="num">{coverageShare(frame.coverage_share)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
        <h4>Partitions</h4>
        <div class="table-scroll">
          <table data-testid="inspect-partitions">
            <thead><tr><th>Partition</th><th>Instruments</th><th>Window</th><th>Overlap</th><th class="num">Days</th><th>Covered</th></tr></thead>
            <tbody>
              {#each coverage.partitions as row (row.partition)}
                <tr>
                  <td>{row.partition}</td>
                  <td class="mono" data-field="instruments">{row.instruments.length === 0 ? "—" : row.instruments.join(", ")}</td>
                  <td class="mono">{windowText(row.from, row.to)}</td>
                  <td class="mono">{overlapText(row.overlap_from, row.overlap_to)}</td>
                  <td class="num">{formatInteger(row.overlap_days)}</td>
                  <td><span class="badge {row.covered ? "ok" : ""}">{row.covered ? "covered" : "outside"}</span></td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
        <RawJson value={coverage} label="Raw coverage report" testId="inspect-coverage-raw" />
      {:else}
        <p class="muted small">
          Choose a dataset and run Coverage to read its timeframes and partitions.
        </p>
      {/if}
    </div>
  {:else if mode === "timeframes" && ladder}
    <h3>Timeframe ladder</h3>
    <div class="stack tight" data-testid="inspect-timeframes">
      <RecordDetail
        view={VIEWS.TimeframeInspection}
        value={ladder}
        formatters={{ first_bar: formatEpochSeconds, last_bar: formatEpochSeconds }}
      />
      <p class="muted small">
        The ladder is built by the data service from the stored one-minute bars.
      </p>
      <RawJson value={ladder} label="Raw timeframe ladder" />
    </div>
  {:else if mode === "events" && events}
    <h3>Events — {events.timeframe}</h3>
    {#if events.events.length === 0}
      <div class="notice">No events were published for this timeframe.</div>
    {:else}
      <div class="stack tight" data-testid="inspect-events">
        {#key `${events.data_version}:${events.timeframe}`}
          <InspectEventsTable {events} />
        {/key}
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

  .inspect-modes {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .inspect-modes button.active {
    border-color: var(--accent);
    background: var(--surface-raised);
  }

  label {
    display: grid;
    gap: 0.25rem;
    min-width: 12rem;
  }
</style>
