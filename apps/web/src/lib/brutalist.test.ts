/**
 * The brutalist visual guard.
 *
 * The workstation is square, flat, and untextured: zero radius, no elevation,
 * and no gradient. A component that re-introduces a rounded corner, a shadow,
 * or a gradient fails here before it reaches a screenshot.
 */
import { describe, expect, it } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const SRC = new URL("../", import.meta.url).pathname;
const TOKEN_SHEET = "app.css";

function sources(directory: string, found: string[] = []): string[] {
  for (const entry of readdirSync(directory)) {
    const path = join(directory, entry);
    if (statSync(path).isDirectory()) {
      if (entry === "generated" || entry === "node_modules") continue;
      sources(path, found);
      continue;
    }
    if (entry.endsWith(".svelte") || entry.endsWith(".css")) {
      found.push(path);
    }
  }
  return found;
}

function styleBlocks(text: string): string {
  return [...text.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/g)]
    .map((match) => match[1] ?? "")
    .join("\n");
}

describe("the brutalist visual system", () => {
  it("keeps every radius token square", () => {
    const sheet = readFileSync(join(SRC, TOKEN_SHEET), "utf8");
    for (const token of ["--radius-1", "--radius-2", "--radius-3", "--radius-pill"]) {
      expect(sheet, `${token} must stay square`).toContain(`${token}: 0px;`);
    }
  });

  it("keeps elevation flat", () => {
    const sheet = readFileSync(join(SRC, TOKEN_SHEET), "utf8");
    for (const token of ["--shadow-1", "--shadow-2", "--shadow-3"]) {
      expect(sheet, `${token} must stay flat`).toContain(`${token}: none;`);
    }
  });

  it("uses a solid loading pulse instead of a shimmer gradient", () => {
    const sheet = readFileSync(join(SRC, TOKEN_SHEET), "utf8");
    const skeleton = sheet.slice(sheet.indexOf(".skeleton"), sheet.indexOf("@keyframes pulse"));
    expect(skeleton).toContain("background: var(--surface-raised);");
    expect(skeleton).not.toContain("gradient");
    expect(sheet).not.toContain("@keyframes shimmer");
    expect(sheet).toContain("@keyframes pulse");
  });

  it("keeps focus tight and table headers inverted and sticky", () => {
    const sheet = readFileSync(join(SRC, TOKEN_SHEET), "utf8");
    expect(sheet).toContain("outline-offset: 0;");
    expect(sheet).toContain("color: var(--bg);\n  background: var(--text);");
    expect(sheet).toContain("tbody th {\n  position: sticky;\n  left: 0;");
  });

  it("allows no decorative radius, shadow, or gradient in a component", () => {
    const offenders: string[] = [];
    for (const path of sources(SRC)) {
      if (path.endsWith(TOKEN_SHEET)) continue;
      const text = path.endsWith(".svelte") ? styleBlocks(readFileSync(path, "utf8")) : readFileSync(path, "utf8");
      text.split("\n").forEach((line, index) => {
        const value = line.trim();
        if (/^border-radius\s*:/.test(value) && !/var\(--radius-/.test(value) && !/^border-radius\s*:\s*(0|50%);/.test(value)) {
          offenders.push(`${path}:${index + 1} ${value}`);
        }
        if (/^box-shadow\s*:/.test(value) && !/var\(--shadow-/.test(value) && !/^\s*box-shadow\s*:\s*none/.test(value)) {
          offenders.push(`${path}:${index + 1} ${value}`);
        }
        if (/\b(?:linear|radial|conic)-gradient\(/.test(value)) {
          offenders.push(`${path}:${index + 1} ${value}`);
        }
      });
    }
    expect(offenders, `brutalist drift:\n${offenders.join("\n")}`).toEqual([]);
  });
});
