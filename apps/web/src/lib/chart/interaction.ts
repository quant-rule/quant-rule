/**
 * Pure helpers for chart window and keyboard interaction.
 *
 * They translate pointer or key input into a chart bar without touching state
 * or the DOM; the chart component owns focus and the selected bar.
 */

import type { ChartSeries } from "./types";

/** Whether the keyboard event came from an editable control. */
export function isTypingTarget(target: EventTarget | null): boolean {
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

/** The bar a navigation key moves to, or null for an unrelated key. */
export function chartKeyBar(key: string, current: number, barCount: number): number | null {
  switch (key) {
    case "ArrowLeft":
      return Math.max(0, current - 1);
    case "ArrowRight":
      return Math.min(barCount - 1, current + 1);
    case "PageUp":
      return Math.max(0, current - 10);
    case "PageDown":
      return Math.min(barCount - 1, current + 10);
    case "Home":
      return 0;
    case "End":
      return barCount - 1;
    default:
      return null;
  }
}

/** Map a window bar into the displayed candle slice, or null when outside. */
export function sliceIndexForWindowBar(series: ChartSeries, bar: number): number | null {
  if (!Number.isInteger(bar)) {
    return null;
  }
  const index = series.marking_offset + (bar - series.window_bar_offset);
  if (!Number.isInteger(index) || index < 0 || index >= series.candles.length) {
    return null;
  }
  return index;
}

/** The markable window bar for one slice index, or null for context/no bar. */
export function markableWindowBar(series: ChartSeries, index: number | null): number | null {
  if (index === null) {
    return null;
  }
  const candle = series.candles[index];
  return candle?.markable === true && candle.window_bar !== null
    ? candle.window_bar
    : null;
}
