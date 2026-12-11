import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

test("the profile hub, guide drawer, and theme toggle work", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/profile");
  await expect(page.getByTestId("profile-hub")).toBeVisible();
  await page.getByRole("tab", { name: "Research profiles" }).click();
  await expect(page.getByTestId("profile-create")).toBeVisible();

  await page.getByTestId("panel-guide-open").click();
  await expect(page.getByRole("dialog", { name: "Profile" })).toBeVisible();
  await expect(page.getByRole("dialog", { name: "Profile" }).getByText("organisational scope")).toBeVisible();
  await page.getByRole("button", { name: "Close panel guide" }).click();

  await page.getByTestId("theme-toggle").click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
});
