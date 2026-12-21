import { describe, expect, it } from "bun:test";
import {
  chartThemeStyles,
  svgDocument,
  svgFilename,
  type ChartTheme,
  type SvgSurface,
} from "./export";

function surface(outerHTML: string): SvgSurface {
  const clone = {
    outerHTML,
    setAttribute: (name: string, value: string) => {
      clone.outerHTML = `<svg ${name}="${value}"><path d="M0 0"/></svg>`;
    },
    cloneNode: () => clone,
  };
  return {
    outerHTML,
    cloneNode: () => clone,
    setAttribute: () => undefined,
  };
}

describe("svgDocument", () => {
  it("returns a standalone SVG document with the namespace", () => {
    const rendered = surface('<svg viewBox="0 0 10 10"></svg>');
    expect(svgDocument(rendered)).toBe(
      '<svg xmlns="http://www.w3.org/2000/svg"><path d="M0 0"/></svg>',
    );
  });
});

describe("standalone chart theme", () => {
  const theme: ChartTheme = {
    surface: "black",
    text: "white",
    muted: "gray",
    faint: "silver",
    grid: "dimgray",
    axis: "silver",
    equity: "blue",
    drawdown: "red",
    good: "green",
    bad: "red",
    entry: "lime",
    exit: "orange",
    level: "gold",
    event: "purple",
    signal: "blue",
    markFill: "teal",
    markBadFill: "red",
    crosshairFill: "darkslategray",
    band: "navy",
  };

  it("embeds background and chart rules in the exported file", () => {
    expect(chartThemeStyles(theme)).toContain(".background{fill:black}");
    const rendered = surface('<svg viewBox="0 0 10 10"><path d="M0 0"/></svg>');
    const text = svgDocument(rendered, undefined, theme);
    expect(text).toContain("<style>");
    expect(text).toContain(".background{fill:black}");
    expect(text).toContain("background:black");
  });
});

describe("svgFilename", () => {
  it("names the simulation and window", () => {
    expect(svgFilename("sim-1", 3)).toBe("quantrule-sim-1-window-3.svg");
  });
});
