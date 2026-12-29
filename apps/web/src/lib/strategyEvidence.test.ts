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
