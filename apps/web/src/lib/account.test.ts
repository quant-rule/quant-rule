import { describe, expect, it } from "bun:test";

import { expiryText } from "./account";

describe("account expiry", () => {
  it("renders the server instant and never reads the client clock", () => {
    const originalNow = Date.now;
    const originalParse = Date.parse;
    Date.now = () => {
      throw new Error("expiry must not read Date.now");
    };
    Date.parse = () => {
      throw new Error("expiry must not parse the server instant");
    };
    try {
      expect(expiryText({ expires_at: "2027-01-03T00:00:00Z" })).toBe(
        "2027-01-03T00:00:00Z",
      );
    } finally {
      Date.now = originalNow;
      Date.parse = originalParse;
    }
  });
});
