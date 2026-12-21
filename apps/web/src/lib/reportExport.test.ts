import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { reportCsv, reportMarkdown } from "./reportExport";
import type { RunReport } from "./types";

const REPORT_URL = new URL(
  "../../../../tests/fixtures/report-export/report.json",
  import.meta.url,
);
const MARKDOWN_URL = new URL(
  "../../../../tests/fixtures/report-export/report.md",
  import.meta.url,
);
const SHARED_REPORT = JSON.parse(
  readFileSync(REPORT_URL, "utf8"),
) as RunReport;
const SHARED_MARKDOWN = readFileSync(MARKDOWN_URL, "utf8");

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "c".repeat(64);

function report(available = true): RunReport {
  return {
    run_id: "sha256:" + "b".repeat(64),
    status: "succeeded",
    data_version: DATA,
    config_hash: DIGEST,
    model_artifact_id: null,
    digest: DIGEST,
    available,
    note: available ? null : "the run publishes no portfolio metrics",
    metrics: available
      ? {
          initial_cash: 10_000,
          final_equity: 10_200,
          total_return: 0.02,
          realized_pnl: 200,
          unrealized_pnl: 0,
          gross_pnl: 210,
          net_pnl: 200,
          execution_fees: 5,
          commission: 0,
          funding_paid: 0,
          funding_received: 0,
          max_drawdown: 0.01,
          max_drawdown_duration_bars: 3,
          trades: 2,
          wins: 1,
          losses: 1,
          win_rate: 0.5,
          profit_factor: 2,
          average_trade: 100,
          average_hold_bars: 10,
          exposure: 0.5,
          halted: false,
          monthly_returns: [{ year: 2026, month: 12, return_fraction: 0.02 }],
        }
      : null,
  };
}

describe("report export", () => {
  it("renders the shared golden Markdown document", () => {
    expect(reportMarkdown(SHARED_REPORT)).toBe(SHARED_MARKDOWN);
  });

  it("renders Markdown with the generated formats", () => {
    const text = reportMarkdown(report());
    expect(text).toContain("# Run report");
    expect(text).toContain("| total_return | 2.00% |");
    expect(text).toContain("| max_drawdown | 1.00% |");
    expect(text).toContain("| 2026-12 | 2.00% |");
  });

  it("renders raw CSV values", () => {
    const text = reportCsv(report());
    expect(text).toContain("field,value");
    expect(text).toContain("metric.total_return,0.02");
    expect(text).toContain("monthly.2026-12,0.02");
  });

  it("keeps an unavailable report to its note", () => {
    const text = reportMarkdown(report(false));
    expect(text).toContain("Available: false");
    expect(text).toContain("the run publishes no portfolio metrics");
    expect(text).not.toContain("| Metric | Value |");
  });
});
