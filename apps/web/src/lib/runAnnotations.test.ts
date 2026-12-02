import { describe, expect, it } from "bun:test";
import { tagsFromInput } from "./runAnnotations";

describe("run annotation tags", () => {
  it("trims, deduplicates, and sorts a comma-separated input", () => {
    expect(tagsFromInput(" high-vol, retest, high-vol, ")).toEqual(["high-vol", "retest"]);
    expect(tagsFromInput("")).toEqual([]);
  });
});
