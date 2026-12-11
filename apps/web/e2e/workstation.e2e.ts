import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

test("the profile hub splits identity, profiles, sessions, and notifications", async ({ page }) => {
  await installFixture(page, {
    auth: { mode: "accounts", signedIn: true },
    profiles: [
      { profile_id: "default", name: "Default", datasets: 0, runs: 0, simulations: 0 },
    ],
  });
  await page.goto("/#/profile");
  await expect(page.getByTestId("profile-hub")).toBeVisible();
  await expect(page.getByTestId("account-show")).toBeVisible();

  await page.getByRole("tab", { name: "Research profiles" }).click();
  await expect(page.getByTestId("profile-create")).toBeVisible();

  await page.getByRole("tab", { name: "Sessions" }).click();
  await expect(page.getByTestId("auth-session-list")).toBeVisible();

  await page.getByRole("tab", { name: "Notifications" }).click();
  await expect(page.getByTestId("account-notify")).toBeVisible();
});

test("the old account and profiles links redirect to the profile hub", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/account");
  await expect(page.getByTestId("profile-hub")).toBeVisible();
  await page.goto("/#/profiles");
  await expect(page.getByTestId("profile-hub")).toBeVisible();
});

test("every panel opens its own guide, and the theme toggle switches paper", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/dashboard");
  await page.getByTestId("panel-guide-dashboard").click();
  await expect(page.getByRole("dialog", { name: "Dashboard" })).toBeVisible();
  await expect(page.getByRole("dialog", { name: "Dashboard" }).getByText("trade and benchmark distributions")).toBeVisible();
  await page.getByRole("button", { name: "Close panel guide" }).click();

  await page.getByTestId("theme-toggle").click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
});
