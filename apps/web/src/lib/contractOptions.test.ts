import { describe, expect, it } from "bun:test";

import { optionDefault, optionMax, optionValues } from "./contractOptions";
import { VIEWS } from "./generated/contract";

const PARTITIONS = [
  "model_dev",
  "model_validation",
  "model_confirmation",
  "strategy_dev",
  "strategy_validation",
  "portfolio_dev",
  "portfolio_holdout",
];

describe("contract options", () => {
  it("reads the run trades contract bounds", () => {
    expect(optionDefault("run.trades", "limit")).toBe("100");
    expect(optionMax("run.trades", "limit")).toBe(1000);
  });

  it("includes every run analysis section the contract declares", () => {
    expect(optionValues("run.analysis", "section")).toContain("robustness");
  });

  it("leaves the research analytics default unset", () => {
    expect(optionDefault("research.create", "analytics")).toBeNull();
  });

  it("exposes every improvement partition including model_confirmation", () => {
    expect(optionValues("research.create", "partition")).toEqual(PARTITIONS);
    expect(optionValues("research.validate", "partition")).toEqual(PARTITIONS);
    for (const view of [
      VIEWS.ImprovementManifest,
      VIEWS.PartitionCoverage,
      VIEWS.ResearchValidation,
    ]) {
      const field = view.fields.find((candidate) => candidate.name === "partition");
      expect(field?.values, view.name).toEqual(PARTITIONS);
    }
  });

  it("exposes partition instruments and baseline model_version", () => {
    const coverage = VIEWS.PartitionCoverage.fields.find(
      (candidate) => candidate.name === "instruments",
    );
    expect(coverage?.type).toBe("array");
    expect(coverage?.nullable).toBe(false);
    const baseline = VIEWS.BaselineRecord.fields.find(
      (candidate) => candidate.name === "model_version",
    );
    expect(baseline?.type).toBe("string");
    expect(baseline?.nullable).toBe(true);
  });

  it("declares the full tolerant-ingest reason vocabulary", () => {
    const reason = VIEWS.SkippedRow.fields.find(
      (candidate) => candidate.name === "reason",
    );
    expect(reason?.values).toEqual([
      "line_too_long",
      "field_count",
      "unexpected_header",
      "row_limit",
      "misaligned",
      "duplicate",
      "out_of_order",
      "timestamp",
      "number",
      "price",
      "volume",
      "ohlc",
    ]);
    expect(reason?.values).not.toContain("invalid");
  });
});
