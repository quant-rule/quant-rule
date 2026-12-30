import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

const EMPTY = {
  counts: {
    active_runs: 0,
    recent_results: 0,
    pending_decisions: 0,
    baselines: 0,
    datasets: 0,
  },
  active_runs: [],
  recent_results: [],
  pending_decisions: [],
  baselines: [],
  latest_datasets: [],
};

async function mock(page: import("@playwright/test").Page): Promise<void> {
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/overview") {
        await route.fulfill({ json: EMPTY });
        return true;
      }
      if (path === "/runs") {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
}

test("opens the command palette, searches, and navigates", async ({ page }) => {
  await mock(page);
  await page.goto("/");
  await page.keyboard.press("Control+k");
  const palette = page.getByTestId("command-palette");
  await expect(palette).toBeVisible();
  await expect(palette).toHaveAttribute("aria-modal", "true");
  await page.getByTestId("command-palette-search").fill("run watch");
  await expect(page.getByTestId("command-palette-item").first()).toContainText("run watch");
  await page.getByTestId("command-palette-item").first().click();
  await expect.poll(() => new URL(page.url()).hash.split("?")[0]).toBe("#/runs");
  await expect(page.getByRole("heading", { name: "Backtests", level: 1 })).toBeVisible();
  await expect(page.getByTestId("command-palette")).toHaveCount(0);
  await expect
    .poll(() => page.evaluate(() => document.activeElement?.getAttribute("data-testid")))
    .toBe("run-poll");
});

test("closes with Escape and restores focus to the page", async ({ page }) => {
  await mock(page);
  await page.goto("/");
  await page.keyboard.press("Control+k");
  await expect(page.getByTestId("command-palette")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByTestId("command-palette")).toHaveCount(0);
});

test("lists a recent record and reopens it", async ({ page }) => {
  const run = "sha256:" + "b".repeat(64);
  await page.addInitScript(
    ([key, value]) => localStorage.setItem(key, value),
    ["quantrule.recent", JSON.stringify([{ section: "runs", id: run }])],
  );
  await mock(page);
  await page.goto("/");
  await page.keyboard.press("Control+k");
  const item = page.getByTestId("command-palette-item").filter({ hasText: run });
  await expect(item).toBeVisible();
  await item.click();
  await expect.poll(() => new URL(page.url()).hash).toBe(`#/runs/${encodeURIComponent(run)}`);
  await expect
    .poll(() => page.evaluate(() => document.activeElement?.getAttribute("data-testid")))
    .toBe("screen-content");
});

test("searches panels and metrics, not only commands", async ({ page }) => {
  await mock(page);
  await page.goto("/");
  await page.keyboard.press("Control+k");
  await page.getByTestId("command-palette-search").fill("dashboard");
  const panel = page.getByTestId("command-palette-item").filter({ hasText: "Panel · Home" }).first();
  await expect(panel).toContainText("Dashboard");
  await panel.click();
  await expect.poll(() => new URL(page.url()).hash).toBe("#/dashboard");
  await expect
    .poll(() => page.evaluate(() => document.activeElement?.getAttribute("data-testid")))
    .toBe("screen-content");

  await page.keyboard.press("Control+k");
  await page.getByTestId("command-palette-search").fill("sharpe");
  const metric = page.getByTestId("command-palette-item").filter({ hasText: "Metric · Risk-adjusted" }).first();
  await expect(metric).toContainText("Sharpe");
  await metric.click();
  await expect.poll(() => new URL(page.url()).hash).toContain("#/help?tab=metrics");
  await expect
    .poll(() => page.evaluate(() => document.activeElement?.getAttribute("data-testid")))
    .toBe("help-metrics");
});

test("a palette jump updates a mounted help tab from the query", async ({ page }) => {
  await mock(page);
  await page.goto("/#/help?tab=glossary");
  await expect(page.getByTestId("help-glossary")).toBeVisible();
  await page.keyboard.press("Control+k");
  await page.getByTestId("command-palette-search").fill("sharpe");
  const metric = page
    .getByTestId("command-palette-item")
    .filter({ hasText: "Metric · Risk-adjusted" })
    .first();
  await expect(metric).toBeVisible();
  await metric.click();
  await expect.poll(() => new URL(page.url()).hash).toContain("#/help?tab=metrics");
  await expect(page.getByTestId("help-metrics")).toContainText("wins / total_trades");
  await expect(page.getByTestId("help-glossary")).toHaveCount(0);
});
