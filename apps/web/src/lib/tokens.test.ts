/**
 * The token-layer guard.
 *
 * The design system is one token sheet (`src/app.css`). A component that
 * declares a colour literal or re-declares a shared utility class re-introduces
 * the drift this layer exists to remove, and the drift is invisible until a
 * theme change misses it. This test fails on the first literal.
 */

import { describe, expect, it } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const SRC = new URL("../", import.meta.url).pathname;
const TOKEN_SHEET = "app.css";

/** Every source file the guard reads. */
function sources(directory: string, found: string[] = []): string[] {
  for (const entry of readdirSync(directory)) {
    const path = join(directory, entry);
    if (statSync(path).isDirectory()) {
      if (entry === "generated" || entry === "node_modules") continue;
      sources(path, found);
      continue;
    }
    if (/\.(svelte|ts|css)$/.test(entry) && !entry.endsWith(".generated.ts")) {
      found.push(path);
    }
  }
  return found;
}

const FILES = sources(SRC).filter((path) => !path.endsWith(TOKEN_SHEET));

/** The shared utility classes a component must not re-declare. */
const SHARED = [
  "muted",
  "faint",
  "small",
  "xs",
  "mono",
  "num",
  "badge",
  "notice",
  "row",
  "stack",
  "card",
  "empty",
  "skeleton",
  "table-scroll",
  "scroll",
];

function styleBlocks(text: string): string {
  return [...text.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)].map((match) => match[1] ?? "").join("\n");
}

describe("the token layer", () => {
  it("declares every colour role the client uses", () => {
    const sheet = readFileSync(join(SRC, TOKEN_SHEET), "utf8");
    for (const role of [
      "--bg",
      "--panel",
      "--surface-raised",
      "--field",
      "--line",
      "--text",
      "--muted",
      "--accent",
      "--accent-2",
      "--ok",
      "--warn",
      "--error",
      "--focus",
      "--chart-equity",
      "--shadow-1",
      "--space-4",
      "--radius-2",
      "--text-base",
    ]) {
      expect(sheet, `the token sheet must declare ${role}`).toContain(`${role}:`);
    }
  });

  it("declares a light theme as well as the dark default", () => {
    const sheet = readFileSync(join(SRC, TOKEN_SHEET), "utf8");
    expect(sheet).toContain('[data-theme="light"]');
    expect(sheet).toContain("color-scheme: light");
  });

  it("keeps every colour literal inside the token sheet", () => {
    const offenders: string[] = [];
    for (const path of FILES) {
      const text = readFileSync(path, "utf8");
      const lines = text.split("\n");
      lines.forEach((line, index) => {
        if (/^\s*(\*|\/\/|\/\*|<!--)/.test(line)) return;
        if (/#[0-9a-fA-F]{6}\b|#[0-9a-fA-F]{8}\b/.test(line)) {
          offenders.push(`${path}:${index + 1} ${line.trim().slice(0, 90)}`);
        }
        if (/\b(rgba?|hsla?)\(/.test(line)) {
          offenders.push(`${path}:${index + 1} ${line.trim().slice(0, 90)}`);
        }
      });
    }
    expect(offenders, `colour literals outside the token sheet:\n${offenders.join("\n")}`).toEqual([]);
  });

  it("keeps the shared utility classes defined once", () => {
    const offenders: string[] = [];
    for (const path of FILES) {
      if (!path.endsWith(".svelte")) continue;
      const styles = styleBlocks(readFileSync(path, "utf8"));
      for (const line of styles.split("\n")) {
        const selector = line.split("{")[0]?.trim() ?? "";
        if (selector === "" || selector.startsWith("@")) continue;
        for (const part of selector.split(",")) {
          const bare = part.trim();
          const shared = SHARED.find((name) => bare === `.${name}` || bare === `table` || bare === "th" || bare === "td");
          if (shared !== undefined) {
            offenders.push(`${path}: ${bare}`);
          }
        }
      }
    }
    expect(offenders, `shared classes re-declared in a component:\n${offenders.join("\n")}`).toEqual([]);
  });
});
