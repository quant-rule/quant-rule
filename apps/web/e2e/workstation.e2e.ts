import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

const PROFILES = [
  { profile_id: "default", name: "Default", datasets: 3, runs: 2, simulations: 1 },
];

test("the rail shows gateway state, navigation badges, and the colour legend", async ({ page }) => {
  await installFixture(page, { profiles: PROFILES });
  await page.goto("/#/overview");

  await expect(page.getByTestId("rail-status")).toContainText("connected");
  await expect(page.getByTestId("nav-badge-datasets")).toHaveText("3");
  await expect(page.getByTestId("nav-badge-runs")).toHaveText("2");
  await expect(page.getByTestId("nav-badge-simulation")).toHaveText("1");

  await page.getByTestId("color-legend-open").click();
  const legend = page.getByTestId("color-legend");
  await expect(legend).toBeVisible();
  await expect(legend).toContainText("Semantic colour");
  await expect(legend.getByTestId("color-legend-table")).toContainText("positive");
  await expect(legend.getByTestId("color-legend-table")).toContainText("Profit, win, pass, long, success");
  await expect(legend.getByTestId("color-legend-table")).toContainText("Avoid");
  await expect(legend.getByTestId("color-legend-table")).toContainText("AA on panel and background");
  await page.keyboard.press("Escape");
  await expect(legend).toHaveCount(0);
});

test("a status badge carries a word, a glyph, and a tone", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/connection");
  const badge = page.getByTestId("connection-state");
  await expect(badge).toContainText("connected");
  await expect(badge.locator(".glyph")).toHaveText("✓");
  await expect(badge.locator(".badge")).toHaveClass(/ok/);
});

test("the account menu exposes identity, sessions, and the legend", async ({ page }) => {
  await installFixture(page, {
    auth: { mode: "accounts", signedIn: true },
    profiles: PROFILES,
  });
  await page.goto("/#/overview");

  await page.getByTestId("user-menu-open").click();
  const menu = page.getByTestId("user-menu");
  await expect(menu).toBeVisible();
  await expect(menu).toContainText("Identity");
  await expect(menu).toContainText("Sessions");
  await expect(menu).toContainText("Colour legend");
  await expect(menu).toContainText("Sign out");

  await menu.getByRole("menuitem", { name: "Identity" }).click();
  await expect(page.getByTestId("account-show")).toBeVisible();
  await expect(page.getByTestId("identity-default")).toContainText("default");
  await expect(page.getByTestId("identity-active")).toContainText("default");
});
