import { describe, expect, it } from "bun:test";
import {
  DIVERGENCE_SUBTYPES,
  ELPM_DISTRIBUTION_COVERAGE,
  ELPM_SIDES,
  ELPM_UNAVAILABLE_REASONS,
  EVENTS,
  EVENT_TYPES,
  INDICATORS,
  LEVEL_SUBTYPES,
  ROLES,
  SIGNAL_SUBTYPES,
  SOURCES,
  codeLabel,
  unknownCode,
} from "./labels.generated";

const tables = {
  DIVERGENCE_SUBTYPES,
  ELPM_DISTRIBUTION_COVERAGE,
  ELPM_SIDES,
  ELPM_UNAVAILABLE_REASONS,
  EVENTS,
  EVENT_TYPES,
  INDICATORS,
  LEVEL_SUBTYPES,
  ROLES,
  SIGNAL_SUBTYPES,
  SOURCES,
};

describe("the generated label table", () => {
  it("maps every code to a non-empty word", () => {
    for (const [name, table] of Object.entries(tables)) {
      const entries = Object.entries(table);
      expect(entries.length, name).toBeGreaterThan(0);
      for (const [code, label] of entries) {
        expect(Number.isInteger(Number(code)), `${name} ${code}`).toBe(true);
        expect(Number(code)).toBeGreaterThan(0);
        expect(label.length, `${name} ${code}`).toBeGreaterThan(0);
      }
    }
  });

  it("carries the shared event type, role, and source words", () => {
    expect(EVENT_TYPES[1]).toBe("Level");
    expect(ROLES[1]).toBe("signal");
    expect(SOURCES[4]).toBe("RSI");
  });

  it("carries the price-core event and indicator labels", () => {
    expect(EVENTS[151]).toBe("signal.momentum_zero_cross");
    expect(EVENTS[158]).toBe("signal.risk_regime_change");
    expect(INDICATORS[50]).toBe("Momentum");
    expect(INDICATORS[52]).toBe("Downside risk");
  });

  it("carries the ELPM reason, coverage, and side labels", () => {
    expect(ELPM_UNAVAILABLE_REASONS[1]).toBe("window incomplete");
    expect(ELPM_UNAVAILABLE_REASONS[7]).toBe("conservation mismatch");
    expect(ELPM_DISTRIBUTION_COVERAGE[1]).toBe("complete");
    expect(ELPM_DISTRIBUTION_COVERAGE[2]).toBe("partial");
    expect(ELPM_SIDES[1]).toBe("long");
    expect(ELPM_SIDES[2]).toBe("short");
  });

  it("renders unknown codes through the generated formatter", () => {
    expect(codeLabel(ELPM_SIDES, 1)).toBe("long");
    expect(codeLabel(ELPM_SIDES, 99)).toBe("unknown(99)");
    expect(codeLabel(ELPM_SIDES, null)).toBe("—");
    expect(unknownCode(7)).toBe("unknown(7)");
  });
});
