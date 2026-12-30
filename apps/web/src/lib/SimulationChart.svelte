<script lang="ts">
  import { errorText } from "./api";
  import type { ActionRecord } from "./actions";
  import {
    markClassForKey,
    MARK_CLASSES,
  } from "./chart/markClasses";
  import { barAtPointer, DEFAULT_LAYOUT, viewBoxX } from "./chart/scale";
  import { buildChartScene } from "./chart/scene";
  import { downloadSvg, svgFilename, type SvgExportMeta } from "./chart/export";
  import type {
    ChartFocus,
    ChartMark,
    ChartSeries,
  } from "./chart/types";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import { saveDownload } from "./download";
  import { formatDecimal, formatTimestamp } from "./format";
  import { jsonValue } from "./recordView";
  import { requireCommand } from "./screens";
  import { fetchChartSvg } from "./simulation";
  import SimulationCandleTable from "./SimulationCandleTable.svelte";
  import SimulationChartLegend from "./SimulationChartLegend.svelte";
  import SimulationChartSurface from "./SimulationChartSurface.svelte";
  import SimulationSeriesFields from "./SimulationSeriesFields.svelte";
  import SimulationChartWindowControls from "./SimulationChartWindowControls.svelte";
  import SimulationMarkForm from "./SimulationMarkForm.svelte";
  import {
    chartKeyBar,
    isTypingTarget,
    markableWindowBar,
    sliceIndexForWindowBar,
  } from "./chart/interaction";
  import { createSimulationMarkSession } from "./chart/marksSession.svelte";

  interface Props {
    series: ChartSeries;
    simulationId: string;
    /** The run record, so mark and unmark are gated by the server's list. */
    record?: ActionRecord | null;
    /** The parent owns the list; acknowledged marks are appended in place. */
    marks?: ChartMark[];
    /** The list changed; the parent writes it back to its own state. */
    onMarksChanged?: (marks: ChartMark[]) => void;
    /** The server accepted a mark change; the parent may re-read the run. */
    onMarkPosted?: () => void;
    /** A review jump: open this bar and focus the chart. */
    focus?: ChartFocus | null;
    /** The run premise, used by the screen title and the exported SVG. */
    title?: string;
    /** The origin filter the screen currently shows. */
    origin?: "human" | "oracle" | "all";
    /** Apply a new candle/context display window. */
    onApplyWindow?: (candles: number, contextBars: number) => void;
  }

  let {
    series,
    simulationId,
    record = null,
    marks = $bindable([]),
    onMarksChanged,
    onMarkPosted,
    focus = null,
    title = "Simulation chart",
    origin = "all",
    onApplyWindow,
  }: Props = $props();

  const unmarkSpec = requireCommand("simulation.unmark");
  let pendingUndo = $state<ChartMark | null>(null);
  const visibleMarks = $derived(
    marks.filter((mark) => mark.chart === series.chart),
  );
  const scene = $derived(buildChartScene(series, visibleMarks));
  const area = $derived(scene.regions);
  let hoverBar = $state<number | null>(null);
  let activeBar = $state<number | null>(null);
  let manualChart = $state(0);
  let manualBar = $state(0);
  let note = $state("");
  let surface = $state<SVGSVGElement | null>(null);
  let frame = $state<HTMLDivElement | null>(null);
  let downloading = $state(false);
  let downloadError = $state<string | null>(null);
  let seenSeries = $state<string | null>(null);

  const targetBar = $derived(hoverBar ?? activeBar);
  const targetCandle = $derived(
    targetBar === null ? null : (series.candles[targetBar] ?? null),
  );
  const targetMarkTime = $derived(
    targetCandle?.window_bar === null || targetCandle?.window_bar === undefined
      ? null
      : (visibleMarks
          .filter(
            (mark) =>
              mark.bar === targetCandle.window_bar &&
              mark.marked_time_utc !== undefined,
          )
          .map((mark) => mark.marked_time_utc ?? null)
          .filter((time): time is string => time !== null)
          .sort()[0] ?? null),
  );
  const targetTime = $derived(
    targetBar === null ? null : (scene.barTimes[targetBar] ?? targetMarkTime),
  );
  const targetDisplayBar = $derived(
    targetCandle === null
      ? "—"
      : String(targetCandle.window_bar ?? targetCandle.absolute_bar),
  );
  const markingCount = $derived(
    series.candles.filter((candle) => candle.markable).length,
  );
  const markSession = createSimulationMarkSession({
    series: () => series,
    simulationId: () => simulationId,
    record: () => record,
    marks: () => marks,
    setMarks: (next) => {
      marks = next;
    },
    activeBar: () => activeBar,
    hoverBar: () => hoverBar,
    manualChart: () => manualChart,
    manualBar: () => manualBar,
    setManualChart: (chart) => {
      manualChart = chart;
    },
    setManualBar: (bar) => {
      manualBar = bar;
    },
    note: () => note,
    setNote: (value) => {
      note = value;
    },
    onMarksChanged: () => onMarksChanged?.(marks),
    onMarkPosted: () => onMarkPosted?.(),
  });

  // A different window must not keep a stale manual bar from the old window.
  let seenChart: number | null = null;
  $effect(() => {
    if (series.chart === seenChart) {
      return;
    }
    seenChart = series.chart;
    manualChart = series.chart;
    manualBar = 0;
    activeBar = null;
    hoverBar = null;
    markSession.reset();
  });

  $effect(() => {
    const key = `${series.chart}:${series.candles.length}:${series.context_bars}`;
    if (key === seenSeries) {
      return;
    }
    seenSeries = key;
    const first = series.candles.find((candle) => candle.markable);
    if (first?.window_bar !== undefined && first.window_bar !== null) {
      manualBar = first.window_bar;
    }
  });

  $effect(() => {
    if (activeBar !== null && activeBar >= scene.barCount) {
      activeBar = scene.barCount === 0 ? null : scene.barCount - 1;
    }
  });

  // A review jump opens the named bar and moves focus to the chart, so the
  // keyboard readout is the same one a pointer user sees.
  $effect(() => {
    const target = focus;
    if (target === null || target.chart !== series.chart || scene.barCount === 0) {
      return;
    }
    const slice = sliceIndexForWindowBar(series, target.bar);
    if (slice === null) {
      return;
    }
    activeBar = slice;
    hoverBar = null;
    manualChart = series.chart;
    manualBar = target.bar;
    frame?.focus();
  });

  function barAt(event: PointerEvent | MouseEvent): number | null {
    if (scene.barCount === 0) {
      return null;
    }
    const element = surface ?? (event.currentTarget as HTMLElement);
    const rect = element.getBoundingClientRect();
    const x = viewBoxX(event.clientX, rect.left, rect.width, area.width);
    return x === null ? null : barAtPointer(x, DEFAULT_LAYOUT, scene.barCount);
  }

  async function downloadChart(): Promise<void> {
    downloading = true;
    downloadError = null;
    try {
      const blob = await fetchChartSvg(simulationId, series.chart, {
        candles: markingCount,
        contextBars: series.context_bars,
        origin,
      });
      saveDownload(blob, svgFilename(simulationId, series.chart));
    } catch (failure) {
      downloadError = errorText(failure);
    } finally {
      downloading = false;
    }
  }

  function exportChart(): void {
    if (!surface) {
      return;
    }
    const meta: SvgExportMeta = {
      title: `${title} · window ${series.chart}`,
      legend: scene.legend.map((entry) => ({
        label: entry.label,
        role: entry.role,
      })),
      width: area.width,
      height: area.height,
    };
    downloadSvg(
      surface as unknown as Parameters<typeof downloadSvg>[0],
      svgFilename(simulationId, series.chart),
      meta,
    );
  }

  function selectBar(bar: number): void {
    activeBar = bar;
    hoverBar = null;
    const windowBar = markableWindowBar(series, bar);
    if (windowBar !== null) {
      manualBar = windowBar;
      manualChart = series.chart;
    }
    frame?.focus();
  }

  /** Select a readable starting bar and move keyboard focus to the plot. */
  function focusChart(): void {
    if (scene.barCount === 0) return;
    if (activeBar === null && hoverBar === null) {
      const firstMarkable = series.candles.findIndex((candle) => candle.markable);
      activeBar = firstMarkable >= 0 ? firstMarkable : 0;
    } else {
      activeBar = hoverBar ?? activeBar;
    }
    hoverBar = null;
    if (activeBar !== null) {
      const windowBar = markableWindowBar(series, activeBar);
      if (windowBar !== null) {
        manualBar = windowBar;
        manualChart = series.chart;
      }
    }
    frame?.focus();
  }

  function onPointerMove(event: PointerEvent): void {
    ensureKeyboardScope();
    hoverBar = barAt(event);
  }

  /** Give the chart keyboard scope only when the page itself held focus. */
  function ensureKeyboardScope(): void {
    if (typeof document !== "undefined" && document.activeElement === document.body) {
      frame?.focus();
    }
  }

  /**
   * The chart owns the keyboard only while it has focus.
   *
   * Moving the pointer over an otherwise unfocused page focuses the chart, so
   * the number keys work without a click; a field that already has focus keeps
   * it, and the keys never leak to the rest of the page.
   */
  function onPointerEnter(): void {
    ensureKeyboardScope();
  }

  function onPointerLeave(): void {
    hoverBar = null;
  }

  function onClick(event: MouseEvent): void {
    const bar = barAt(event);
    if (bar !== null) {
      selectBar(bar);
    }
  }

  function onChartKeyDown(event: KeyboardEvent): void {
    if (scene.barCount === 0) {
      return;
    }
    const current = activeBar ?? hoverBar ?? 0;
    const next = chartKeyBar(event.key, current, scene.barCount);
    if (next === null) {
      return;
    }
    event.preventDefault();
    selectBar(next);
  }

  /**
   * Quick marks are scoped to this chart, not the whole window.
   *
   * The handler sits on the chart section. A digit typed into the note, a form
   * field, or anywhere else on the page never captures a mark.
   */
  function onChartSectionKeyDown(event: KeyboardEvent): void {
    if (!markSession.canMark) {
      return;
    }
    if (event.ctrlKey || event.metaKey || event.altKey || isTypingTarget(event.target)) {
      return;
    }
    const markClass = markClassForKey(event.key);
    if (markClass !== null) {
      event.preventDefault();
      markSession.capture(markClass.key);
      return;
    }
    if (event.key === "z" || event.key === "Z") {
      event.preventDefault();
      requestUndo();
    }
  }

  function requestUndo(): void {
    if (markSession.busy || !markSession.canUnmark) {
      return;
    }
    const mark = markSession.undoable;
    if (mark !== null) {
      pendingUndo = mark;
    }
  }

  async function confirmUndo(): Promise<void> {
    pendingUndo = null;
    await markSession.undo();
  }

  function onMarkerKeyDown(event: KeyboardEvent, bar: number): void {
    if (event.key !== "Enter" && event.key !== " ") {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    selectBar(bar);
  }
</script>

<!-- The chart shell is the keyboard scope for mark capture; digits and undo
     apply only inside it and never to the rest of the page. -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div
  class="chart-shell stack"
  role="application"
  aria-label="Simulation chart controls"
  onkeydown={onChartSectionKeyDown}
  data-testid="chart-shell"
>
  <div class="row">
    <h3>Window {series.chart}</h3>
    <span class="badge" data-testid="sim-timeframe">TF {series.timeframe_secs}s</span>
    <span class="badge">{markingCount} marking · {series.context_bars} context</span>
    <span class="badge">{visibleMarks.length} {visibleMarks.length === 1 ? "mark" : "marks"}</span>
    <button type="button" data-testid="chart-focus" onclick={focusChart} disabled={scene.barCount === 0}>
      Focus chart
    </button>
    <span class="muted small" aria-live="polite" data-testid="bar-readout">
      Bar {targetDisplayBar}
    </span>
    <span class="muted small readout" data-testid="chart-readout">
      {#if targetCandle}
        <span data-field="time" data-value={jsonValue(targetTime)}>
          {targetTime === null ? "date unavailable" : formatTimestamp(targetTime)}
        </span>
        <span aria-hidden="true">·</span>
        <span data-field="price" data-value={jsonValue(targetCandle.close)}>
          close {formatDecimal(targetCandle.close)}
        </span>
        <span class="faint">
          O {formatDecimal(targetCandle.open)} · H {formatDecimal(targetCandle.high)} · L {formatDecimal(targetCandle.low)}
        </span>
      {:else}
        Select a bar or choose Focus chart for price and time.
      {/if}
    </span>
    <p class="muted small chart-keys" data-testid="chart-shortcuts">
      <strong>Chart keys:</strong> ←/→ bar · PgUp/PgDn 10 bars · Home/End · 1–8 mark · Z undo.
      Narrow screens scroll the chart horizontally.
    </p>
    <button
      data-testid="chart-export"
      onclick={exportChart}
      disabled={scene.barCount === 0}
    >
      Export interactive SVG
    </button>
    <button
      data-testid="simulation-chart-download"
      onclick={() => void downloadChart()}
      disabled={downloading || scene.barCount === 0}
    >
      {downloading ? "Downloading…" : "Download SVG"}
    </button>
    <span hidden data-option="stdout">The browser download is the shell's --stdout equivalent.</span>
    <button
      onclick={requestUndo}
      disabled={markSession.busy || !markSession.canUnmark || markSession.undoable === null}
      data-testid="mark-undo"
    >
      Undo (Z)
    </button>
  </div>

  <SimulationChartWindowControls
    {series}
    {onApplyWindow}
    bind:downloadError
  />
  {#if downloadError}
    <div class="notice error" role="alert" data-testid="chart-download-error">{downloadError}</div>
  {/if}

  {#if !markSession.canMark}
    <div class="notice lock" role="status" data-testid="chart-locked">
      Marking is closed. This run has a decision.
    </div>
  {/if}

  <SimulationSeriesFields {series} />

  <div class="toolbar" data-testid="sim-mark" role="group" aria-label="Mark classes">
    {#each MARK_CLASSES as markClass (markClass.key)}
      <button
        class:selected={markSession.selectedKey === markClass.key}
        aria-pressed={markSession.selectedKey === markClass.key}
        onclick={() => {
          markSession.capture(markClass.key);
          frame?.focus();
        }}
        disabled={markSession.busy || !markSession.canMark}
        data-testid={`mark-class-${markClass.key}`}
      >
        <span class="key">{markClass.key}</span>
        {markClass.label}
      </button>
    {/each}
  </div>

  <SimulationMarkForm
    bind:action={markSession.manualAction}
    bind:quality={markSession.manualQuality}
    bind:side={markSession.manualSide}
    bind:chart={manualChart}
    bind:bar={manualBar}
    bind:note={note}
    canMark={markSession.canMark}
    busy={markSession.busy}
    onSubmit={markSession.captureManual}
  />

  {#if markSession.error}
    <div class="notice error" role="alert" data-testid="mark-error">{markSession.error}</div>
  {/if}
  {#if markSession.status}
    <p class="muted small" role="status" data-testid="mark-status">{markSession.status}</p>
  {/if}

  {#if scene.barCount === 0}
    <div class="notice">This window has no candles.</div>
  {:else}
    <SimulationChartLegend entries={scene.legend} />

    <!-- The chart surface is a keyboard application region: arrows choose a bar
         and digits capture a mark. Svelte's static role table does not treat
         `application` as interactive, so both checks are inapplicable here. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="chart-frame"
      role="application"
      aria-label={`Simulation chart, window ${series.chart}. Use arrow keys, Home, End, Page Up, and Page Down to choose a bar; 1 through 8 mark it.`}
      tabindex="0"
      bind:this={frame}
      data-testid="chart-application"
      onpointerenter={onPointerEnter}
      onpointermove={onPointerMove}
      onpointerleave={onPointerLeave}
      onclick={onClick}
      onkeydown={onChartKeyDown}
    >
      <SimulationChartSurface
        bind:surface
        {series}
        {scene}
        {area}
        {title}
        {targetBar}
        {selectBar}
        {onMarkerKeyDown}
        data-testid="simulation-chart"
      />
    </div>
    <p class="muted small">
      X axis: {scene.hasTimeAxis
        ? "published UTC bar dates."
        : "bar positions; this series publishes no bar date."}
      {#if !markSession.canMark}
        This run is decided; the chart is read-only.
      {:else}
        Point at a bar and press 1–8 to capture a quick mark, or use the form for
        an explicit mark and a chosen window and bar; Z removes the last mark
        from this session. The server is the record.
      {/if}
    </p>
  {/if}
  <SimulationCandleTable {series} />

  <ConfirmDialog
    open={pendingUndo !== null}
    title="Delete this mark?"
    message={pendingUndo === null
      ? ""
      : `Delete ${pendingUndo.mark_id} from window ${pendingUndo.chart}, bar ${pendingUndo.bar}? The server removes the record; this cannot be undone.`}
    confirmLabel="Confirm"
    busy={markSession.busy}
    error={markSession.error}
    command={unmarkSpec}
    previewValues={{
      sim_id: simulationId,
      mark_id: pendingUndo?.mark_id ?? "",
    }}
    onConfirm={() => void confirmUndo()}
    onCancel={() => (pendingUndo = null)}
    testId="sim-mark-undo-confirm"
  />
</div>

<style>
  .notice.lock {
    border-color: var(--warn);
    color: var(--warn);
  }

  .chart-shell {
    max-width: 72rem;
    gap: 0.7rem;
  }

  .readout {
    font-family: var(--mono);
  }

  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }

  .toolbar button {
    font-size: 0.8rem;
    padding: 0.35rem 0.55rem;
  }

  .toolbar button.selected {
    border-color: var(--accent);
    color: var(--accent);
  }

  .key {
    font-family: var(--mono);
    color: var(--muted);
    margin-right: 0.25rem;
  }

  .chart-frame {
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    background: var(--chart-surface);
    overflow-x: auto;
    overflow-y: hidden;
  }

  .chart-keys {
    flex-basis: 100%;
    margin: 0;
  }





  .chart-frame:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

</style>
