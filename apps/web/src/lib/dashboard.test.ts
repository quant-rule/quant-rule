import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import {
  METRIC_GROUPS,
  NOT_PUBLISHED,
  buildRunContext,
  formatMetric,
  publishedValue,
} from "./dashboard";
import { METRIC_HEADLINE } from "./docs";
import type { AnalysisMetric, RunAnalysis } from "./types";

const ANALYSIS = JSON.parse(
  readFileSync(new URL("../../../../tests/fixtures/client-parity/analysis.json", import.meta.url), "utf8"),
) as RunAnalysis;

describe("dashboard metric groups", () => {
  it("covers every headline metric exactly once", () => {
    const grouped = METRIC_GROUPS.flatMap((group) => group.ids);
    expect(grouped.length).toBe(METRIC_HEADLINE.length);
    expect(new Set(grouped).size).toBe(grouped.length);
    expect([...grouped].sort()).toEqual([...METRIC_HEADLINE].sort());
  });
});

describe("shared metric formatting", () => {
  it("keeps published precision and null semantics", () => {
    const ratio = { ...ANALYSIS.metrics[0]!, id: "profit_factor", value: 1.82, unit: "ratio" } as AnalysisMetric;
    expect(formatMetric(ratio)).toBe("1.820");
    expect(formatMetric({ ...ratio, value: 1.2 })).toBe("1.200");
    expect(formatMetric({ ...ratio, value: null, status: "unavailable", reason: "not_published" })).toBe("—");
    const count = { ...ratio, unit: "count", value: 142 } as AnalysisMetric;
    expect(formatMetric(count)).toBe("142");
    const fraction = { ...ratio, unit: "fraction", value: 0.124 } as AnalysisMetric;
    expect(formatMetric(fraction)).toBe("12.40%");
  });

  it("matches the cross-client metric formatting fixture", () => {
    const fixture = JSON.parse(
      readFileSync(new URL("../../../../tests/fixtures/client-parity/metric-format.json", import.meta.url), "utf8"),
    ) as { id: string; unit: string; value: number | null; expected: string }[];
    const base = ANALYSIS.metrics[0]!;
    for (const row of fixture) {
      const metric = { ...base, id: row.id, value: row.value, unit: row.unit } as AnalysisMetric;
      expect(formatMetric(metric)).toBe(row.expected);
    }
  });
});

describe("run context", () => {
  it("reads only explicit published fields", () => {
    expect(publishedValue({ data: { instrument: "BTCUSDT" } }, ["data", "instrument"])).toBe("BTCUSDT");
    expect(publishedValue({ data: {} }, ["data", "instrument"])).toBeNull();
    expect(publishedValue({ data: { instrument: 42 } }, ["data", "instrument"])).toBe("42");
    expect(publishedValue(null, ["data"])).toBeNull();
  });

  it("keeps missing context explicit instead of inferring", () => {
    const context = buildRunContext({
      runId: "sha256:run",
      status: "succeeded",
      configId: "cfg_abc",
      dataVersion: "sha256:data",
      detail: null,
      analysis: ANALYSIS,
      config: null,
    });
    expect(context.period).toContain("2025-01-01");
    expect(context.sample).toContain("142 closed trades");
    expect(context.instrument).toBe(NOT_PUBLISHED);
    expect(context.timeframe).toBe(NOT_PUBLISHED);
    expect(context.model).toBe(NOT_PUBLISHED);
    expect(context.assumptionSummary).toContain("rf 0.00%");
  });

  it("reports published config context when present", () => {
    const context = buildRunContext({
      runId: "sha256:run",
      status: "succeeded",
      configId: "cfg_abc",
      dataVersion: "sha256:data",
      detail: null,
      analysis: ANALYSIS,
      config: {
        summary: { config_id: "cfg_abc", name: "run.json", origin: "repository", valid: true, message: null, config_hash: null },
        created_at: "2025-01-01T00:00:00Z",
        run: {},
        data: { instrument: "BTCUSDT" },
        model: {},
        execution: { fill_timeframe: "5m" },
        portfolio: { policy_id: "policy-a" },
        strategy: { strategy_id: "strategy:trend@2025-01-01", execution_timeframe: "5m" },
        references: [],
      },
    });
    expect(context.instrument).toBe("BTCUSDT");
    expect(context.timeframe).toBe("5m");
    expect(context.strategy).toBe("strategy:trend@2025-01-01");
    expect(context.portfolio).toBe("policy-a");
  });
});
