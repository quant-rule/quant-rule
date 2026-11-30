import { describe, expect, it } from "bun:test";

import { createIsCurrent, selectionIsCurrent } from "./selection";

describe("selectionIsCurrent", () => {
  it("accepts the current generation and the selected id", () => {
    expect(selectionIsCurrent(2, "run-b", 2, "run-b")).toBe(true);
  });

  it("rejects a late response for another selection", () => {
    expect(selectionIsCurrent(2, "run-a", 2, "run-b")).toBe(false);
  });

  it("rejects a response from a previous profile generation", () => {
    expect(selectionIsCurrent(1, "run-b", 2, "run-b")).toBe(false);
  });

  it("keeps B selected when A's submit or decision returns", () => {
    // A submit or decision started on A while the human stays on B: the
    // response is dropped and no action replaces B's detail.
    expect(selectionIsCurrent(2, "run-a", 2, "run-b")).toBe(false);
  });
});

describe("createIsCurrent", () => {
  it("accepts a create that started and ended on the same selection", () => {
    expect(createIsCurrent(2, 2, "run-b", "run-b")).toBe(true);
  });

  it("does not replace a selection the human made during the create", () => {
    expect(createIsCurrent(2, 2, "run-b", "run-a")).toBe(false);
  });

  it("rejects a create from a previous profile generation", () => {
    expect(createIsCurrent(1, 2, "run-b", "run-b")).toBe(false);
  });
});
