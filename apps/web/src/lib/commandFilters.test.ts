/**
 * The shared limit helper is bounded by the generated command contract.
 *
 * Every command that declares a `limit` option is checked at its default,
 * below the minimum, at the minimum, inside the range, and above the maximum.
 */
import { describe, expect, it } from "bun:test";

import { normalizedLimit } from "./commandFilters";
import { COMMANDS } from "./generated/contract";

describe("normalizedLimit", () => {
  it("bounds every command limit by its contract default, minimum, and maximum", () => {
    const commands = COMMANDS.filter((command) =>
      command.options.some((option) => option.name === "limit"),
    );
    expect(commands.length).toBeGreaterThan(0);
    for (const command of commands) {
      const option = command.options.find((item) => item.name === "limit");
      if (option === undefined) {
        continue;
      }
      const fallback = Number(option.default ?? "50");
      const min = option.min ?? 1;
      const max = option.max ?? 200;
      expect(normalizedLimit(command, undefined)).toBe(fallback);
      expect(normalizedLimit(command, "")).toBe(fallback);
      expect(normalizedLimit(command, "abc")).toBe(fallback);
      expect(normalizedLimit(command, "1.5")).toBe(fallback);
      expect(normalizedLimit(command, min - 1)).toBe(fallback);
      expect(normalizedLimit(command, 0)).toBe(fallback);
      expect(normalizedLimit(command, min)).toBe(min);
      expect(normalizedLimit(command, min + 1)).toBe(Math.min(min + 1, max));
      expect(normalizedLimit(command, max)).toBe(max);
      expect(normalizedLimit(command, max + 1)).toBe(max);
      expect(normalizedLimit(command, String(max))).toBe(max);
    }
  });
});
