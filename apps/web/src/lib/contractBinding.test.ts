/**
 * The generated command set and the browser screen bindings are one table.
 *
 * `SCREEN_BINDINGS` is explicit so a new `CommandId` fails `svelte-check`; this
 * test proves the explicit table still matches the generated `browser` block,
 * names a real section, and points at a component that carries the test id.
 * This is the component-level reachability guard for the browser surface;
 * `clientParity.test.ts` covers only the shared `call()` transport forwarding
 * and does not claim to render or invoke a screen control.
 */
import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";

import { SECTIONS } from "./capabilities";
import { COMMANDS } from "./generated/contract";
import { bindingFor, SCREEN_BINDINGS } from "./screens";

describe("screen bindings", () => {
  it("binds every generated command exactly once", () => {
    expect(Object.keys(SCREEN_BINDINGS).sort()).toEqual(
      COMMANDS.map((command) => command.id).sort(),
    );
    expect(Object.keys(SCREEN_BINDINGS)).toHaveLength(COMMANDS.length);
    for (const command of COMMANDS) {
      const binding = SCREEN_BINDINGS[command.id];
      expect(binding.command).toBe(command.id);
      expect(String(binding.section)).toBe(command.browser.section);
      expect(binding.component).toBe(command.browser.component);
      expect(binding.control).toBe(command.browser.control);
      expect(binding.testId).toBe(command.browser.test_id);
      expect(bindingFor(command.id)).toBe(binding);
    }
  });

  it("every binding names an existing section", () => {
    const sections = new Set(SECTIONS.map((section) => section.id));
    for (const binding of Object.values(SCREEN_BINDINGS)) {
      expect(sections.has(binding.section), binding.command).toBe(true);
    }
  });

  it("every binding names a component that carries its test id", () => {
    for (const binding of Object.values(SCREEN_BINDINGS)) {
      const source = readFileSync(
        new URL(`./${binding.component}`, import.meta.url),
        "utf8",
      );
      expect(source, `${binding.command} → ${binding.component}`).toContain(
        `data-testid="${binding.testId}"`,
      );
    }
  });

  it("every binding points at a screen component", () => {
    for (const binding of Object.values(SCREEN_BINDINGS)) {
      expect(binding.component.endsWith(".svelte"), binding.command).toBe(true);
    }
  });

  it("names the tab, mode, or record target for controls behind route state", () => {
    expect(SCREEN_BINDINGS["stage.run.model"].query).toEqual({ tab: "model" });
    expect(SCREEN_BINDINGS["stage.run.strategy"].query).toEqual({ tab: "strategy" });
    expect(SCREEN_BINDINGS["stage.run.portfolio"].query).toEqual({ tab: "portfolio" });
    expect(SCREEN_BINDINGS["stage.list"].query).toEqual({ tab: "model" });
    expect(SCREEN_BINDINGS["profile.list"].query).toEqual({ tab: "profiles" });
    expect(SCREEN_BINDINGS["profile.create"].query).toEqual({ tab: "profiles" });
    expect(SCREEN_BINDINGS["inspect.coverage"].query).toEqual({ mode: "coverage" });
    expect(SCREEN_BINDINGS["run.status"].record).toBe(true);
    expect(SCREEN_BINDINGS["run.report"]).toMatchObject({
      query: { tab: "report" },
      record: true,
    });
    expect(SCREEN_BINDINGS["run.analysis"]).toMatchObject({
      query: { tab: "analysis" },
      record: true,
    });
  });
});
