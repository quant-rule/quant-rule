/**
 * Deterministic run-chart geometry.
 *
 * The chart is presentation over the published equity and trades series: points
 * are mapped to a fixed viewBox with fixed precision, and trade markers use the
 * nearest published equity point. No chart library, clock, or random source is
 * involved, so the same series renders the same path bytes.
 */

import type { RunEquityPoint, RunTrade } from "./types";

export const CHART_WIDTH = 800;
export const CHART_HEIGHT = 260;
const PAD = 24;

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
}

export interface ChartGeometry {
  readonly points: ChartPoint[];
  readonly equityPath: string;
  readonly drawdownPath: string;
  readonly markers: ChartMarker[];
  readonly minEquity: number;
  readonly maxEquity: number;
  readonly maxDrawdown: number;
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

/** Build the deterministic geometry for one run. */
export function chartGeometry(
  equityPoints: readonly RunEquityPoint[],
  trades: readonly RunTrade[],
): ChartGeometry {
  const ordered = [...equityPoints].sort((left, right) => left.date.localeCompare(right.date));
  const minEquity = ordered.length === 0 ? 0 : Math.min(...ordered.map((point) => point.equity));
  const maxEquity = ordered.length === 0 ? 1 : Math.max(...ordered.map((point) => point.equity));
  const span = maxEquity - minEquity;
  const maxDrawdown = Math.max(0, ...ordered.map((point) => Math.abs(point.drawdown)));
  const points: ChartPoint[] = ordered.map((point, index) => {
    const x =
      ordered.length === 1
        ? CHART_WIDTH / 2
        : PAD + (index * (CHART_WIDTH - PAD * 2)) / (ordered.length - 1);
    const y =
      PAD +
      (span === 0 ? 0.5 : (maxEquity - point.equity) / span) * (CHART_HEIGHT - PAD * 2);
    return {
      date: point.date,
      x,
      y,
      equity: point.equity,
      drawdown: point.drawdown,
    };
  });
  const drawdownY = (point: ChartPoint): number =>
    maxDrawdown === 0
      ? CHART_HEIGHT - PAD
      : PAD + (Math.abs(point.drawdown) / maxDrawdown) * (CHART_HEIGHT - PAD * 2);
  const markers: ChartMarker[] = [];
  for (const trade of trades) {
    for (const kind of ["entry", "exit"] as const) {
      const point = nearest(points, kind === "entry" ? trade.entry_time : trade.exit_time);
      if (point === null) {
        continue;
      }
      markers.push({
        key: `${trade.trade_id}-${kind}`,
        tradeId: trade.trade_id,
        kind,
        x: point.x,
        y: point.y,
        trade,
      });
    }
  }
  markers.sort((left, right) => left.key.localeCompare(right.key));
  return {
    points,
    equityPath: path(points, (point) => point.y),
    drawdownPath: path(points, drawdownY),
    markers,
    minEquity,
    maxEquity,
    maxDrawdown,
  };
}

/** Download the rendered SVG exactly as shown. */
export function downloadChart(svg: SVGSVGElement, runId: string): void {
  const bytes = new XMLSerializer().serializeToString(svg);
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
