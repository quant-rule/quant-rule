<script lang="ts">
  import { errorText } from "./api";
  import { actionState, type ActionRecord } from "./actions";
  import { directionName, indicatorName } from "./chart/labels";
  import {
    markClassForKey,
    markClassLabel,
    MARK_CLASSES,
    type MarkClassKey,
  } from "./chart/markClasses";
  import {
    appendMark,
    draftForSelection,
    lastSessionMark,
    removeMarkById,
  } from "./chart/marks";
  import { arrowPath, diamondPath } from "./chart/paths";
  import { barAtPointer, barCenter, DEFAULT_LAYOUT, viewBoxX } from "./chart/scale";
  import { buildChartScene } from "./chart/scene";
  import { downloadSvg, svgFilename, type SvgExportMeta } from "./chart/export";
  import type {
    ChartFocus,
    ChartMark,
    ChartSeries,
    MarkAction,
    MarkQuality,
    Side,
  } from "./chart/types";
  import { formatDecimal, formatTimestamp } from "./format";
  import { VIEWS } from "./generated/contract";
  import { defaultDisplay, getPath, jsonValue, labelFor } from "./recordView";
  import { deleteMark, fetchChartSvg, postMark } from "./simulation";
  import SimulationCandleTable from "./SimulationCandleTable.svelte";
  import SimulationChartLegend from "./SimulationChartLegend.svelte";
  import SimulationMarkForm from "./SimulationMarkForm.svelte";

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

  const visibleMarks = $derived(
    marks.filter((mark) => mark.chart === series.chart),
  );
  const scene = $derived(buildChartScene(series, visibleMarks));
  const canMark = $derived(actionState(record, "mark") === "enabled");
  const canUnmark = $derived(actionState(record, "unmark") === "enabled");
  const area = $derived(scene.regions);
  let hoverBar = $state<number | null>(null);
  let activeBar = $state<number | null>(null);
  let selectedKey = $state<MarkClassKey | null>(null);
  let manualAction = $state<MarkAction>("entry");
  let manualQuality = $state<MarkQuality>("neutral");
  let manualSide = $state<Side>("long");
  let manualChart = $state(0);
  let manualBar = $state(0);
  let note = $state("");
  let busy = $state(false);
  let error = $state<string | null>(null);
  let status = $state<string | null>(null);
  let postedIds = $state<string[]>([]);
  let surface = $state<SVGSVGElement | null>(null);
  let frame = $state<HTMLDivElement | null>(null);
  let candlesInput = $state(0);
  let contextInput = $state(0);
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
  const undoable = $derived(lastSessionMark(marks, postedIds));
  const targetDisplayBar = $derived(
    targetCandle === null
      ? "—"
      : String(targetCandle.window_bar ?? targetCandle.absolute_bar),
  );
  const markingCount = $derived(
    series.candles.filter((candle) => candle.markable).length,
  );

  function sliceIndexForWindowBar(bar: number): number | null {
    if (!Number.isInteger(bar)) {
      return null;
    }
    const index = series.marking_offset + (bar - series.window_bar_offset);
    if (!Number.isInteger(index) || index < 0 || index >= series.candles.length) {
      return null;
    }
    return index;
  }

  function markableWindowBar(index: number | null): number | null {
    if (index === null) {
      return null;
    }
    const candle = series.candles[index];
    return candle?.markable === true && candle.window_bar !== null
      ? candle.window_bar
      : null;
  }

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
    selectedKey = null;
    error = null;
    status = null;
  });

  $effect(() => {
    const key = `${series.chart}:${series.candles.length}:${series.context_bars}`;
    if (key === seenSeries) {
      return;
    }
    seenSeries = key;
    candlesInput = markingCount;
    contextInput = series.context_bars;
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
    const slice = sliceIndexForWindowBar(target.bar);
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
      const url = URL.createObjectURL(blob);
      const anchor = document.createElement("a");
      anchor.href = url;
      anchor.download = svgFilename(simulationId, series.chart);
      anchor.click();
      URL.revokeObjectURL(url);
    } catch (failure) {
      downloadError = errorText(failure);
    } finally {
      downloading = false;
    }
  }

  function applyWindow(): void {
    if (onApplyWindow === undefined) {
      return;
    }
    const rawCandles = Number(candlesInput);
    const rawContext = Number(contextInput);
    if (!Number.isFinite(rawCandles) || !Number.isFinite(rawContext)) {
      downloadError = "Candles and context must be whole numbers.";
      return;
    }
    const candles = Math.max(1, Math.min(series.window_bars, Math.trunc(rawCandles)));
    const context = Math.max(0, Math.trunc(rawContext));
    downloadError = null;
    onApplyWindow(candles, context);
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
    const windowBar = markableWindowBar(bar);
    if (windowBar !== null) {
      manualBar = windowBar;
      manualChart = series.chart;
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
    let next: number | null = null;
    switch (event.key) {
      case "ArrowLeft":
        next = Math.max(0, current - 1);
        break;
      case "ArrowRight":
        next = Math.min(scene.barCount - 1, current + 1);
        break;
      case "PageUp":
        next = Math.max(0, current - 10);
        break;
      case "PageDown":
        next = Math.min(scene.barCount - 1, current + 10);
        break;
      case "Home":
        next = 0;
        break;
      case "End":
        next = scene.barCount - 1;
        break;
      default:
        return;
    }
    event.preventDefault();
    selectBar(next);
  }

  function isTyping(target: EventTarget | null): boolean {
    if (!(target instanceof HTMLElement)) {
      return false;
    }
    return (
      target.tagName === "INPUT" ||
      target.tagName === "TEXTAREA" ||
      target.tagName === "SELECT" ||
      target.isContentEditable
    );
  }

  /**
   * Quick marks are scoped to this chart, not the whole window.
   *
   * The handler sits on the chart section. A digit typed into the note, a form
   * field, or anywhere else on the page never captures a mark.
   */
  function onChartSectionKeyDown(event: KeyboardEvent): void {
    if (!canMark) {
      return;
    }
    if (event.ctrlKey || event.metaKey || event.altKey || isTyping(event.target)) {
      return;
    }
    const markClass = markClassForKey(event.key);
    if (markClass !== null) {
      event.preventDefault();
      void capture(markClass.key);
      return;
    }
    if (event.key === "z" || event.key === "Z") {
      event.preventDefault();
      void undo();
    }
  }

  function onMarkerKeyDown(event: KeyboardEvent, bar: number): void {
    if (event.key !== "Enter" && event.key !== " ") {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    selectBar(bar);
  }

  async function captureSelection(
    selection: { action: MarkAction; quality: MarkQuality; side: Side },
    key: MarkClassKey | null,
    label: string,
    chart: number,
    bar: number | null,
  ): Promise<void> {
    if (!canMark) {
      error = "This run is not accepting marks.";
      status = null;
      return;
    }
    if (busy) {
      return;
    }
    if (!Number.isInteger(chart) || chart < 0) {
      error = "The chart must be a non-negative whole number.";
      status = null;
      return;
    }
    if (bar === null || !Number.isInteger(bar) || bar < 0) {
      error = "Point at a bar, click one, or use the arrow keys before choosing a mark.";
      status = null;
      return;
    }
    if (chart === series.chart && bar >= series.window_bars) {
      error = `Bar ${bar} is outside window ${chart}, which has ${series.window_bars} bars.`;
      status = null;
      return;
    }
    if (
      chart === series.chart &&
      !series.candles.some(
        (candle) => candle.markable && candle.window_bar === bar,
      )
    ) {
      error = `Bar ${bar} is not displayed in this candle view.`;
      status = null;
      return;
    }
    selectedKey = key;
    const draft = draftForSelection(selection, chart, bar, note);
    busy = true;
    error = null;
    status = null;
    try {
      const ack = await postMark(simulationId, draft);
      marks = appendMark(marks, {
        ...draft,
        mark_id: ack.mark_id,
        origin: "human",
        ...(ack.marked_time_utc === undefined
          ? {}
          : { marked_time_utc: ack.marked_time_utc }),
      });
      postedIds = [...postedIds, ack.mark_id];
      note = "";
      manualBar = bar;
      status = `${label} at window ${chart}, bar ${bar}.`;
      onMarksChanged?.(marks);
      onMarkPosted?.();
    } catch (failure) {
      // The selected class, bar, and note stay put so the user can correct and retry.
      error = errorText(failure);
    } finally {
      busy = false;
    }
  }

  function capture(key: MarkClassKey): void {
    const markClass = markClassForKey(key);
    if (markClass !== null) {
      const selected = hoverBar ?? activeBar;
      const bar = selected === null ? manualBar : markableWindowBar(selected);
      if (bar === null) {
        error = "Context bars are read-only. Point at a marking bar to mark it.";
        status = null;
        return;
      }
      void captureSelection(markClass, key, markClass.label, series.chart, bar);
    }
  }

  function captureManual(event: SubmitEvent): void {
    event.preventDefault();
    const selection = {
      action: manualAction,
      quality: manualQuality,
      side: manualSide,
    };
    const chart = Number(manualChart);
    const bar = Number(manualBar);
    void captureSelection(
      selection,
      null,
      markClassLabel(selection),
      chart,
      bar,
    );
  }

  async function undo(): Promise<void> {
    if (!canUnmark || busy) {
      return;
    }
    const last = lastSessionMark(marks, postedIds);
    if (last === null) {
      error = "No mark from this session to undo.";
      status = null;
      return;
    }
    busy = true;
    error = null;
    status = null;
    try {
      await deleteMark(simulationId, last.mark_id);
      marks = removeMarkById(marks, last.mark_id);
      postedIds = postedIds.filter((id) => id !== last.mark_id);
      status = `Removed ${last.mark_id}.`;
      onMarksChanged?.(marks);
      onMarkPosted?.();
    } catch (failure) {
      error = errorText(failure);
    } finally {
      busy = false;
    }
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
        Point at a bar for price and time.
      {/if}
    </span>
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
      onclick={() => void undo()}
      disabled={busy || !canUnmark || undoable === null}
      data-testid="mark-undo"
    >
      Undo (Z)
    </button>
  </div>

  <div class="row" data-testid="sim-display-controls">
    <label>
      <span class="muted small">Candles</span>
      <input
        type="number"
        min="1"
        max={series.window_bars}
        bind:value={candlesInput}
        aria-label="Marking candles to display"
        data-field="candles"
      />
    </label>
    <label>
      <span class="muted small">Context</span>
      <input
        type="number"
        min="0"
        max="10000"
        bind:value={contextInput}
        aria-label="Context bars per side"
        data-field="context_bars"
      />
    </label>
    <button type="button" onclick={applyWindow} data-testid="sim-apply-window">
      Apply
    </button>
    <span class="muted small">
      Marking {series.marking_start}..{series.marking_end}
      {#if series.context_start !== null && series.context_end !== null}
        · context {series.context_start}..{series.context_end}
      {/if}
    </span>
  </div>
  {#if downloadError}
    <div class="notice error" role="alert" data-testid="chart-download-error">{downloadError}</div>
  {/if}

  {#if !canMark}
    <div class="notice lock" role="status" data-testid="chart-locked">
      Marking is closed. This run has a decision.
    </div>
  {/if}

  <details class="series-fields" data-testid="sim-series-fields">
    <summary>Series fields</summary>
    <table>
      <tbody>
        {#each VIEWS.SimulationSeries.fields as field (field.name)}
          {@const value = getPath(series, field.name)}
          <tr>
            <th>{labelFor(field.name)}</th>
            <td data-field={field.name} data-value={jsonValue(value)}>
              {defaultDisplay(value)}
            </td>
          </tr>
        {/each}
        {#each VIEWS.PanelView.fields as field (field.name)}
          {@const value = getPath(series.panel, field.name)}
          <tr>
            <th>Panel · {labelFor(field.name)}</th>
            <td data-field={`panel.${field.name}`} data-value={jsonValue(value)}>
              {defaultDisplay(value)}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </details>

  <div class="toolbar" data-testid="sim-mark" aria-label="Mark classes">
    {#each MARK_CLASSES as markClass (markClass.key)}
      <button
        class:selected={selectedKey === markClass.key}
        aria-pressed={selectedKey === markClass.key}
        onclick={() => {
          void capture(markClass.key);
          frame?.focus();
        }}
        disabled={busy || !canMark}
        data-testid={`mark-class-${markClass.key}`}
      >
        <span class="key">{markClass.key}</span>
        {markClass.label}
      </button>
    {/each}
  </div>

  <SimulationMarkForm
    bind:action={manualAction}
    bind:quality={manualQuality}
    bind:side={manualSide}
    bind:chart={manualChart}
    bind:bar={manualBar}
    bind:note={note}
    {canMark}
    {busy}
    onSubmit={captureManual}
  />

  {#if error}
    <div class="notice error" role="alert" data-testid="mark-error">{error}</div>
  {/if}
  {#if status}
    <p class="muted small" role="status" data-testid="mark-status">{status}</p>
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
      <svg
        bind:this={surface}
        viewBox={`0 0 ${area.width} ${area.height}`}
        role="img"
        aria-label={`Candles, volume, moving averages, events, levels, and marks for window ${series.chart}.`}
        data-testid="simulation-chart"
      >
        <title>{title} · window {series.chart}</title>
        <rect width={area.width} height={area.height} class="background" />

        {#each scene.priceTicks as tick (tick.key)}
          <line
            x1={area.left}
            x2={area.left + area.plotWidth}
            y1={tick.y}
            y2={tick.y}
            class="grid"
          />
          <text
            x={area.left - 8}
            y={tick.y}
            text-anchor="end"
            dominant-baseline="middle"
            class="axis"
          >{tick.label}</text>
        {/each}

        {#each scene.levels as level (level.key)}
          <g
            class="level {level.kindCode === 1 ? 'high' : level.kindCode === -1 ? 'low' : ''} {level.scaleCode === 2 ? 'major' : 'minor'}"
          >
            <line x1={level.x1} x2={level.x2} y1={level.y} y2={level.y} />
            <title>{level.label}</title>
          </g>
        {/each}

        <g data-testid="bar-index" pointer-events="none">
          {#each series.candles as candle, index (candle.absolute_bar)}
            <rect
              x={area.left + index * scene.slotWidth}
              y={area.priceTop}
              width={scene.slotWidth}
              height={area.priceHeight}
              class:context={candle.context}
              data-bar={candle.window_bar ?? candle.absolute_bar}
              data-absolute-bar={candle.absolute_bar}
              data-time={candle.time}
              data-context={candle.context}
              data-markable={candle.markable}
              fill="transparent"
            />
          {/each}
        </g>

        <path d={scene.candles.wicks} class="wicks" />
        <path d={scene.candles.up} class="candle up" />
        <path d={scene.candles.down} class="candle down" />

        <path d={scene.ema.fast} class="ema fast" />
        <path d={scene.ema.mid} class="ema mid" />
        <path d={scene.ema.slow} class="ema slow" />

        <line
          x1={area.left}
          x2={area.left + area.plotWidth}
          y1={area.volumeBottom}
          y2={area.volumeBottom}
          class="separator"
        />
        <path d={scene.volume.up} class="volume up" />
        <path d={scene.volume.down} class="volume down" />
        <text x={area.left - 8} y={area.volumeTop + 10} text-anchor="end" class="axis">
          Vol
        </text>

        <rect
          x={area.left}
          y={area.panelTop}
          width={area.plotWidth}
          height={area.panelHeight}
          class="panel"
        />
        <text x={area.left} y={area.panelTop - 4} class="panel-title">
          {indicatorName(series.panel.indicator_code)}
        </text>
        {#if scene.panel.zeroY !== null}
          <line
            x1={area.left}
            x2={area.left + area.plotWidth}
            y1={scene.panel.zeroY}
            y2={scene.panel.zeroY}
            class="panel-zero"
          />
        {/if}
        <path d={scene.panel.path} class="panel-line" />
        <text
          x={area.left + area.plotWidth}
          y={area.panelTop + 10}
          text-anchor="end"
          class="axis"
        >{scene.panel.maxLabel}</text>
        <text
          x={area.left + area.plotWidth}
          y={area.panelBottom - 4}
          text-anchor="end"
          class="axis"
        >{scene.panel.minLabel}</text>

        <g data-testid="date-axis" data-axis={scene.hasTimeAxis ? "time" : "bar"}>
          {#each scene.axisTicks as tick (tick.key)}
            <line
              x1={tick.x}
              x2={tick.x}
              y1={area.panelBottom}
              y2={area.panelBottom + 4}
              class="axis-tick"
            />
            <text
              x={tick.x}
              y={area.panelBottom + 16}
              text-anchor="middle"
              class="axis"
            >{tick.label}</text>
          {/each}
          {#each scene.axisTicks as tick (tick.key)}
            {@const candle = series.candles[tick.bar]}
            <text
              x={tick.x}
              y={area.panelBottom + 28}
              text-anchor="middle"
              class="axis bar-number"
            >{#if candle}{candle.window_bar === null ? `abs ${candle.absolute_bar}` : `#${candle.window_bar}`}{/if}</text>
          {/each}
        </g>

        <g data-testid="event-layer">
          {#each scene.events as marker (marker.key)}
            <g
              class="event-marker {marker.kind} {marker.direction > 0
                ? 'bullish'
                : marker.direction < 0
                  ? 'bearish'
                  : 'neutral'}"
              role="button"
              tabindex="0"
              aria-label={`${marker.name}: ${marker.detail}; direction ${directionName(marker.direction)} at bar ${marker.bar}`}
              onclick={() => selectBar(marker.bar)}
              onkeydown={(event) => onMarkerKeyDown(event, marker.bar)}
            >
              {#if marker.kind === "level"}
                <circle cx={marker.x} cy={marker.y} r="3" />
              {:else if marker.kind === "divergence"}
                <path d={diamondPath(marker.x, marker.y)} />
              {:else if marker.kind === "signal"}
                <path d={arrowPath(marker.x, marker.y, marker.direction >= 0)} />
              {:else}
                <rect x={marker.x - 3} y={marker.y - 3} width="6" height="6" />
              {/if}
              <title>{marker.name} — {marker.detail} — {directionName(marker.direction)}</title>
            </g>
          {/each}
        </g>

        <g data-testid="mark-layer">
          {#each scene.marks as marker (marker.key)}
            <g
              class="mark {marker.quality} {marker.action}"
              data-mark-id={marker.markId}
              data-mark-class={`${marker.action}-${marker.quality}-${marker.side}`}
              role="button"
              tabindex="0"
              aria-label={`${marker.label} at bar ${marker.bar}, mark ${marker.markId}`}
              onclick={() => selectBar(marker.bar)}
              onkeydown={(event) => onMarkerKeyDown(event, marker.bar)}
            >
              <path d={marker.path} />
              <title>{marker.label}</title>
              <text
                x={marker.x}
                y={marker.y + (marker.up ? -8 : 14)}
                text-anchor="middle"
                class="mark-caption"
              >{marker.action === "entry" ? "E" : "X"}</text>
            </g>
          {/each}
        </g>

        {#if targetBar !== null}
          <line
            x1={barCenter(DEFAULT_LAYOUT, scene.barCount, targetBar)}
            x2={barCenter(DEFAULT_LAYOUT, scene.barCount, targetBar)}
            y1={area.priceTop}
            y2={area.volumeBottom}
            class="crosshair"
          />
          <rect
            x={barCenter(DEFAULT_LAYOUT, scene.barCount, targetBar) - scene.slotWidth / 2}
            y={area.priceTop}
            width={scene.slotWidth}
            height={area.priceHeight}
            class="bar-highlight"
          />
        {/if}
      </svg>
    </div>
    <p class="muted small">
      X axis: {scene.hasTimeAxis
        ? "published UTC bar dates."
        : "bar positions; this series publishes no bar date."}
      {#if !canMark}
        This run is decided; the chart is read-only.
      {:else}
        Point at a bar and press 1–8 to capture a quick mark, or use the form for
        an explicit mark and a chosen window and bar; Z removes the last mark
        from this session. The server is the record.
      {/if}
    </p>
  {/if}
  <SimulationCandleTable {series} />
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
    overflow: hidden;
  }

  .series-fields {
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.4rem 0.6rem;
    background: var(--panel);
  }

  .series-fields summary {
    color: var(--muted);
    cursor: pointer;
  }

  .series-fields table {
    width: 100%;
    border-collapse: collapse;
    margin-top: 0.4rem;
    font-size: 0.85rem;
  }

  .series-fields th,
  .series-fields td {
    text-align: left;
    padding: 0.2rem 0.4rem;
    border-bottom: 1px solid var(--line);
    vertical-align: top;
  }

  .chart-frame:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }

  svg {
    display: block;
    width: 100%;
    height: auto;
  }

  .background {
    fill: var(--chart-surface);
  }

  .grid {
    stroke: var(--chart-grid);
    stroke-width: 1;
  }

  .separator {
    stroke: var(--line);
    stroke-width: 1;
  }

  .axis {
    fill: var(--muted);
    font-size: 10px;
    font-family: var(--mono);
  }

  .axis-tick {
    stroke: var(--chart-axis);
    stroke-width: 1;
  }

  .panel-title {
    fill: var(--muted);
    font-size: 10px;
    font-family: var(--mono);
  }

  .wicks {
    stroke: var(--chart-axis);
    stroke-width: 1;
    fill: none;
  }

  .candle.up {
    fill: var(--chart-good);
  }

  .candle.down {
    fill: var(--chart-bad);
  }

  .ema {
    fill: none;
    stroke-width: 1.4;
  }

  .ema.fast {
    stroke: var(--chart-level);
  }

  .ema.mid {
    stroke: var(--chart-signal);
  }

  .ema.slow {
    stroke: var(--chart-event);
  }

  .volume.up {
    fill: var(--chart-mark-fill);
  }

  .volume.down {
    fill: var(--chart-mark-bad-fill);
  }

  .panel {
    fill: var(--chart-crosshair-fill);
    stroke: var(--chart-grid);
    stroke-width: 1;
  }

  .panel-line {
    fill: none;
    stroke: var(--accent-2);
    stroke-width: 1.4;
  }

  .panel-zero {
    stroke: var(--line);
    stroke-width: 1;
  }

  .level line {
    stroke: var(--muted);
    stroke-width: 1;
    stroke-dasharray: 4 4;
  }

  .level.major line {
    stroke-width: 1.4;
    stroke-dasharray: none;
  }

  .level.high line {
    stroke: var(--accent-2);
  }

  .level.low line {
    stroke: var(--accent);
  }

  .event-marker {
    fill: var(--muted);
    cursor: pointer;
  }

  .event-marker:focus-visible,
  .mark:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }

  .event-marker.bullish {
    fill: var(--accent);
  }

  .event-marker.bearish {
    fill: var(--error);
  }

  .event-marker.neutral {
    fill: var(--muted);
  }

  .mark {
    cursor: pointer;
  }

  .mark.good {
    color: var(--ok);
  }

  .mark.bad {
    color: var(--error);
  }

  .mark.neutral {
    color: var(--muted);
  }

  .mark path {
    fill: currentColor;
  }

  .mark.exit path {
    fill: var(--chart-surface);
    stroke: currentColor;
    stroke-width: 1.5;
  }

  .mark-caption {
    fill: var(--text);
    font-size: 8px;
    font-family: var(--mono);
    pointer-events: none;
  }

  .crosshair {
    stroke: var(--muted);
    stroke-width: 1;
    stroke-dasharray: 2 3;
    pointer-events: none;
  }

  .bar-highlight {
    fill: var(--chart-band);
    pointer-events: none;
  }
</style>
