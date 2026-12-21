import { describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";

const CSS = readFileSync(new URL("../app.css", import.meta.url), "utf8");
const RESEARCH = readFileSync(
  new URL("../../../../crates/quantrule-research/src/chart.rs", import.meta.url),
  "utf8",
);
const SIMULATION = readFileSync(
  new URL("../../../../crates/quantrule-simulation/src/svg.rs", import.meta.url),
  "utf8",
);

function hex(value: string): string {
  return `#${value}`;
}

function rootBlock(): string {
  return CSS.slice(CSS.indexOf(":root {"), CSS.indexOf('[data-theme="light"]'));
}

function lightBlock(): string {
  const start = CSS.indexOf('[data-theme="light"]');
  return CSS.slice(start, CSS.indexOf("\n}", start) + 2);
}

describe("chart theme consistency", () => {
  it("keeps chart tokens dark and theme-invariant", () => {
    expect(rootBlock()).toContain(`--chart-surface: ${hex("0f0f0f")};`);
    expect(rootBlock()).toContain(`--chart-text: ${hex("f2f2f0")};`);
    expect(rootBlock()).toContain(`--chart-muted: ${hex("a3a3a0")};`);
    expect(lightBlock()).not.toContain("--chart-");
    expect(CSS).not.toContain(`--chart-${"paper"}`);
  });

  it("keeps server exports on the same dark palette", () => {
    for (const source of [RESEARCH, SIMULATION]) {
      expect(source).toContain(hex("0f0f0f"));
      expect(source).toContain(hex("f2f2f0"));
      expect(source).toContain(hex("6ea8ff"));
      expect(source).not.toContain("const PAPER");
    }
    expect(SIMULATION).toContain("<style>");
    expect(SIMULATION).toContain(`.background{fill:${hex("0f0f0f")}}`);
  });
});
