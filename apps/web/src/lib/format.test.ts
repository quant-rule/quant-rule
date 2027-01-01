import { describe, expect, it } from "bun:test";

import {
  formatBps,
  formatCurrency,
  formatDecimal,
  formatDuration,
  formatEpochSeconds,
  formatField,
  formatInteger,
  formatMonth,
  formatPercent,
  formatR,
  formatSigned,
  formatTimestamp,
} from "./format";

describe("the published-value formatter", () => {
  it("prints a count as an integer, never six decimals", () => {
    expect(formatInteger(42)).toBe("42");
    expect(formatInteger(1234567)).toBe("1,234,567");
    expect(formatInteger(0)).toBe("0");
    expect(formatInteger(null)).toBe("—");
  });

  it("trims a decimal without losing the value", () => {
    expect(formatDecimal(1.42)).toBe("1.42");
    expect(formatDecimal(0.5)).toBe("0.5");
    expect(formatDecimal(0)).toBe("0");
    expect(formatDecimal(null)).toBe("—");
  });

  it("renders a fraction as a percentage", () => {
    expect(formatPercent(0.5234)).toBe("52.34%");
    expect(formatPercent(0)).toBe("0.00%");
    expect(formatPercent(null)).toBe("—");
  });

  it("renders currency and signed amounts", () => {
    expect(formatCurrency(10000)).toBe("10,000.00");
    expect(formatCurrency(-12.345)).toBe("-12.35");
    expect(formatSigned(1.5)).toBe("+1.50");
    expect(formatSigned(-1.5)).toBe("-1.50");
  });

  it("renders basis points, risk multiples, and durations", () => {
    expect(formatBps(6)).toBe("6.00 bps");
    expect(formatR(2)).toBe("2.00R");
    expect(formatDuration(1200)).toBe("1.2s");
    expect(formatDuration(125000)).toBe("2m 5s");
  });

  it("renders a timestamp as UTC text", () => {
    expect(formatTimestamp("2026-12-06T01:14:07Z")).toBe("2026-12-06 01:14:07Z");
    expect(formatTimestamp("2026-12-06T01:14:07.123Z")).toBe("2026-12-06 01:14:07Z");
    expect(formatEpochSeconds(1704067200)).toBe("2024-01-01 00:00:00Z");
    expect(formatTimestamp(null)).toBe("—");
  });

  it("renders an out-of-range epoch without throwing", () => {
    expect(formatEpochSeconds(1e20)).toBe("100000000000000000000");
  });

  it("renders a calendar month", () => {
    expect(formatMonth(2024, 1)).toBe("2024-Jan");
    expect(formatMonth(2024, 12)).toBe("2024-Dec");
  });

  it("dispatches from the contract format, then from the type", () => {
    const base = { nullable: true, values: [], direction: null, item_view: null, view: null };
    expect(formatField({ ...base, name: "trades", type: "integer", format: null }, 42)).toBe("42");
    expect(formatField({ ...base, name: "ratio", type: "number", format: null }, 0.5)).toBe("0.5");
    expect(formatField({ ...base, name: "win_rate", type: "number", format: "percent" }, 0.5)).toBe("50.00%");
    expect(formatField({ ...base, name: "cash", type: "number", format: "currency" }, 10)).toBe("10.00");
    expect(formatField({ ...base, name: "at", type: "text", format: "rfc3339" }, "2026-12-06T00:00:00Z")).toBe(
      "2026-12-06 00:00:00Z",
    );
  });
});
