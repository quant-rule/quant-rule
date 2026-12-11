/**
 * The navigation cross-client guard.
 *
 * The browser rail and the shell `help groups` must read the same generated
 * table. This test compares the generated browser navigation with the contract
 * and with the shell's generated constants, so a hand-edited group or screen
 * fails before the two clients drift.
 */
import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { NAVIGATION, HELP_TOPICS } from "./generated/contract";

const CONTRACT = JSON.parse(
  readFileSync(new URL("../../../../contracts/client-surface.json", import.meta.url), "utf8"),
) as {
  help_topics: {
    navigation: {
      groups: string[];
      screens: { id: string; label: string; hint: string; group: string }[];
    };
  };
};

const SHELL = readFileSync(
  new URL("../../../../crates/quantrule-shell/src/command/generated.rs", import.meta.url),
  "utf8",
);

describe("the generated navigation", () => {
  it("has one contract table with seven groups and sixteen screens", () => {
    expect(CONTRACT.help_topics.navigation.groups).toEqual([
      "Home",
      "Data",
      "Design",
      "Backtest",
      "Results",
      "Research",
      "System",
    ]);
    expect(CONTRACT.help_topics.navigation.screens.length).toBe(16);
    expect(new Set(CONTRACT.help_topics.navigation.screens.map((screen) => screen.id)).size).toBe(16);
  });

  it("matches the browser rail and the shell help groups exactly", () => {
    expect([...NAVIGATION.groups] as string[]).toEqual([
      ...CONTRACT.help_topics.navigation.groups,
    ] as string[]);
    expect(
      NAVIGATION.screens.map(({ id, label, hint, group }) => ({ id, label, hint, group })) as {
        id: string;
        label: string;
        hint: string;
        group: string;
      }[],
    ).toEqual(CONTRACT.help_topics.navigation.screens);
    const groups = SHELL.match(/pub const NAVIGATION_GROUPS: &\[&str\] = &\[(.*?)\];/);
    expect(groups).not.toBeNull();
    const shellGroups = [...(groups?.[1] ?? "").matchAll(/"([^"]+)"/g)].map((match) => match[1]);
    expect(shellGroups as string[]).toEqual([...NAVIGATION.groups] as string[]);
  });

  it("gives every screen a panel guide and a known group", () => {
    const groups = new Set(NAVIGATION.groups);
    const panels = new Set(HELP_TOPICS.panels.entries.map((panel) => panel.id));
    for (const screen of NAVIGATION.screens) {
      expect(groups.has(screen.group), `${screen.id} group`).toBe(true);
      expect(panels.has(screen.id), `${screen.id} panel`).toBe(true);
    }
  });
});
