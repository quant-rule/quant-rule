/**
 * The WCAG AA contrast guard.
 *
 * Status colour is never the only signal, but text still has to be legible.
 * The test reads the two theme blocks from the token sheet and checks every
 * foreground token against the panel and background it is drawn on.
 */
import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const SHEET = readFileSync(join(new URL("../", import.meta.url).pathname, "app.css"), "utf8");

function token(block: string, name: string): string {
  const match = block.match(new RegExp(`${name}:\\s*(#[0-9a-fA-F]{6})`));
  if (match === null) throw new Error(`${name} is not a six-digit colour`);
  return match[1] ?? "";
}

function luminance(hex: string): number {
  const channels = [1, 3, 5].map((index) => {
    const value = Number.parseInt(hex.slice(index, index + 2), 16) / 255;
    return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * (channels[0] ?? 0) + 0.7152 * (channels[1] ?? 0) + 0.0722 * (channels[2] ?? 0);
}

function ratio(foreground: string, background: string): number {
  const a = luminance(foreground);
  const b = luminance(background);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

function themeBlocks(): { name: string; block: string }[] {
  const ink = SHEET.slice(SHEET.indexOf(":root"), SHEET.indexOf('[data-theme="light"]'));
  const paper = SHEET.slice(SHEET.indexOf('[data-theme="light"]'));
  return [
    { name: "ink", block: ink },
    { name: "paper", block: paper },
  ];
}

describe("the colour tokens", () => {
  it("meet WCAG AA on the panel and the background", () => {
    for (const { name, block } of themeBlocks()) {
      const panel = token(block, "--panel");
      const background = token(block, "--bg");
      for (const role of [
        "--text",
        "--muted",
        "--positive",
        "--negative",
        "--caution",
        "--info",
        "--cost",
        "--evaluation",
      ]) {
        const value = token(block, role);
        for (const surface of [panel, background]) {
          expect(ratio(value, surface), `${name} ${role} on ${surface}`).toBeGreaterThanOrEqual(4.5);
        }
      }
    }
  });

  it("keeps the muted text lighter than the primary text in each theme", () => {
    for (const { name, block } of themeBlocks()) {
      const panel = token(block, "--panel");
      expect(ratio(token(block, "--muted"), panel), `${name} muted`).toBeLessThan(
        ratio(token(block, "--text"), panel),
      );
    }
  });
});
