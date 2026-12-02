import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

test("loads the help contract from a direct link", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/help");

  await expect(page.getByRole("heading", { name: "Command reference" })).toBeVisible();
  await expect(page.getByTestId("help-table")).toContainText("simulation check show");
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

test("renders the generated glossary and workflow topics", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/help");

  const glossary = page.getByTestId("help-glossary");
  await expect(glossary).toContainText("Glossary");
  await expect(glossary).toContainText("data_version");
  await expect(glossary).toContainText("Content identity of the normalized candles");
  await expect(glossary).toContainText("model, strategy, or portfolio");
  await expect(glossary).not.toContainText("data, model, backtest, or evidence");

  const workflows = page.getByTestId("help-workflows");
  await expect(workflows).toContainText("Workflow selection");
  await expect(workflows).toContainText("Test a strategy hypothesis");
  await expect(workflows).toContainText("Strategy Research");
  await expect(workflows).toContainText("run submit");
});
