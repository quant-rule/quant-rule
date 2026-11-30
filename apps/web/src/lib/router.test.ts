import { describe, expect, it } from "bun:test";
import { parseHash } from "./router";

describe("parseHash", () => {
  it("reads a section and a record id", () => {
    expect(parseHash("#/runs/sha256%3Aabc")).toEqual({
      section: "runs",
      id: "sha256:abc",
    });
  });

  it("falls back to Connection for an unknown section", () => {
    expect(parseHash("#/unknown/id")).toEqual({ section: "connection", id: "id" });
  });

  it("reads a section without an id", () => {
    expect(parseHash("#/simulation")).toEqual({ section: "simulation", id: null });
  });
});
