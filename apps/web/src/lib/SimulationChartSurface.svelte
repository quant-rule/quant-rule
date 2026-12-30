<script lang="ts">
  /**
   * The SVG chart surface.
   *
   * The parent owns interaction state and the chart frame; this component owns
   * the pure drawing of the scene: grid, candles, indicator panel, axes,
   * event and mark layers, and the selection crosshair. Its styles are scoped
   * to the SVG elements it renders.
   */
  import { directionName, indicatorName } from "./chart/labels";
  import { arrowPath, diamondPath } from "./chart/paths";
  import { barCenter, DEFAULT_LAYOUT } from "./chart/scale";
  import type { ChartScene } from "./chart/scene";
  import type { ChartSeries } from "./chart/types";

  let {
    series,
    scene,
    area,
    title,
    targetBar,
    selectBar,
    onMarkerKeyDown,
    surface = $bindable(),
    "data-testid": testId = "simulation-chart",
  }: {
    series: ChartSeries;
    scene: ChartScene;
    area: ChartScene["regions"];
    title: string;
    targetBar: number | null;
    selectBar: (bar: number) => void;
    onMarkerKeyDown: (event: KeyboardEvent, bar: number) => void;
    surface?: SVGSVGElement | null;
    "data-testid"?: string;
  } = $props();
</script>

      <svg
        bind:this={surface}
        viewBox={`0 0 ${area.width} ${area.height}`}
        role="group"
        aria-label={`Candles, volume, moving averages, events, levels, and marks for window ${series.chart}.`}
        data-testid={testId}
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

<style>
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
    stroke: var(--chart-grid);
    stroke-width: 1;
  }

  .axis {
    fill: var(--chart-muted);
    font-size: 10px;
    font-family: var(--mono);
  }

  .axis-tick {
    stroke: var(--chart-axis);
    stroke-width: 1;
  }

  .panel-title {
    fill: var(--chart-muted);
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
    stroke: var(--chart-signal);
    stroke-width: 1.4;
  }

  .panel-zero {
    stroke: var(--chart-grid);
    stroke-width: 1;
  }

  .level line {
    stroke: var(--chart-axis);
    stroke-width: 1;
    stroke-dasharray: 4 4;
  }

  .level.major line {
    stroke-width: 1.4;
    stroke-dasharray: none;
  }

  .level.high line {
    stroke: var(--chart-signal);
  }

  .level.low line {
    stroke: var(--chart-text);
  }

  .event-marker {
    fill: var(--chart-muted);
    cursor: pointer;
  }

  .event-marker:focus-visible,
  .mark:focus-visible {
    outline: 2px solid var(--chart-signal);
    outline-offset: 2px;
  }

  .event-marker.bullish {
    fill: var(--chart-signal);
  }

  .event-marker.bearish {
    fill: var(--chart-bad);
  }

  .event-marker.neutral {
    fill: var(--chart-muted);
  }

  .mark {
    cursor: pointer;
  }

  .mark.good {
    color: var(--chart-good);
  }

  .mark.bad {
    color: var(--chart-bad);
  }

  .mark.neutral {
    color: var(--chart-muted);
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
    fill: var(--chart-text);
    font-size: 8px;
    font-family: var(--mono);
    pointer-events: none;
  }

  .crosshair {
    stroke: var(--chart-muted);
    stroke-width: 1;
    stroke-dasharray: 2 3;
    pointer-events: none;
  }

  .bar-highlight {
    fill: var(--chart-band);
    pointer-events: none;
  }

  @media (max-width: 760px) {
    svg { min-width: 36rem; }
  }
</style>
