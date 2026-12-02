import { describe, expect, it } from "bun:test";
import { chartGeometry } from "./chart";
import type { RunEquityPoint, RunTrade } from "./types";

const EQUITY: RunEquityPoint[] = [
  { date: "2023-11-13T00:00:00Z", cash: 9000, position_value: 1000, equity: 10000, peak_equity: 10000, drawdown: 0 },
  { date: "2023-11-14T00:00:00Z", cash: 9200, position_value: 1100, equity: 10300, peak_equity: 10300, drawdown: 0 },
  { date: "2023-11-15T00:00:00Z", cash: 9100, position_value: 900, equity: 10000, peak_equity: 10300, drawdown: 0.03 },
];

const TRADE: RunTrade = {
  trade_id: 1,
  side: "long",
  quantity: 2,
  entry_bar: 10,
  entry_time: "2023-11-14T00:00:00Z",
  entry_price: 100,
  exit_bar: 20,
  exit_time: "2023-11-15T00:00:00Z",
  exit_price: 110,
  gross_pnl: 20,
  execution_fees: 1,
  commission: 2,
  funding: 0.5,
  net_pnl: 16.5,
  return_fraction: 0.00165,
  hold_bars: 10,
  exit_reason: "target",
};

describe("deterministic run chart", () => {
  it("renders the same path for the same series", () => {
    const first = chartGeometry(EQUITY, [TRADE]);
    const second = chartGeometry(EQUITY, [TRADE]);
    expect(first.equityPath).toBe(second.equityPath);
    expect(first.drawdownPath).toBe(second.drawdownPath);
    expect(first.equityPath.startsWith("M")).toBe(true);
    expect(first.equityPath).not.toContain("NaN");
  });

  it("places entry and exit markers at the nearest equity point", () => {
    const geometry = chartGeometry(EQUITY, [TRADE]);
    expect(geometry.markers.map((marker) => marker.kind)).toEqual(["entry", "exit"]);
    expect(geometry.markers[0]!.x).toBe(geometry.points[1]!.x);
    expect(geometry.markers[1]!.x).toBe(geometry.points[2]!.x);
  });

  it("handles an absent or single-point series without inventing data", () => {
    expect(chartGeometry([], []).equityPath).toBe("");
    const one = chartGeometry([EQUITY[0]!], []);
    expect(one.equityPath).toBe("M400.00 130.00");
    expect(one.markers).toEqual([]);
  });
});
