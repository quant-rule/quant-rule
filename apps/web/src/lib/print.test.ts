import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const SOURCE = new URL("../", import.meta.url).pathname;
const CSS = readFileSync(join(SOURCE, "app.css"), "utf8");

function printBlock(): string {
  const start = CSS.indexOf("@media print");
  if (start === -1) {
    throw new Error("the stylesheet has no print media block");
  }
  let depth = 0;
  let began = false;
  for (let index = start; index < CSS.length; index += 1) {
    const ch = CSS[index];
    if (ch === "{") {
      depth += 1;
      began = true;
    } else if (ch === "}") {
      depth -= 1;
      if (began && depth === 0) {
        return CSS.slice(start, index + 1);
      }
    }
  }
  throw new Error("the print media block is not closed");
}

function printToken(name: string): string {
  const match = printBlock().match(new RegExp(`${name}:\\s*(#[0-9a-fA-F]{6})`));
  if (match === null) {
    throw new Error(`print token ${name} is missing`);
  }
  return match[1]!;
}

function luminance(hex: string): number {
  const channels = [1, 3, 5].map((index) => {
    const value = Number.parseInt(hex.slice(index, index + 2), 16) / 255;
    return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * channels[0]! + 0.7152 * channels[1]! + 0.0722 * channels[2]!;
}

function ratio(foreground: string, background: string): number {
  const a = luminance(foreground);
  const b = luminance(background);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

describe("the print stylesheet", () => {
  it("hides application chrome, navigation, controls, forms, and transient banners", () => {
    const block = printBlock();
    for (const selector of [
      ".masthead",
      ".topbar",
      ".sidebar",
      ".primary-tabs",
      ".screen-tabs",
      "nav",
      ".toasts",
      "dialog",
      "button",
      "form",
      "input",
      "select",
      "textarea",
      ".reconnect",
      ".no-print",
    ]) {
      expect(block, `print must hide ${selector}`).toContain(selector);
    }
    expect(block).toContain("display: none !important;");
  });

  it("shows the printed header and page breaks", () => {
    const block = printBlock();
    expect(block).toContain(".print-only { display: block; }");
    expect(block).toContain(".print-break { break-before: page; }");
    expect(block).toContain("break-after: avoid;");
    expect(block).toContain("break-inside: avoid;");
    expect(block).toContain("display: table-header-group;");
    expect(block).toContain("print-color-adjust: exact;");
  });

  it("uses a light chart surface with accessible contrast in print", () => {
    const surface = printToken("--chart-surface");
    expect(surface.toLowerCase()).toBe("#" + "ffffff");
    for (const name of [
      "--chart-text",
      "--chart-muted",
      "--chart-faint",
      "--chart-axis",
      "--chart-equity",
      "--chart-drawdown",
      "--chart-good",
      "--chart-bad",
      "--chart-entry",
      "--chart-exit",
      "--chart-level",
      "--chart-event",
      "--chart-signal",
    ]) {
      const value = printToken(name);
      expect(ratio(value, surface), `print ${name} on ${surface}`).toBeGreaterThanOrEqual(4.5);
    }
  });
});
