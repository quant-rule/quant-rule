<script lang="ts">
  /**
   * The published equity and position-value chart of one portfolio stage.
   *
   * The component downloads and verifies `portfolio/equity.csv`, then draws the
   * published cash, position value, equity, peak equity, and drawdown rows as a
   * deterministic hand-written SVG. It never computes a return, a drawdown, or
   * an exposure ratio; the axis scale is chart geometry over published rows.
   */
  import { errorText } from "./api";
  import { formatCurrency, formatEpochSeconds, formatPercent } from "./format";
  import { parseCsv } from "./portfolio";
  import { downloadStageArtifact } from "./stage";
  import type { ArtifactRef } from "./types";

  interface EquityPoint {
    readonly date: number;
    readonly cash: string;
    readonly position: number;
    readonly equity: number;
    readonly peak: number;
    readonly drawdown: string;
    readonly raw: Readonly<Record<string, string>>;
  }

  const WIDTH = 800;
  const HEIGHT = 320;
  const LEFT = 52;
  const RIGHT = 16;
  const TOP = 24;
  const EQUITY_BOTTOM = 200;
  const EXPOSURE_TOP = 236;
  const EXPOSURE_BOTTOM = 292;

  let {
    stageRunId,
    files,
  }: { stageRunId: string; files: readonly ArtifactRef[] } = $props();

  let points = $state<EquityPoint[]>([]);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let loaded = $state<string | null>(null);

  const x = $derived((index: number): number => {
    if (points.length <= 1) return (LEFT + WIDTH - RIGHT) / 2;
    return LEFT + (index * (WIDTH - LEFT - RIGHT)) / (points.length - 1);
  });

  const equityScale = $derived.by(() => {
    let min = Number.POSITIVE_INFINITY;
    let max = Number.NEGATIVE_INFINITY;
    for (const point of points) {
      min = Math.min(min, point.equity, point.peak);
      max = Math.max(max, point.equity, point.peak);
    }
    if (!Number.isFinite(min) || !Number.isFinite(max)) {
      min = 0;
      max = 1;
    }
    const span = max - min === 0 ? 1 : max - min;
    return {
      min,
      max,
      y(value: number): number {
        return TOP + ((max - value) / span) * (EQUITY_BOTTOM - TOP);
      },
    };
  });

  const exposureScale = $derived.by(() => {
    let min = 0;
    let max = 0;
    for (const point of points) {
      min = Math.min(min, point.position);
      max = Math.max(max, point.position);
    }
    const span = max - min === 0 ? 1 : max - min;
    return {
      min,
      max,
      zero: EXPOSURE_BOTTOM - ((0 - min) / span) * (EXPOSURE_BOTTOM - EXPOSURE_TOP),
      y(value: number): number {
        return EXPOSURE_BOTTOM - ((value - min) / span) * (EXPOSURE_BOTTOM - EXPOSURE_TOP);
      },
    };
  });

  const equityPath = $derived(
    points
      .map((point, index) => `${index === 0 ? "M" : "L"}${x(index).toFixed(2)} ${equityScale.y(point.equity).toFixed(2)}`)
      .join(" "),
  );

  const peakPath = $derived(
    points
      .map((point, index) => `${index === 0 ? "M" : "L"}${x(index).toFixed(2)} ${equityScale.y(point.peak).toFixed(2)}`)
      .join(" "),
  );

  const exposureArea = $derived(
    points.length === 0
      ? ""
      : [
          `M${x(0).toFixed(2)} ${exposureScale.zero.toFixed(2)}`,
          ...points.map((point, index) => `L${x(index).toFixed(2)} ${exposureScale.y(point.position).toFixed(2)}`),
          `L${x(points.length - 1).toFixed(2)} ${exposureScale.zero.toFixed(2)}`,
          "Z",
        ].join(" "),
  );

  const first = $derived(points[0] ?? null);
  const last = $derived(points[points.length - 1] ?? null);

  $effect(() => {
    const id = stageRunId;
    if (id === loaded) return;
    loaded = id;
    points = [];
    error = null;
    loading = true;
    void (async () => {
      try {
        const file = files.find((item) => item.name === "portfolio/equity.csv");
        if (file === undefined) {
          throw new Error("The stage artifact has no portfolio/equity.csv.");
        }
        const bytes = await downloadStageArtifact(id, file);
        if (loaded !== id) return;
        points = parseEquity(new TextDecoder().decode(bytes));
      } catch (failure) {
        if (loaded === id) error = errorText(failure);
      } finally {
        if (loaded === id) loading = false;
      }
    })();
  });

  function parseEquity(text: string): EquityPoint[] {
    const table = parseCsv(text);
    const required = ["date", "cash", "position_value", "equity", "peak_equity", "drawdown"];
    for (const column of required) {
      if (!table.columns.includes(column)) {
        throw new Error(`portfolio/equity.csv has no ${column} column`);
      }
    }
    const index = (column: string): number => table.columns.indexOf(column);
    return table.rows.map((row, rowIndex) => {
      const numeric = (column: string): number => {
        const value = Number(row[index(column)]);
        if (!Number.isFinite(value)) {
          throw new Error(`portfolio/equity.csv row ${rowIndex + 2} has a non-numeric ${column}`);
        }
        return value;
      };
      const raw = (column: string): string => row[index(column)] ?? "";
      return {
        date: numeric("date"),
        cash: raw("cash"),
        position: numeric("position_value"),
        equity: numeric("equity"),
        peak: numeric("peak_equity"),
        drawdown: raw("drawdown"),
        raw: {
          date: raw("date"),
          cash: raw("cash"),
          position_value: raw("position_value"),
          equity: raw("equity"),
          peak_equity: raw("peak_equity"),
          drawdown: raw("drawdown"),
        },
      };
    });
  }

  function dateLabel(seconds: number): string {
    const text = formatEpochSeconds(seconds);
    return text.length >= 10 ? text.slice(0, 10) : text;
  }

  function positionLabel(value: number): string {
    return formatCurrency(value);
  }
</script>

<section class="stack tight" data-testid="portfolio-equity">
  <div class="row">
    <h4>Equity and exposure</h4>
    {#if points.length > 0}
      <span class="badge">{points.length} published point{points.length === 1 ? "" : "s"}</span>
    {/if}
  </div>
  <p class="muted small">
    Drawn from the published <span class="mono">portfolio/equity.csv</span> rows.
    The line is equity, the faint line is peak equity, and the lower area is the
    published position value. No return, drawdown, or exposure ratio is computed
    here.
  </p>

  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {:else if loading && points.length === 0}
    <div class="notice">Reading the published equity rows…</div>
  {:else if points.length === 0}
    <div class="notice">The stage published no equity rows.</div>
  {:else}
    <div class="chart">
      <svg
        viewBox={`0 0 ${WIDTH} ${HEIGHT}`}
        role="img"
        aria-label="Published equity, peak equity, and position value"
        data-testid="portfolio-equity-svg"
      >
        <line class="grid" x1={LEFT} y1={TOP} x2={WIDTH - RIGHT} y2={TOP} />
        <line class="grid" x1={LEFT} y1={(TOP + EQUITY_BOTTOM) / 2} x2={WIDTH - RIGHT} y2={(TOP + EQUITY_BOTTOM) / 2} />
        <line class="grid" x1={LEFT} y1={EQUITY_BOTTOM} x2={WIDTH - RIGHT} y2={EQUITY_BOTTOM} />
        <line class="axis" x1={LEFT} y1={EXPOSURE_BOTTOM} x2={WIDTH - RIGHT} y2={EXPOSURE_BOTTOM} />
        <line class="zero" x1={LEFT} y1={exposureScale.zero} x2={WIDTH - RIGHT} y2={exposureScale.zero} />

        <path class="peak" d={peakPath} />
        <path class="equity" d={equityPath} data-testid="portfolio-equity-line" />
        <path class="exposure" d={exposureArea} data-testid="portfolio-exposure-area" />

        {#each points as point, index (index)}
          <circle class="point" cx={x(index)} cy={equityScale.y(point.equity)} r="1.8">
            <title>
              {`${formatEpochSeconds(point.date)} · equity ${formatCurrency(point.equity)} · position ${positionLabel(point.position)} · drawdown ${formatPercent(point.drawdown)}`}
            </title>
          </circle>
        {/each}

        <text class="label" x={LEFT} y={TOP - 8}>{formatCurrency(equityScale.max)}</text>
        <text class="label" x={LEFT} y={EQUITY_BOTTOM + 14}>{formatCurrency(equityScale.min)}</text>
        <text class="label" x={LEFT} y={EXPOSURE_TOP - 8}>Position value</text>
        <text class="label" x={LEFT} y={EXPOSURE_BOTTOM + 14}>{positionLabel(exposureScale.min)}</text>
        <text class="label end" x={WIDTH - RIGHT} y={EXPOSURE_BOTTOM + 14}>{positionLabel(exposureScale.max)}</text>
        <text class="label" x={LEFT} y={HEIGHT - 4}>{dateLabel(first?.date ?? 0)}</text>
        <text class="label end" x={WIDTH - RIGHT} y={HEIGHT - 4}>{dateLabel(last?.date ?? 0)}</text>
      </svg>

      <div class="legend">
        <span><i class="line equity"></i> equity</span>
        <span><i class="line peak"></i> peak equity</span>
        <span><i class="swatch exposure"></i> position value</span>
      </div>

      {#if first !== null && last !== null}
        <p class="muted small">
          First published point {formatEpochSeconds(first.date)}: equity
          <span class="mono">{formatCurrency(first.equity)}</span>.
          Last published point {formatEpochSeconds(last.date)}: equity
          <span class="mono">{formatCurrency(last.equity)}</span>.
        </p>
      {/if}

      <details class="published-rows">
        <summary>Published equity rows</summary>
        <div class="table-scroll">
          <table>
            <thead>
              <tr>
                <th scope="col">Date (UTC)</th>
                <th scope="col" class="num">Cash</th>
                <th scope="col" class="num">Position value</th>
                <th scope="col" class="num">Equity</th>
                <th scope="col" class="num">Peak equity</th>
                <th scope="col" class="num">Drawdown</th>
              </tr>
            </thead>
            <tbody>
              {#each points as point, index (index)}
                <tr>
                  <td data-field={`equity.${index}.date`} data-value={JSON.stringify(point.raw.date)}>
                    {formatEpochSeconds(point.date)}
                  </td>
                  <td class="num" data-field={`equity.${index}.cash`} data-value={JSON.stringify(point.raw.cash)}>
                    {formatCurrency(point.cash)}
                  </td>
                  <td class="num" data-field={`equity.${index}.position_value`} data-value={JSON.stringify(point.raw.position_value)}>
                    {positionLabel(point.position)}
                  </td>
                  <td class="num" data-field={`equity.${index}.equity`} data-value={JSON.stringify(point.raw.equity)}>
                    {formatCurrency(point.equity)}
                  </td>
                  <td class="num" data-field={`equity.${index}.peak_equity`} data-value={JSON.stringify(point.raw.peak_equity)}>
                    {formatCurrency(point.peak)}
                  </td>
                  <td class="num" data-field={`equity.${index}.drawdown`} data-value={JSON.stringify(point.raw.drawdown)}>
                    {formatPercent(point.drawdown)}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </details>
    </div>
  {/if}
</section>

<style>
  .chart {
    display: grid;
    gap: var(--space-2);
    overflow-x: auto;
  }

  svg {
    width: 100%;
    height: auto;
    background: var(--chart-surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-3);
  }

  @media (max-width: 760px) {
    svg { min-width: 36rem; }
  }

  .grid { stroke: var(--chart-grid); stroke-width: 1; }
  .axis { stroke: var(--line-strong); stroke-width: 1; }
  .zero { stroke: var(--chart-axis); stroke-width: 1; stroke-dasharray: 3 3; }
  .peak { fill: none; stroke: var(--chart-axis); stroke-width: 1; stroke-dasharray: 4 4; }
  .equity { fill: none; stroke: var(--chart-equity); stroke-width: 2; }
  .exposure { fill: var(--chart-band); stroke: var(--chart-signal); stroke-width: 1.2; }
  .point { fill: var(--chart-equity); }
  .label {
    fill: var(--chart-axis);
    font-size: 11px;
    font-family: var(--mono);
  }
  .label.end { text-anchor: end; }
  .legend {
    display: flex;
    gap: var(--space-4);
    flex-wrap: wrap;
    color: var(--muted);
    font-size: var(--text-xs);
  }
  .line, .swatch {
    display: inline-block;
    width: 1.2rem;
    height: 0.15rem;
    margin-right: var(--space-1);
    vertical-align: middle;
  }
  .line.equity { background: var(--chart-equity); }
  .line.peak { background: var(--chart-axis); }
  .swatch { height: 0.5rem; background: var(--chart-band); border: 1px solid var(--chart-signal); }
  .published-rows summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-sm);
    padding: var(--space-1) 0;
  }
</style>
