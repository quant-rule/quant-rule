import { describe, expect, it } from "bun:test";
import { printDocument } from "./printDocument";

describe("print document", () => {
  it("calls the browser print dialog exactly once", () => {
    let calls = 0;
    printDocument({
      print() {
        calls += 1;
      },
    });
    expect(calls).toBe(1);
  });
});
