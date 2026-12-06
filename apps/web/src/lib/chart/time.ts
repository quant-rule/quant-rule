/**
 * The published bar time, when the series carries one.
 *
 * The simulation series publishes numbers and codes; a bar time is a
 * presentation coordinate, not a reading. The server may add it as an RFC 3339
 * string (`time` or `bar_time`) or as Unix seconds (`timestamp`). A series
 * without a time keeps its bar index as the horizontal coordinate, and the
 * chart says so rather than inventing a calendar date.
 */

import { formatEpochSeconds, formatTimestamp } from "../format";

/** The optional time fields a published candle may carry. */
export interface BarTimeSource {
  time?: string | number | null;
  time_utc?: string | number | null;
  bar_time?: string | number | null;
  timestamp?: string | number | null;
}

function isoText(value: unknown): string | null {
  if (typeof value !== "string" || value.trim() === "") {
    return null;
  }
  const text = value.trim();
  // Some services serialize an epoch second as a string. Treat it as the
  // same published instant, not as a calendar date literal.
  if (/^\d+(\.\d+)?$/.test(text)) {
    return fromEpoch(Number(text));
  }
  return text;
}

function fromEpoch(value: number): string | null {
  if (!Number.isFinite(value)) {
    return null;
  }
  // The bundle publishes Unix seconds. A millisecond value is still a
  // published instant; converting it for display is not a measurement.
  const milliseconds = Math.abs(value) >= 100_000_000_000 ? value : value * 1_000;
  try {
    return new Date(milliseconds).toISOString();
  } catch {
    return null;
  }
}

/** The bar open time as RFC 3339 UTC, or null when the series omits it. */
export function candleTime(candle: BarTimeSource | null | undefined): string | null {
  if (candle === null || candle === undefined) {
    return null;
  }
  const text =
    isoText(candle.time) ??
    isoText(candle.time_utc) ??
    isoText(candle.bar_time) ??
    isoText(candle.timestamp);
  if (text !== null) {
    return text;
  }
  for (const value of [candle.time, candle.time_utc, candle.bar_time, candle.timestamp]) {
    if (typeof value === "number") {
      const instant = fromEpoch(value);
      if (instant !== null) {
        return instant;
      }
    }
  }
  return null;
}

/** The crosshair timestamp with its UTC date and time. */
export function timeText(candle: BarTimeSource | null | undefined): string {
  const time = candleTime(candle);
  return time === null ? "time unavailable" : formatTimestamp(time);
}

/** The date-only axis label for a published instant. */
export function dateLabel(iso: string): string {
  return formatTimestamp(iso).slice(0, 10);
}

/** A Unix second count rendered as a UTC timestamp, when a mark supplies one. */
export function markTime(iso: string | undefined): string | null {
  if (iso === undefined || iso.trim() === "") {
    return null;
  }
  return iso;
}

/** A published instant rendered with its UTC time, for a tooltip. */
export function epochTimeText(seconds: number): string {
  return formatEpochSeconds(seconds);
}
