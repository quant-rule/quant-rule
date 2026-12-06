/**
 * Deterministic run-chart geometry.
 *
 * The chart is presentation over the published equity and trades series: points
 * are mapped to two fixed viewBox panels with fixed precision, and trade
 * markers use the nearest published equity point. The equity panel and the
 * underwater (drawdown) panel each own their plot area and y-scale, so one
 * value is never read against another panel's axis. No chart library, clock, or
 * random source is involved, so the same series renders the same path bytes.
 */

import { formatCurrency, formatPercent, formatTimestamp } from "./format";
import type { RunEquityPoint, RunTrade } from "./types";

export const CHART_WIDTH = 800;
/** The equity panel's local height, including its date axis. */
export const CHART_HEIGHT = 260;
/** The drawdown panel's local height, including its date axis. */
export const DRAWDOWN_HEIGHT = 150;
/** The rendered viewBox width; the panel group is inset for the y labels. */
export const CHART_VIEW_WIDTH = 880;
/** The rendered viewBox height; both panels and the legend fit inside it. */
export const CHART_VIEW_HEIGHT = 530;
/** The rendered x offset of both panel groups. */
export const CHART_LEFT_INSET = 64;

const PAD = 24;
const PLOT_TOP = 24;
const PLOT_BOTTOM = 236;
const DRAWDOWN_TOP = 24;
const DRAWDOWN_BOTTOM = 108;

export interface ChartPoint {
  readonly date: string;
  readonly x: number;
  readonly y: number;
  readonly equity: number;
  readonly drawdown: number;
}

export interface ChartMarker {
  readonly key: string;
  readonly tradeId: number;
  readonly kind: "entry" | "exit";
  readonly x: number;
  readonly y: number;
  readonly trade: RunTrade;
  /** A self-contained accessible name for the marker. */
  readonly label: string;
}

export interface ChartTick {
  readonly key: string;
  readonly value: number;
  readonly y: number;
  readonly label: string;
}

export interface DateTick {
  readonly key: string;
  readonly x: number;
  readonly label: string;
}

export interface ChartGeometry {
  readonly points: ChartPoint[];
  readonly equityPath: string;
  readonly drawdownPath: string;
  readonly markers: ChartMarker[];
  readonly minEquity: number;
  readonly maxEquity: number;
  readonly maxDrawdown: number;
  /** The drawdown axis top, a published maximum or a stable fallback. */
  readonly drawdownMax: number;
  readonly equityTicks: ChartTick[];
  readonly drawdownTicks: ChartTick[];
  readonly dateTicks: DateTick[];
}

function fixed(value: number): string {
  return value.toFixed(2);
}

function path(points: readonly ChartPoint[], y: (point: ChartPoint) => number): string {
  return points
    .map((point, index) => `${index === 0 ? "M" : "L"}${fixed(point.x)} ${fixed(y(point))}`)
    .join(" ");
}

function nearest(points: readonly ChartPoint[], iso: string): ChartPoint | null {
  if (points.length === 0) {
    return null;
  }
  const at = Date.parse(iso);
  if (!Number.isFinite(at)) {
    return points[0] ?? null;
  }
  let best = points[0]!;
  let distance = Math.abs(Date.parse(best.date) - at);
  for (const point of points.slice(1)) {
    const next = Math.abs(Date.parse(point.date) - at);
    if (next < distance) {
      best = point;
      distance = next;
    }
  }
  return best;
}

/** The date axis label; the time of day is not part of the axis. */
function dateLabel(iso: string): string {
  const match = /^(\d{4}-\d{2}-\d{2})/.exec(iso);
  return match?.[1] ?? iso;
}

/**
 * Map the ordered points onto the plot's x range.
 *
 * A real timestamp range gives a true date axis, so an uneven gap is visible.
 * When the dates are missing, equal or unparsable, the fallback keeps the
 * series evenly spaced rather than inventing a time.
 */
function xPositions(ordered: readonly RunEquityPoint[]): number[] {
  if (ordered.length === 0) {
    return [];
  }
  if (ordered.length === 1) {
    return [CHART_WIDTH / 2];
  }
  const times = ordered.map((point) => Date.parse(point.date));
  const valid = times.every((value) => Number.isFinite(value));
  const first = times[0]!;
  const last = times[times.length - 1]!;
  if (valid && last > first) {
    return times.map(
      (value) => PAD + ((value - first) / (last - first)) * (CHART_WIDTH - PAD * 2),
    );
  }
  return ordered.map(
    (_point, index) => PAD + (index * (CHART_WIDTH - PAD * 2)) / (ordered.length - 1),
  );
}

function dateTicks(ordered: readonly RunEquityPoint[], positions: readonly number[]): DateTick[] {
  if (ordered.length === 0) {
    return [];
  }
  const wanted = Math.min(5, ordered.length);
  const indices = new Set<number>();
  if (wanted === 1) {
    indices.add(0);
  } else {
    for (let index = 0; index < wanted; index += 1) {
      indices.add(Math.round((index * (ordered.length - 1)) / (wanted - 1)));
    }
  }
  return [...indices]
    .sort((left, right) => left - right)
    .map((index) => {
      const point = ordered[index]!;
      return {
        key: `date-${index}`,
        x: positions[index]!,
        label: dateLabel(point.date),
      };
    });
}

/** Build the deterministic geometry for one run. */
export function chartGeometry(
  equityPoints: readonly RunEquityPoint[],
  trades: readonly RunTrade[],
): ChartGeometry {
  const ordered = [...equityPoints].sort((left, right) =>
    left.date < right.date ? -1 : left.date > right.date ? 1 : 0,
  );
  const positions = xPositions(ordered);
  let minEquity = Number.POSITIVE_INFINITY;
  let maxEquity = Number.NEGATIVE_INFINITY;
  let maxDrawdown = 0;
  for (const point of ordered) {
    minEquity = Math.min(minEquity, point.equity);
    maxEquity = Math.max(maxEquity, point.equity);
    maxDrawdown = Math.max(maxDrawdown, Math.abs(point.drawdown));
  }
  if (ordered.length === 0) {
    minEquity = 0;
    maxEquity = 1;
  }
  const span = maxEquity - minEquity;
  const drawdownMax = maxDrawdown > 0 ? maxDrawdown : 0.01;
  const points: ChartPoint[] = ordered.map((point, index) => {
    const x = positions[index] ?? CHART_WIDTH / 2;
    const y =
      PAD +
      (span === 0 ? 0.5 : (maxEquity - point.equity) / span) * (PLOT_BOTTOM - PLOT_TOP);
    return {
      date: point.date,
      x,
      y,
      equity: point.equity,
      drawdown: point.drawdown,
    };
  });

  const equityTicks: ChartTick[] = [];
  if (span === 0) {
    equityTicks.push({
      key: "equity-0",
      value: maxEquity,
      y: PLOT_TOP + (PLOT_BOTTOM - PLOT_TOP) / 2,
      label: formatCurrency(maxEquity),
    });
  } else {
    for (let index = 0; index < 5; index += 1) {
      const share = index / 4;
      const value = maxEquity - span * share;
      equityTicks.push({
        key: `equity-${index}`,
        value,
        y: PLOT_TOP + share * (PLOT_BOTTOM - PLOT_TOP),
        label: formatCurrency(value),
      });
    }
  }

  const drawdownTicks: ChartTick[] = [];
  if (maxDrawdown === 0) {
    drawdownTicks.push({
      key: "drawdown-0",
      value: 0,
      y: DRAWDOWN_TOP,
      label: formatPercent(0),
    });
  } else {
    for (let index = 0; index < 3; index += 1) {
      const share = index / 2;
      const value = drawdownMax * share;
      drawdownTicks.push({
        key: `drawdown-${index}`,
        value,
        y: DRAWDOWN_TOP + share * (DRAWDOWN_BOTTOM - DRAWDOWN_TOP),
        label: formatPercent(value),
      });
    }
  }

  const drawdownY = (point: ChartPoint): number =>
    DRAWDOWN_TOP +
    (Math.min(Math.abs(point.drawdown), drawdownMax) / drawdownMax) *
      (DRAWDOWN_BOTTOM - DRAWDOWN_TOP);

  const markers: ChartMarker[] = [];
  for (const trade of trades) {
    for (const kind of ["entry", "exit"] as const) {
      const point = nearest(points, kind === "entry" ? trade.entry_time : trade.exit_time);
      if (point === null) {
        continue;
      }
      const time = kind === "entry" ? trade.entry_time : trade.exit_time;
      const price = kind === "entry" ? trade.entry_price : trade.exit_price;
      markers.push({
        key: `${trade.trade_id}-${kind}`,
        tradeId: trade.trade_id,
        kind,
        x: point.x,
        y: point.y,
        trade,
        label: `Trade ${trade.trade_id} ${kind} · ${trade.side} · ${formatTimestamp(time)} · ${formatCurrency(price)}`,
      });
    }
  }
  // Tab order follows the time axis, then trade id, then entry before exit, so
  // the keyboard walk reads the same left-to-right story as the plot.
  markers.sort((left, right) => {
    if (left.x !== right.x) return left.x - right.x;
    if (left.tradeId !== right.tradeId) return left.tradeId - right.tradeId;
    if (left.kind === right.kind) return left.key < right.key ? -1 : left.key > right.key ? 1 : 0;
    return left.kind === "entry" ? -1 : 1;
  });

  return {
    points,
    equityPath: path(points, (point) => point.y),
    drawdownPath: path(points, drawdownY),
    markers,
    minEquity,
    maxEquity,
    maxDrawdown,
    drawdownMax,
    equityTicks,
    drawdownTicks,
    dateTicks: dateTicks(ordered, positions),
  };
}

/** Download the rendered SVG exactly as shown, with its visual style inlined. */
export function downloadChart(svg: SVGSVGElement, runId: string): void {
  const bytes = new XMLSerializer().serializeToString(standaloneChart(svg));
  const blob = new Blob([bytes], { type: "image/svg+xml;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = `run-${runId.slice(-12)}-chart.svg`;
  link.style.display = "none";
  document.body.append(link);
  link.click();
  link.remove();
  URL.revokeObjectURL(url);
}

/** The visual properties a standalone export must carry itself. */
const EXPORT_STYLES = [
  "fill",
  "stroke",
  "stroke-width",
  "stroke-dasharray",
  "font-family",
  "font-size",
  "font-weight",
  "text-anchor",
  "opacity",
  "background-color",
] as const;

/**
 * Copy the rendered styles into the exported tree.
 *
 * The chart's colours and type live in the application token sheet, which is
 * not part of an exported file. Inlining the computed values keeps the title,
 * legend, axes, and marks readable when the SVG is opened on its own, while the
 * source still declares roles through the token sheet.
 */
function standaloneChart(svg: SVGSVGElement): SVGSVGElement {
  const clone = svg.cloneNode(true) as SVGSVGElement;
  const originals = [svg, ...svg.querySelectorAll("*")];
  const copies = [clone, ...clone.querySelectorAll("*")];
  for (let index = 0; index < originals.length; index += 1) {
    const original = originals[index];
    const copy = copies[index];
    if (original === undefined || copy === undefined) {
      continue;
    }
    const computed = window.getComputedStyle(original);
    const declarations: string[] = [];
    for (const property of EXPORT_STYLES) {
      const value = computed.getPropertyValue(property).trim();
      if (value !== "") {
        declarations.push(`${property}:${value}`);
      }
    }
    if (declarations.length > 0) {
      copy.setAttribute("style", declarations.join(";"));
    }
  }
  clone.setAttribute("xmlns", "http://www.w3.org/2000/svg");
  clone.setAttribute("width", String(CHART_VIEW_WIDTH));
  clone.setAttribute("height", String(CHART_VIEW_HEIGHT));
  return clone;
}
