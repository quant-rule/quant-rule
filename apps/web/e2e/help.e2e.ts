import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

test("loads the help contract from a direct link", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/help");

  await expect(page.getByRole("heading", { name: "Command reference" })).toBeVisible();
  await expect(page.getByTestId("help-table")).toContainText("simulation check show");
  await expect(page.getByTestId("help-table")).toContainText("--chart");
  await expect(page.getByTestId("help-table")).toContainText("stored check table and verdict");
});

test("a section link is addressable", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/operations");
  await expect(page.getByRole("heading", { name: "Operations", level: 1 })).toBeVisible();
});
