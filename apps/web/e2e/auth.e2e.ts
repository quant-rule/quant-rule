import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

test("an email code signs in and a sign-out returns to the login screen", async ({ page }) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
    profiles: [
      { profile_id: "alice-research", name: "Alice research", datasets: 0, runs: 0, simulations: 0 },
    ],
  });

  await page.goto("/");
  await expect(page.getByTestId("auth-login")).toBeVisible();
  await expect(page.getByTestId("auth-status")).toHaveAttribute("data-value", "accounts");

  await page.getByLabel("Email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in link" }).click();
  await expect(page.getByTestId("auth-verify")).toBeVisible();
  await page.getByLabel("Sign-in code").fill("ABCD-EFGH");
  await page.getByRole("button", { name: "Sign in" }).click();

  await expect(page.getByRole("navigation", { name: "Sections" })).toBeVisible();
  await expect(page.getByText("alice@quantrule.test")).toBeVisible();

  await page.getByRole("button", { name: /^Account/ }).click();
  await expect(page.getByTestId("account-show")).toBeVisible();
  await expect(page.getByTestId("auth-whoami")).toContainText("alice@quantrule.test");

  await page.getByTestId("auth-logout").click();
  await expect(page.getByTestId("auth-login")).toBeVisible();
});

test("a failed sign-out keeps the session and shows a retryable error", async ({ page }) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
    profiles: [
      { profile_id: "alice-research", name: "Alice research", datasets: 0, runs: 0, simulations: 0 },
    ],
  });

  await page.goto("/");
  await page.getByLabel("Email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in link" }).click();
  await page.getByLabel("Sign-in code").fill("ABCD-EFGH");
  await page.getByRole("button", { name: "Sign in" }).click();
  await page.getByRole("button", { name: /^Account/ }).click();
  await expect(page.getByTestId("account-show")).toBeVisible();

  await page.route("**/api/v1/auth/logout", (route) => route.abort());
  await page.getByTestId("auth-logout").click();

  await expect(page.getByTestId("account-show")).toBeVisible();
  await expect(page.getByText(/sign-out was not confirmed/)).toBeVisible();
});

test("a link fragment completes the sign-in without a code", async ({ page }) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
  });

  await page.goto("/#token=fixture-link-token");
  await expect(page.getByTestId("auth-link-confirm")).toBeVisible();
  await expect(page.getByRole("navigation", { name: "Sections" })).toHaveCount(0);

  await page.getByRole("button", { name: "Continue with link" }).click();
  await expect(page.getByRole("navigation", { name: "Sections" })).toBeVisible();
  await expect(page.getByText("alice@quantrule.test")).toBeVisible();
});
