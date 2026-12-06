/**
 * Option-level parity between the contract and the browser.
 *
 * `conformance.test.ts` proves the generated form can render every option, and
 * `contractBinding.test.ts` proves a screen owns each command. Neither can see a
 * screen that narrows its form or hand-writes a control and forgets an option,
 * which is how fifteen commands were "reachable" without honouring their
 * options. This suite reads the owning component and proves that every option is
 * named by the code that builds the request, so a new option with no control
 * fails here instead of drifting silently.
 */

import { describe, expect, it } from "bun:test";
import { existsSync, readFileSync } from "node:fs";

import { COMMANDS } from "./generated/contract";
import { SCREEN_BINDINGS } from "./screens";

/**
 * Options whose request field does not follow the kebab-to-snake rule.
 *
 * The contract names the CLI flag; the request body names the field. A screen
 * that uses the field name is correct, so the check accepts it here.
 */
const ALIASES: Readonly<Record<string, readonly string[]>> = {
  "expires-days": ["expires_in_days"],
};

/**
 * The screen's own source plus the components it composes.
 *
 * A screen is a composition: the research panel owns the workflow and delegates
 * the list and the decision form to child components. Reading the tree is what
 * proves the option is reachable, not just named in the coordinator.
 */
function source(component: string, seen: Set<string> = new Set()): string {
  if (seen.has(component)) return "";
  seen.add(component);
  const text = readFileSync(new URL(`./${component}`, import.meta.url), "utf8");
  const children = [...text.matchAll(/from "\.\/([A-Za-z0-9]+)\.svelte"/g)]
    .map((match) => `${match[1]}.svelte`)
    .filter((child) => existsSync(new URL(`./${child}`, import.meta.url)));
  return [text, ...children.map((child) => source(child, seen))].join("\n");
}

describe("option-level parity", () => {
  it("names every option in the component that reaches it", () => {
    const missing: string[] = [];
    for (const command of COMMANDS) {
      if (command.options.length === 0) continue;
      const binding = SCREEN_BINDINGS[command.id];
      const text = source(binding.component);
      for (const option of command.options) {
        const snake = option.name.replace(/-/g, "_");
        const aliases = ALIASES[option.name] ?? [];
        const named =
          text.includes(option.name) ||
          text.includes(snake) ||
          aliases.some((alias) => text.includes(alias));
        if (!named) {
          missing.push(`${command.id} ${option.name} → ${binding.component}`);
        }
      }
    }
    expect(missing, `options with no control:\n${missing.join("\n")}`).toEqual([]);
  });

  it("gives every command with options a screen that owns it", () => {
    for (const command of COMMANDS) {
      if (command.options.length === 0) continue;
      const binding = SCREEN_BINDINGS[command.id];
      expect(binding.component, command.id).toMatch(/\.svelte$/);
      expect(source(binding.component).length, command.id).toBeGreaterThan(0);
    }
  });
});
