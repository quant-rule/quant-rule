import { describe, expect, it } from "bun:test";
import { parseHash } from "./router";

describe("parseHash", () => {
  it("reads a section and a record id", () => {
    expect(parseHash("#/runs/sha256%3Aabc")).toEqual({
      section: "runs",
      id: "sha256:abc",
      query: new URLSearchParams(),
    });
  });

  it("falls back to Connection for an unknown section", () => {
    expect(parseHash("#/unknown/id")).toEqual({
      section: "overview",
      id: "id",
      query: new URLSearchParams(),
    });
  });

  it("reads URL-backed table state", () => {
    expect(parseHash("#/runs?status=succeeded&sort=status&dir=asc&offset=25")).toEqual({
      section: "runs",
      id: null,
      query: new URLSearchParams("status=succeeded&sort=status&dir=asc&offset=25"),
    });
  });

  it("reads a section without an id", () => {
    expect(parseHash("#/simulation")).toEqual({
      section: "simulation",
      id: null,
      query: new URLSearchParams(),
    });
  });

  it("redirects the retired account and profiles links to the profile hub", () => {
    expect(parseHash("#/account").section).toBe("profile");
    expect(parseHash("#/profiles").section).toBe("profile");
    expect(parseHash("#/account/abc").id).toBe("abc");
  });

  it("keeps a malformed escape instead of throwing", () => {
    expect(parseHash("#/runs/%")).toEqual({
      section: "runs",
      id: "%",
      query: new URLSearchParams(),
    });
  });
});
