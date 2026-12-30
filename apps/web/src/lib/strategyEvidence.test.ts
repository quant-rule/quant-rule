import { describe, expect, it } from "bun:test";

import { evidenceLines, stateFieldLabel } from "./strategyEvidence";

describe("strategy evidence state labels", () => {
  it("maps a published state field and code through the generated table", () => {
    const lines = evidenceLines([
      { kind: "state", field: "ema_stack", value: 1 },
      { kind: "state", field: "rsi_zone", value: -1 },
      { kind: "state", field: "fib_leg_state", value: 2 },
    ]);
    expect(lines[0]?.text).toContain("ema_stack = bull");
    expect(lines[0]?.text).not.toContain("ema_stack = 1");
    expect(lines[1]?.text).toContain("rsi_zone = oversold");
    expect(lines[2]?.text).toContain("fib_leg_state = invalidated");
    expect(lines[0]?.raw).toEqual({
      kind: "state",
      field: "ema_stack",
      value: 1,
    });
  });

  it("maps every published server state field", () => {
    const cases: Array<[string, number, string]> = [
      ["macd_state", 1, "bullish"],
      ["macd_histogram_state", -1, "negative"],
      ["adx_regime", 1, "at or above threshold"],
      ["adx_slope", 0, "flat"],
      ["di_state", 1, "plus dominant"],
      ["rvol_regime", -1, "low"],
      ["vol_regime", 2, "expanded"],
      ["structure_state", -1, "bearish"],
      ["progression_stage", 3, "50-75%"],
      ["progression_leg_direction", 1, "up"],
    ];
    for (const [field, value, word] of cases) {
      expect(stateFieldLabel(field, value)).toBe(word);
    }
  });

  it("renders an unknown code or field as unknown(<code>)", () => {
    expect(stateFieldLabel("ema_stack", 9)).toBe("unknown(9)");
    expect(stateFieldLabel("unlisted_state", 4)).toBe("unknown(4)");
    expect(stateFieldLabel("ema_stack", null)).toBe("—");
    const lines = evidenceLines([
      { kind: "state", field: "ema_stack", value: 9 },
    ]);
    expect(lines[0]?.text).toContain("ema_stack = unknown(9)");
  });
});
