/**
 * One presentation formatter for every published value.
 *
 * The model publishes numbers; the client maps them to text. A value without a
 * contract format is still a number of a known type, so the fallback is chosen
 * from the type — an integer stays an integer, a ratio keeps enough digits to
 * be read, and a timestamp is rendered as UTC. The client never computes a
 * metric; it only chooses how to print one.
 */

import type { FieldSpec } from "./generated/contract";

/** Group the integer part with thousands separators, keeping the sign. */
function withGrouping(value: number, digits: number, trim: boolean): string {
  const fixed = Math.abs(value).toFixed(digits);
  let [whole = "0", fraction] = fixed.split(".");
  if (trim && fraction !== undefined) fraction = fraction.replace(/0+$/, "");
  const wholeText = whole.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  const body = fraction === undefined || fraction === "" ? wholeText : `${wholeText}.${fraction}`;
  return value < 0 ? `-${body}` : body;
}

function signed(value: number, digits: number): string {
  const text = Math.abs(value).toFixed(digits);
  return value < 0 ? `-${text}` : `+${text}`;
}

/** A whole count, grouped; a missing value is an em dash. */
export function formatInteger(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  return withGrouping(Math.trunc(number), 0, false);
}

/** A decimal with at most `digits` places, trailing zeros removed. */
export function formatDecimal(value: unknown, digits = 4): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  return withGrouping(number, digits, true);
}

/** A fraction rendered as a percentage. */
export function formatPercent(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  return `${(number * 100).toFixed(2)}%`;
}

/** A currency amount with two decimals and no symbol. */
export function formatCurrency(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  return withGrouping(number, 2, false);
}

/** Basis points with two decimals. */
export function formatBps(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  return `${number.toFixed(2)} bps`;
}

/** A multiple of risk, with two decimals. */
export function formatR(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  return `${number.toFixed(2)}R`;
}

/** A signed amount with an explicit sign. */
export function formatSigned(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  return signed(number, 2);
}

/** Milliseconds as seconds or minutes. */
export function formatDuration(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  const seconds = number / 1_000;
  if (seconds < 60) return `${seconds.toFixed(1)}s`;
  const minutes = Math.floor(seconds / 60);
  return `${minutes}m ${Math.round(seconds % 60)}s`;
}

const MONTHS = [
  "Jan", "Feb", "Mar", "Apr", "May", "Jun",
  "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
] as const;

/** An RFC 3339 timestamp as `YYYY-MM-DD HH:MM:SSZ`, or the original text. */
export function formatTimestamp(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const text = String(value);
  const match = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})/.exec(text);
  if (match === null) return text;
  const [, year, month, day, hour, minute, second] = match;
  return `${year}-${month}-${day} ${hour}:${minute}:${second}Z`;
}

/** A Unix second count as a UTC timestamp. */
export function formatEpochSeconds(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  try {
    return formatTimestamp(new Date(number * 1_000).toISOString());
  } catch {
    return String(value);
  }
}

/** A Unix millisecond count as a UTC timestamp. */
export function formatEpochMillis(value: unknown): string {
  if (value === null || value === undefined) return "—";
  const number = Number(value);
  if (!Number.isFinite(number)) return String(value);
  try {
    return formatTimestamp(new Date(number).toISOString());
  } catch {
    return String(value);
  }
}

/** A calendar month as `YYYY-MM`. */
export function formatMonth(year: unknown, month: unknown): string {
  const index = Number(month) - 1;
  const name = MONTHS[index] ?? String(month);
  return `${String(year)}-${name}`;
}

/** Format one value from its contract format, falling back to its type. */
export function formatField(field: FieldSpec, value: unknown): string {
  if (value === null || value === undefined) return "—";
  switch (field.format) {
    case "percent":
      return formatPercent(value);
    case "currency":
      return formatCurrency(value);
    case "bps":
      return formatBps(value);
    case "r":
      return formatR(value);
    case "duration":
      return formatDuration(value);
    case "signed":
      return formatSigned(value);
    case "rfc3339":
      return formatTimestamp(value);
    case "date":
      return formatTimestamp(value);
    default:
      break;
  }
  if (field.type === "integer") return formatInteger(value);
  if (field.type === "number") return formatDecimal(value);
  return String(value);
}
