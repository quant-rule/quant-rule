import { describe, expect, it } from "bun:test";

import { optionDefault, optionMax, optionValues } from "./contractOptions";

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
});
