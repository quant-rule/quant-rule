import { describe, expect, it } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import {
  CHART_DOCS,
  COLOR_LEGEND,
  METRIC_DOCS,
  METRIC_HEADLINE,
  docsHref,
  guideFor,
  metricDoc,
  metricLabel,
} from "./docs";
import { COMMANDS, HELP_TOPICS } from "./generated/contract";

describe("the generated reference", () => {
  it("publishes the documented counts", () => {
    expect(Object.keys(METRIC_DOCS).length).toBe(131);
    expect(CHART_DOCS.length).toBe(15);
    expect(COLOR_LEGEND.length).toBe(7);
    expect(HELP_TOPICS.panels.entries.length).toBe(18);
  });

  it("uses one generated label per documented metric", () => {
    expect(metricLabel("total_return", "Total return")).toBe("Net return");
    expect(metricLabel("max_drawdown_duration_bars", "Max drawdown bars")).toBe(
      "Max drawdown duration (bars)",
    );
  });

  it("keeps the headline inside the metric dictionary", () => {
    expect(METRIC_HEADLINE.length).toBeGreaterThan(0);
    for (const id of METRIC_HEADLINE) {
      expect(METRIC_DOCS[id], id).toBeDefined();
    }
  });

  it("carries a formula, direction, source, and availability on every metric", () => {
    for (const entry of Object.values(METRIC_DOCS)) {
      expect(entry.formula.length, entry.id).toBeGreaterThan(0);
      expect(["higher", "lower", "neutral"], entry.id).toContain(entry.direction);
      expect(["published", "derived", "linked"], entry.id).toContain(entry.source);
      expect(["conditional", "unavailable", "not_applicable"], entry.id).toContain(entry.availability);
    }
  });

  it("opens the record-tab guide when the tab has one", () => {
    expect(guideFor("runs", "analysis")).toBe("analysis");
    expect(guideFor("runs", "charts")).toBe("charts");
    expect(guideFor("runs", "report")).toBe("runs");
    expect(guideFor("help", null)).toBe("help");
  });

  it("falls back without inventing a definition", () => {
    const unknown = metricDoc("not_a_metric");
    expect(unknown.id).toBe("not_a_metric");
    expect(unknown.definition).toContain("no entry");
  });

  it("names existing browser test ids in the GUI reference profile row", () => {
    const manual = readFileSync(
      new URL("../../../../docs/manual/10-gui-reference.md", import.meta.url),
      "utf8",
    );
    const row = manual
      .split("\n")
      .find((line) => line.startsWith("| Profile |"));
    expect(row).toBeDefined();
    const controls = row!.split("|").map((cell) => cell.trim())[4] ?? "";
    const ids = [...controls.matchAll(/`([^`]+)`/g)].map((match) => match[1]!);
    expect(ids.length).toBeGreaterThan(0);
    const sources = [
      "../App.svelte",
      "./ProfileHubPanel.svelte",
      "./ProfileSwitcher.svelte",
    ]
      .map((file) => readFileSync(new URL(file, import.meta.url), "utf8"))
      .join("\n");
    const declared = new Set(
      [...sources.matchAll(/data-testid=(?:"([^"]+)"|\{`([^`]+)`\})/g)].map(
        (match) => match[1] ?? match[2],
      ),
    );
    for (const id of ids) {
      expect(declared.has(id), id).toBe(true);
    }
    expect(row).not.toMatch(/profile switcher open/i);
  });

  it("resolves every command docs link to an existing repository document", () => {
    for (const command of COMMANDS) {
      expect(docsHref(command.docs)).toBe(
        `https://github.com/quant-rule/quant-rule/blob/main/${command.docs}`,
      );
      expect(
        existsSync(new URL(`../../../../${command.docs}`, import.meta.url)),
        command.docs,
      ).toBe(true);
    }
  });
});
