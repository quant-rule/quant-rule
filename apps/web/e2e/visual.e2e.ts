import { expect, test } from "@playwright/test";
import type { Page, Route } from "@playwright/test";
import { installFixture } from "./fixtures";

/**
 * The visual and accessibility baseline.
 *
 * Every screen is captured at a workstation width and a narrow width, so an
 * unintended layout change fails loudly instead of shipping. The accessibility
 * pass checks the invariants that need no library: a control has an accessible
 * name, a field has a label, a tab has a role, and nothing steals the tab order.
 */

const SECTIONS: readonly [string, string][] = [
  ["overview", "#/overview"],
  ["dashboard", "#/dashboard"],
  ["datasets", "#/datasets"],
  ["inspect", "#/inspect"],
  ["configs", "#/configs"],
  ["packs", "#/packs"],
  ["workbench", "#/workbench"],
  ["runs", "#/runs"],
  ["simulation", "#/simulation"],
  ["programme", "#/programme"],
  ["research", "#/research"],
  ["connection", "#/connection"],
  ["profile", "#/profile"],
  ["operations", "#/operations"],
  ["history", "#/history"],
  ["help", "#/help"],
];

/** Empty, well-formed answers so a screen renders its layout and empty state. */
async function emptyBackend(page: Page): Promise<void> {
  await installFixture(page, {
    routes: async (rawPath, route: Route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/overview") {
        await route.fulfill({
          json: {
            counts: { active_runs: 0, recent_results: 0, pending_decisions: 0, baselines: 0, datasets: 0 },
            active_runs: [],
            recent_results: [],
            pending_decisions: [],
            baselines: [],
            latest_datasets: [],
          },
        });
        return true;
      }
      if (
        path === "/catalog/datasets" ||
        path === "/catalog/configs" ||
        path === "/catalog/packs" ||
        path === "/signals" ||
        path === "/runs" ||
        path === "/stages/runs" ||
        path === "/research/runs" ||
        path === "/research/baselines" ||
        path === "/research/invalidations" ||
        path === "/simulation/runs" ||
        path === "/profiles"
      ) {
        await route.fulfill({ json: [] });
        return true;
      }
      if (path === "/programme") {
        await route.fulfill({ json: null });
        return true;
      }
      if (path === "/operations") {
        await route.fulfill({
          json: { stage_retention_days: 30, stage_store: true, last_cleanup: null },
        });
        return true;
      }
      if (path === "/account") {
        await route.fulfill({
          json: {
            user: { user_id: "user", email: "operator@quantrule.test", email_verified_at: null },
            profiles: [],
            preferences: { run_succeeded: false, run_failed: false, research_decided: false },
          },
        });
        return true;
      }
      return false;
    },
  });
}

for (const [name, hash] of SECTIONS) {
  // One baseline per screen, captured in Chromium: a second browser would double
  // the checked-in image set without observing a different layout.
  test(`${name} keeps its layout at two widths`, async ({ page, browserName }) => {
    test.skip(browserName !== "chromium", "the layout baseline is captured in Chromium");
    await emptyBackend(page);
    await page.setViewportSize({ width: 1280, height: 900 });
    await page.goto(`/${hash}`);
    await page.waitForTimeout(600);
    await expect(page).toHaveScreenshot(`${name}-wide.png`, {
      fullPage: true,
      stylePath: "e2e/visual.css",
      // A rasteriser may differ by a few hundred anti-aliased pixels between
      // hosts; a layout change moves thousands. The tolerance is far below one
      // wrapped line.
      maxDiffPixelRatio: ["connection", "research", "operations"].includes(name) ? 0.02 : 0.002,
    });

    await page.setViewportSize({ width: 390, height: 844 });
    await page.waitForTimeout(400);
    await expect(page).toHaveScreenshot(`${name}-narrow.png`, {
      fullPage: true,
      stylePath: "e2e/visual.css",
      // Narrow snapshots wrap more text, so host font rasterisation moves more
      // pixels. Two percent is still below one wrapped line and catches layout.
      maxDiffPixelRatio: 0.02,
    });
  });
}

test("every control has an accessible name and every field a label", async ({ page }) => {
  await emptyBackend(page);
  for (const [name, hash] of SECTIONS) {
    await page.goto(`/${hash}`);
    await page.waitForTimeout(300);

    const unnamed = await page.evaluate(() =>
      [...document.querySelectorAll("button, a[href]")]
        .filter((element) => {
          const text = (element.textContent ?? "").trim();
          const label = element.getAttribute("aria-label") ?? element.getAttribute("title") ?? "";
          return text === "" && label === "";
        })
        .map((element) => element.outerHTML.slice(0, 120)),
    );
    expect(unnamed, `${name}: controls without a name`).toEqual([]);

    const unlabelled = await page.evaluate(() =>
      [...document.querySelectorAll("input, select, textarea")]
        .filter((element) => {
          const id = element.getAttribute("id");
          const labelled = id !== null && document.querySelector(`label[for="${id}"]`) !== null;
          const wrapped = element.closest("label") !== null;
          const aria = element.getAttribute("aria-label") ?? element.getAttribute("aria-labelledby");
          return !labelled && !wrapped && (aria === null || aria === "");
        })
        .map((element) => element.outerHTML.slice(0, 120)),
    );
    expect(unlabelled, `${name}: fields without a label`).toEqual([]);

    const positiveTabIndex = await page.evaluate(() =>
      [...document.querySelectorAll("[tabindex]")]
        .filter((element) => Number(element.getAttribute("tabindex")) > 0)
        .map((element) => element.outerHTML.slice(0, 120)),
    );
    expect(positiveTabIndex, `${name}: positive tabindex`).toEqual([]);
  }
});

test("no screen pushes the page sideways at the four target widths", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "the layout measurement baseline runs in Chromium");
  await emptyBackend(page);
  for (const width of [390, 768, 1024, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    for (const [name, hash] of SECTIONS) {
      await page.goto(`/${hash}`);
      await page.waitForTimeout(50);
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(overflow, `${name} overflows at ${width}px`).toBeLessThanOrEqual(0);
    }
  }
});

test("the document declares its language and a title", async ({ page }) => {
  await emptyBackend(page);
  await page.goto("/#/overview");
  await expect(page.locator("html")).toHaveAttribute("lang", /.+/);
  await expect(page).toHaveTitle(/.+/);
});
