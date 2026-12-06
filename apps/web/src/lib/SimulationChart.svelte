<script lang="ts">
  import { errorText } from "./api";
  import { actionState, type ActionRecord } from "./actions";
  import { indicatorName } from "./chart/labels";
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
    type MarkSelection,
  } from "./chart/marks";
  import { arrowPath, diamondPath } from "./chart/paths";
  import { barAtPointer, barCenter, DEFAULT_LAYOUT, viewBoxX } from "./chart/scale";
  import { downloadSvg, svgFilename, type SvgSurface } from "./chart/export";
  import { buildChartScene } from "./chart/scene";
  import type {
    ChartMark,
    ChartSeries,
    MarkAction,
    MarkQuality,
    Side,
  } from "./chart/types";
  import { VIEWS } from "./generated/contract";
  import { defaultDisplay, getPath, jsonValue, labelFor } from "./recordView";
  import { deleteMark, postMark } from "./simulation";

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
  }

  let {
    series,
    simulationId,
    record = null,
    marks = $bindable([]),
    onMarksChanged,
    onMarkPosted,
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
  let note = $state("");
  let busy = $state(false);
  let error = $state<string | null>(null);
  let status = $state<string | null>(null);
  let postedIds = $state<string[]>([]);
  let surface = $state<SVGSVGElement | null>(null);

  const targetBar = $derived(hoverBar ?? activeBar);
  const undoable = $derived(lastSessionMark(marks, postedIds));

  function barAt(event: PointerEvent | MouseEvent): number | null {
    if (scene.barCount === 0) {
      return null;
    }
    const element = surface ?? (event.currentTarget as HTMLElement);
    const rect = element.getBoundingClientRect();
    const x = viewBoxX(event.clientX, rect.left, rect.width, area.width);
    return x === null ? null : barAtPointer(x, DEFAULT_LAYOUT, scene.barCount);
  }

  function exportChart(): void {
    if (!surface) {
      return;
    }
    downloadSvg(
      surface as unknown as SvgSurface,
      svgFilename(simulationId, series.chart),
    );
  }

  function onPointerMove(event: PointerEvent): void {
    hoverBar = barAt(event);
  }

  function onPointerLeave(): void {
    hoverBar = null;
  }

  function onClick(event: MouseEvent): void {
    const bar = barAt(event);
    if (bar !== null) {
      activeBar = bar;
      hoverBar = bar;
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
    activeBar = next;
    hoverBar = null;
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

  function onWindowKeyDown(event: KeyboardEvent): void {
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

  async function captureSelection(
    selection: MarkSelection,
    key: MarkClassKey | null,
    label: string,
  ): Promise<void> {
    if (!canMark) {
      error = "This run is not accepting marks.";
      status = null;
      return;
    }
    if (busy) {
      return;
    }
    selectedKey = key;
    const bar = hoverBar ?? activeBar;
    if (bar === null) {
      error = "Point at a bar, click one, or use the arrow keys before choosing a mark.";
      status = null;
      return;
    }

    const draft = draftForSelection(selection, series.chart, bar, note);
    busy = true;
    error = null;
    status = null;
    try {
      const ack = await postMark(simulationId, draft);
      marks = appendMark(marks, {
        ...draft,
        mark_id: ack.mark_id,
        origin: "human",
      });
      postedIds = [...postedIds, ack.mark_id];
      note = "";
      status = `${label} at bar ${bar}.`;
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
      void captureSelection(markClass, key, markClass.label);
    }
  }

  function captureManual(event: SubmitEvent): void {
    event.preventDefault();
    const selection: MarkSelection = {
      action: manualAction,
      quality: manualQuality,
      side: manualSide,
    };
    void captureSelection(selection, null, markClassLabel(selection));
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

<svelte:window onkeydown={onWindowKeyDown} />

<section class="chart-shell stack">
  <div class="row">
    <h3>Window {series.chart}</h3>
    <span class="badge">{scene.barCount} bars</span>
    <span class="badge">{visibleMarks.length} {visibleMarks.length === 1 ? "mark" : "marks"}</span>
    <span class="muted small" aria-live="polite" data-testid="bar-readout">
      Bar {targetBar ?? "—"}
    </span>
    <button
      data-testid="chart-export"
      onclick={exportChart}
      disabled={scene.barCount === 0}
    >
      Export SVG
    </button>
    <button
      onclick={() => void undo()}
      disabled={busy || !canUnmark || undoable === null}
      data-testid="mark-undo"
    >
      Undo (Z)
    </button>
  </div>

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
        onclick={() => void capture(markClass.key)}
        disabled={busy || !canMark}
        data-testid={`mark-class-${markClass.key}`}
      >
        <span class="key">{markClass.key}</span>
        {markClass.label}
      </button>
    {/each}
  </div>

  <form class="mark-form" onsubmit={captureManual} data-testid="mark-form">
    <span class="muted small">Explicit mark, including a neutral quality:</span>
    <label>
      <span class="muted small">Action</span>
      <select
        bind:value={manualAction}
        disabled={!canMark}
        data-testid="mark-action"
        data-field="action"
        data-value={JSON.stringify(manualAction)}
      >
        <option value="entry">entry</option>
        <option value="exit">exit</option>
      </select>
    </label>
    <label>
      <span class="muted small">Quality</span>
      <select
        bind:value={manualQuality}
        disabled={!canMark}
        data-testid="mark-quality"
        data-field="quality"
        data-value={JSON.stringify(manualQuality)}
      >
        <option value="good">good</option>
        <option value="bad">bad</option>
        <option value="neutral">neutral</option>
      </select>
    </label>
    <label>
      <span class="muted small">Side</span>
      <select
        bind:value={manualSide}
        disabled={!canMark}
        data-testid="mark-side"
        data-field="side"
        data-value={JSON.stringify(manualSide)}
      >
        <option value="long">long</option>
        <option value="short">short</option>
      </select>
    </label>
    <button type="submit" disabled={busy || !canMark} data-testid="mark-submit">
      Record mark
    </button>
  </form>

  <label class="note">
    <span class="muted small">Note (optional, {note.length}/500)</span>
    <textarea
      bind:value={note}
      maxlength="500"
      rows="2"
      placeholder="Why this bar: the visual reason and the event or indicator reason."
      disabled={!canMark}
      data-testid="mark-note"
      data-field="note"
      data-value={JSON.stringify(note)}
    ></textarea>
  </label>

  {#if error}
    <div class="notice error" role="alert" data-testid="mark-error">{error}</div>
  {/if}
  {#if status}
    <p class="muted small" role="status" data-testid="mark-status">{status}</p>
  {/if}

  {#if scene.barCount === 0}
    <div class="notice">This window has no candles.</div>
  {:else}
    <div class="legend muted small" aria-label="Legend">
      <span><i class="swatch fast"></i>EMA 20</span>
      <span><i class="swatch mid"></i>EMA 50</span>
      <span><i class="swatch slow"></i>EMA 200</span>
      <span><i class="swatch level"></i>Confirmed level</span>
      <span><i class="swatch event"></i>Event</span>
    </div>
    <!-- The chart surface is a keyboard application region: arrows choose a bar
         and digits capture a mark. Svelte's static role table does not treat
         `application` as interactive, so both checks are inapplicable here. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      class="chart-frame"
      role="application"
      aria-label={`Simulation chart, window ${series.chart}. Use arrow keys to choose a bar and 1 through 8 to mark it.`}
      tabindex="0"
      data-testid="chart-application"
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

        <g data-testid="event-layer">
          {#each scene.events as marker (marker.key)}
            <g
              class="event-marker {marker.kind} {marker.direction > 0
                ? 'bullish'
                : marker.direction < 0
                  ? 'bearish'
                  : 'neutral'}"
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
              <title>{marker.name} — {marker.detail}</title>
            </g>
          {/each}
        </g>

        <g data-testid="mark-layer">
          {#each scene.marks as marker (marker.key)}
            <g
              class="mark {marker.quality} {marker.action}"
              data-mark-id={marker.markId}
              data-mark-class={`${marker.action}-${marker.quality}-${marker.side}`}
            >
              <path d={marker.path} />
              <title>{marker.label}</title>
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
      {#if !canMark}
        This run is decided; the chart is read-only.
      {:else}
        Point at a bar and press 1–8 to capture a quick mark, or use the form for
        an explicit neutral mark; Z removes the last mark from this session. The
        server is the record.
      {/if}
    </p>
  {/if}
</section>

<style>
  .notice.lock {
    border-color: var(--warn);
    color: var(--warn);
  }

  .chart-shell {
    max-width: 72rem;
    gap: 0.7rem;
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

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 0.8rem;
    align-items: center;
  }

  .legend span {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
  }

  .swatch {
    display: inline-block;
    width: 16px;
    height: 3px;
    border-radius: 2px;
    background: var(--muted);
  }

  .swatch.fast {
    background: var(--chart-level);
  }

  .swatch.mid {
    background: var(--chart-signal);
  }

  .swatch.slow {
    background: var(--chart-event);
  }

  .swatch.level {
    background: var(--accent-2);
  }

  .swatch.event {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
  }

  .mark-form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 0.5rem;
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.5rem 0.6rem;
  }

  .mark-form label {
    display: grid;
    gap: 0.2rem;
  }

  .mark-form select {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.3rem 0.5rem;
  }

  .note {
    display: grid;
    gap: 0.25rem;
  }

  textarea {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.45rem 0.6rem;
    resize: vertical;
  }

  .chart-frame {
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--chart-surface);
    overflow: hidden;
  }

  .series-fields {
    border: 1px solid var(--line);
    border-radius: 8px;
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
