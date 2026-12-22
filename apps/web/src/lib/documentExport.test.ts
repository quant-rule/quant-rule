import { describe, expect, it } from "bun:test";
import {
  RESEARCH_COMPARISON_PDF,
  RUN_REPORT_PDF,
  SIMULATION_REVIEW_PDF,
  researchComparisonPdfPath,
  runReportPdfPath,
  simulationReviewPdfPath,
} from "./documentExport";

describe("server document export paths", () => {
  it("uses the shared document endpoints and filenames", () => {
    expect(runReportPdfPath("sha256:" + "a".repeat(64))).toBe(
      `/runs/${encodeURIComponent("sha256:" + "a".repeat(64))}/report.pdf`,
    );
    expect(researchComparisonPdfPath("MODEL-2026-11-17-01")).toBe(
      "/research/runs/MODEL-2026-11-17-01/comparison.pdf",
    );
    expect(researchComparisonPdfPath("MODEL-2026-11-17-01", "b/1")).toBe(
      "/research/runs/MODEL-2026-11-17-01/comparison.pdf?baseline=b%2F1",
    );
    expect(simulationReviewPdfPath("sim/1")).toBe(
      "/simulation/runs/sim%2F1/review.pdf",
    );
    expect(RUN_REPORT_PDF).toBe("run-report.pdf");
    expect(RESEARCH_COMPARISON_PDF).toBe("research-comparison.pdf");
    expect(SIMULATION_REVIEW_PDF).toBe("simulation-review.pdf");
  });
});
