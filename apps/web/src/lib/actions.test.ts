import { describe, expect, it } from "bun:test";

import { actionLabel, actionState } from "./actions";

describe("action availability", () => {
  it("renders nothing when the record does not publish a list", () => {
    expect(actionState(null, "archive")).toBe("hidden");
    expect(actionState({}, "archive")).toBe("hidden");
  });

  it("disables an action the record does not allow", () => {
    expect(actionState({ allowed_actions: ["archive"] }, "erase")).toBe("disabled");
  });

  it("enables an action the record allows", () => {
    expect(actionState({ allowed_actions: ["archive", "erase"] }, "erase")).toBe(
      "enabled",
    );
  });

  it("reads the list from a dataset record without a client predicate", () => {
    const record = {
      summary: { data_version: "sha256:" + "a".repeat(64) },
      allowed_actions: ["archive"],
    };
    expect(actionState(record, "archive")).toBe("enabled");
    expect(actionState(record, "erase")).toBe("disabled");
  });

  it("labels an action id without inventing a second name", () => {
    expect(actionLabel("archive")).toBe("Archive");
    expect(actionLabel("no-edge")).toBe("No edge");
  });
});
