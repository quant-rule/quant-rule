import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

test("loads the generated command reference from a direct link", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/help");

  await expect(page.getByRole("heading", { name: "Help", level: 2 })).toBeVisible();
  await expect(page.getByTestId("help-intentions")).toContainText("Start by intention");
  await expect(page.getByTestId("help-intentions")).toContainText("Prepare a backtest");
  await expect(page.getByTestId("help-intentions")).toContainText("quantrule run submit");
  await expect(page.getByTestId("help-table")).toContainText("simulation check show");
  const runSubmit = page
    .getByTestId("help-table")
    .getByRole("row")
    .filter({ has: page.getByRole("cell", { name: "run submit", exact: true }) });
  await expect(runSubmit).toContainText("create");
  await expect(page.getByTestId("help-table")).toContainText("--chart");
  await expect(page.getByTestId("help-table")).toContainText("stored check table and verdict");
  await expect(page.getByTestId("help-table")).toContainText("signal_id kind=... bytes=... created=...");
  await expect(page.getByTestId("help-table")).toContainText("created flag");
});

test("a section link is addressable", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/operations");
  await expect(page.getByRole("heading", { name: "Operations", level: 1 })).toBeVisible();
});

test("the generated glossary, workflow, and layout tabs render", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/help?tab=glossary");

  const glossary = page.getByTestId("help-glossary");
  await expect(glossary).toContainText("Glossary");
  await expect(glossary).toContainText("data_version");
  await expect(glossary).toContainText("Content identity of the normalized candles");
  await expect(glossary).toContainText("model, strategy, or portfolio");
  await expect(glossary).not.toContainText("data, model, backtest, or evidence");

  await page.getByRole("tab", { name: "Workflows" }).click();
  const workflows = page.getByTestId("help-workflows");
  await expect(workflows).toContainText("Workflow selection");
  await expect(workflows).toContainText("Test a strategy hypothesis");
  await expect(workflows).toContainText("Strategy Research");
  await expect(workflows).toContainText("run submit");

  await page.getByRole("tab", { name: "CLI layout" }).click();
  await expect(page.getByTestId("help-layout")).toContainText("QUANTRULE / GROUP / SECTION / COMMAND");
  await expect(page.getByTestId("help-layout")).toContainText("--plain forces ASCII");
});

test("the panel guide modal traps focus, closes on Escape, and restores focus", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/overview");
  const trigger = page.getByTestId("panel-guide-overview");
  await trigger.focus();
  await trigger.click();

  const drawer = page.getByRole("dialog");
  await expect(drawer).toBeVisible();
  await expect(drawer).toBeFocused();
  await page.keyboard.press("Tab");
  await expect.poll(() => drawer.evaluate((node) => node.contains(document.activeElement))).toBe(true);
  await page.keyboard.press("Shift+Tab");
  await expect.poll(() => drawer.evaluate((node) => node.contains(document.activeElement))).toBe(true);
  await page.keyboard.press("Escape");
  await expect(drawer).toHaveCount(0);
  await expect(trigger).toBeFocused();
});

test("the guide search filters panels and metrics from the generated tables", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/help?tab=metrics");
  await expect(page.getByTestId("help-metrics")).toContainText("wins / total_trades");
  await page.getByTestId("help-guide-search").fill("monte carlo");
  await expect(page.getByTestId("help-metrics")).toContainText("Monte Carlo p05");
  await expect(page.getByTestId("help-metrics")).not.toContainText("Win rate");


  await page.getByRole("tab", { name: "Charts" }).click();
  await expect(page.getByTestId("help-charts")).toContainText("Read:");
  await expect(page.getByTestId("help-charts")).toContainText("Source:");
  await page.getByTestId("help-guide-search").fill("equity");
  await expect(page.getByTestId("help-charts")).toContainText("peak is the running maximum");

  await page.getByRole("tab", { name: "Colours" }).click();
  await expect(page.getByTestId("help-colors")).toContainText("Use:");
  await expect(page.getByTestId("help-colors")).toContainText("Contrast:");

  await page.getByRole("tab", { name: "Panels" }).click();
  await page.getByTestId("help-guide-search").fill("research context");
  await expect(page.getByTestId("help-panels")).toContainText("Dashboard");
  await expect(page.getByTestId("help-panels")).toContainText("context-first view");
});

test("Back and Forward synchronize the help tab query", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/help?tab=glossary");
  await expect(page.getByTestId("help-glossary")).toBeVisible();

  await page.getByRole("tab", { name: "Workflows" }).click();
  await expect(page.getByTestId("help-workflows")).toBeVisible();
  await expect(page).toHaveURL(/tab=workflows/);

  await page.goBack();
  await expect(page.getByTestId("help-glossary")).toBeVisible();
  await expect(page.getByTestId("help-workflows")).toHaveCount(0);

  await page.goForward();
  await expect(page.getByTestId("help-workflows")).toBeVisible();
});
