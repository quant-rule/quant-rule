import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

const PROFILES = [
  { profile_id: "default", name: "Default", datasets: 3, runs: 2, simulations: 1 },
];

test("the masthead shows gateway state, group badges, and the colour legend", async ({ page }) => {
  await installFixture(page, {
    profiles: PROFILES,
    health: { state: "degraded" },
    routes: async (path, route) => {
      if (path === "/overview") {
        await route.fulfill({
          json: {
            counts: {
              active_runs: 2,
              recent_results: 4,
              pending_decisions: 3,
              baselines: 1,
              datasets: 3,
            },
            active_runs: [],
            recent_results: [],
            pending_decisions: [],
            baselines: [],
            latest_datasets: [],
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/#/overview");

  await expect(page.getByTestId("gateway-status")).toContainText("degraded");
  await expect(page.getByTestId("nav-group-badge-backtest")).toHaveText("2");
  await expect(page.getByTestId("nav-group-badge-research")).toHaveText("3");
  await expect(page.getByTestId("nav-group-badge-system")).toHaveText("!");

  await page.getByTestId("color-legend-open").click();
  const legend = page.getByTestId("color-legend");
  await expect(legend).toBeVisible();
  await expect(page.getByRole("button", { name: "Close colour legend" })).toBeFocused();
  await expect(legend).toContainText("Semantic colour");
  await expect(legend.getByTestId("color-legend-table")).toContainText("positive");
  await expect(legend.getByTestId("color-legend-table")).toContainText("Profit, win, pass, long, success");
  await expect(legend.getByTestId("color-legend-table")).toContainText("Avoid");
  await expect(legend.getByTestId("color-legend-table")).toContainText("AA on panel and background");
  await page.keyboard.press("Escape");
  await expect(legend).toHaveCount(0);
  await expect(page.getByTestId("color-legend-open")).toBeFocused();
});

test("the group tabs drive the screen tabs and the route", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/overview");
  await expect(page.getByTestId("nav-group-home")).toHaveAttribute("aria-current", "page");
  await expect(page.getByTestId("nav-screen-overview")).toHaveAttribute("aria-current", "page");
  await expect(page.getByTestId("nav-screen-dashboard")).toBeVisible();

  await page.getByTestId("nav-group-data").click();
  await expect.poll(() => new URL(page.url()).hash).toBe("#/datasets");
  await expect(page.getByTestId("nav-group-data")).toHaveAttribute("aria-current", "page");
  await expect(page.getByTestId("nav-screen-datasets")).toHaveAttribute("aria-current", "page");
  await expect(page.getByTestId("nav-screen-inspect")).toBeVisible();
  await expect(page.getByTestId("breadcrumb")).toContainText("Datasets");

  await page.getByTestId("nav-screen-inspect").click();
  await expect.poll(() => new URL(page.url()).hash).toBe("#/inspect");
  await expect(page.getByTestId("nav-screen-inspect")).toHaveAttribute("aria-current", "page");
  await expect(page.getByTestId("breadcrumb")).toContainText("Inspect");
});

test("the primary tabs are keyboard operable", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/overview");
  const data = page.getByTestId("nav-group-data");
  await data.focus();
  await page.keyboard.press("Enter");
  await expect.poll(() => new URL(page.url()).hash).toBe("#/datasets");
  await expect(data).toBeFocused();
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
