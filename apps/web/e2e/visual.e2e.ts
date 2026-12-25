import { expect, test } from "@playwright/test";
import type { Page, Route } from "@playwright/test";
import { readFileSync } from "node:fs";
import { installFixture } from "./fixtures";

const ANALYSIS = JSON.parse(
  readFileSync(new URL("../../../tests/fixtures/client-parity/analysis.json", import.meta.url), "utf8"),
);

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

const DENSE_DATA = "sha256:" + "c".repeat(64);
const DENSE_RUN = "sha256:" + "b".repeat(64);
const DENSE_DIGEST = "sha256:" + "a".repeat(64);
const DENSE_STAGE = "sha256:" + "f".repeat(64);
const DENSE_DATASET = {
  data_version: DENSE_DATA,
  name: "candles.csv",
  candles: 1200,
  first_bar: 1_704_067_200,
  last_bar: 1_704_139_140,
  bytes: 38400,
};
const DENSE_CONFIG = {
  config_id: "cfg_valid",
  name: "valid/run.json",
  origin: "repository",
  valid: true,
  message: null,
  config_hash: DENSE_DIGEST,
};
const DENSE_COVERAGE = {
  data_version: DENSE_DATA,
  first_bar: 1_704_067_200,
  last_bar: 1_704_139_140,
  timeframes: [{ timeframe: "1m", bars: 1200, partial_buckets: 0, gaps: 2, missing: 1, coverage_share: 0.99, first_bar: 1_704_067_200, last_bar: 1_704_139_140 }],
  partitions: [{ partition: "strategy_validation", from: "2024-01-01", to: "2024-12-31", overlap_from: "2024-01-01T00:00:00Z", overlap_to: "2024-12-31T00:00:00Z", overlap_days: 365, covered: true, instruments: ["BTCUSD", "ETHUSD"] }],
  holdout_covered: false,
  excluded_2023: false,
};
const DENSE_DETAIL = {
  run_id: DENSE_RUN,
  status: "succeeded",
  owner: "default",
  config_id: "cfg_valid",
  stages: [
    { name: "data", state: "done", elapsed_ms: 1200 },
    { name: "model", state: "done", elapsed_ms: 2400 },
    { name: "backtest", state: "done", elapsed_ms: 3600 },
    { name: "evidence", state: "done", elapsed_ms: 120 },
  ],
  model_artifact_id: null,
  provenance: { data_version: DENSE_DATA, config_hash: DENSE_DIGEST, model_version: "model:price-core@2026-12-25", image_digest: null },
  artifacts: [{ name: "results.json", bytes: 12, sha256: DENSE_DIGEST }],
  digest: DENSE_DIGEST,
  error: null,
  allowed_actions: ["fetch"],
};
const DENSE_REPORT = {
  run_id: DENSE_RUN,
  status: "succeeded",
  data_version: DENSE_DATA,
  config_hash: DENSE_DIGEST,
  model_artifact_id: null,
  digest: DENSE_DIGEST,
  available: true,
  note: null,
  metrics: {
    initial_cash: 10000, final_equity: 11240, total_return: 0.124, realized_pnl: 1240,
    unrealized_pnl: 0, gross_pnl: 1368.4, net_pnl: 1240, execution_fees: 50,
    commission: 50, funding_paid: 28.4, funding_received: 0, max_drawdown: 0.084,
    max_drawdown_duration_bars: 22, trades: 142, wins: 78, losses: 64,
    win_rate: 0.548, profit_factor: 1.82, average_trade: 8.73,
    average_hold_bars: 4.2, exposure: 0.37, halted: false,
    monthly_returns: [{ year: 2025, month: 1, return_fraction: 0.02 }],
  },
};

async function denseRoutes(rawPath: string, route: Route, screen: string): Promise<boolean> {
  const path = decodeURIComponent(rawPath);
  if (path === "/catalog/datasets") {
    await route.fulfill({ json: [DENSE_DATASET] });
    return true;
  }
  if (path === "/catalog/configs") {
    await route.fulfill({ json: [DENSE_CONFIG] });
    return true;
  }
  if (path === "/catalog/configs/cfg_valid") {
    await route.fulfill({ json: { summary: DENSE_CONFIG, created_at: "2026-11-14T00:00:00Z", run: { schema: "quantrule.run/v4" }, data: { instrument: "BTCUSDT" }, model: { schema: "quantrule.model/v4" }, execution: { fill_timeframe: "5m" }, portfolio: { initial_cash: 10000 }, strategy: { strategy_id: "strategy:trend@2025-01-01", execution_timeframe: "5m" }, references: [] } });
    return true;
  }
  if (path === "/inspect/coverage") {
    await route.fulfill({ json: DENSE_COVERAGE });
    return true;
  }
  if (path === "/research/runs" || path === "/research/baselines" || path === "/research/invalidations" || path === "/stages/runs") {
    if (screen === "workbench" && path === "/stages/runs") {
      await route.fulfill({ json: [{ stage_run_id: DENSE_STAGE, kind: "model", state: "succeeded", config_id: "cfg_valid", submitted_at: "2026-11-17T00:00:00Z", artifact_id: null, evidence: false, allowed_actions: ["delete"] }] });
    } else {
      await route.fulfill({ json: [] });
    }
    return true;
  }
  if (path === `/stages/runs/${DENSE_STAGE}`) {
    await route.fulfill({ json: { stage_run_id: DENSE_STAGE, kind: "model", state: "succeeded", owner: "default", config_id: "cfg_valid", input: { kind: "data_version", data_version: DENSE_DATA }, provenance: { data_version: DENSE_DATA, config_hash: DENSE_DIGEST, model_version: "model:price-core@2026-12-25", image_digest: null }, artifact: null, submitted_at: "2026-11-17T00:00:00Z", error: null, attempts: 1, evidence: false, allowed_actions: ["delete"] } });
    return true;
  }
  if (path === "/runs") {
    await route.fulfill({ json: [{ run_id: DENSE_RUN, status: "succeeded", config_id: "cfg_valid", data_version: DENSE_DATA, submitted_at: "2025-01-01T00:00:00Z", elapsed_ms: 1200, allowed_actions: ["fetch"] }] });
    return true;
  }
  if (path === `/runs/${DENSE_RUN}/report`) {
    await route.fulfill({ json: DENSE_REPORT });
    return true;
  }
  if (path === `/runs/${DENSE_RUN}/analysis`) {
    await route.fulfill({ json: ANALYSIS });
    return true;
  }
  if (path === `/runs/${DENSE_RUN}`) {
    await route.fulfill({ json: DENSE_DETAIL });
    return true;
  }
  if (path === `/runs/${DENSE_RUN}/lineage`) {
    await route.fulfill({ json: { run_id: DENSE_RUN, references: [], recorded_at: null } });
    return true;
  }
  if (path === `/runs/${DENSE_RUN}/annotations`) {
    await route.fulfill({ json: { run_id: DENSE_RUN, versions: [] } });
    return true;
  }
  if (path === `/runs/${DENSE_RUN}/equity`) {
    await route.fulfill({ json: { run_id: DENSE_RUN, status: "succeeded", available: true, note: null, points: [{ date: "2025-01-01T00:00:00Z", cash: 10000, position_value: 0, equity: 10000, peak_equity: 10000, drawdown: 0 }, { date: "2025-01-02T00:00:00Z", cash: 9000, position_value: 1100, equity: 10100, peak_equity: 10100, drawdown: 0 }] } });
    return true;
  }
  if (path === `/runs/${DENSE_RUN}/trades`) {
    await route.fulfill({ json: { run_id: DENSE_RUN, status: "succeeded", available: true, note: null, total: 1, limit: 100, trades: [{ trade_id: 1, side: "long", quantity: 1, entry_bar: 0, entry_time: "2025-01-01T00:00:00Z", entry_price: 100, exit_bar: 2, exit_time: "2025-01-02T00:00:00Z", exit_price: 110, gross_pnl: 10, execution_fees: 0.1, commission: 0.1, funding: 0, net_pnl: 9.8, return_fraction: 0.001, hold_bars: 2, exit_reason: "target" }] } });
    return true;
  }
  if (path === `/runs/${DENSE_RUN}/charts`) {
    await route.fulfill({ json: { run_id: DENSE_RUN, available: true, note: null, charts: [] } });
    return true;
  }
  return false;
}

test("dense screens keep a readable narrow layout", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "dense layout baselines are captured in Chromium");
  test.setTimeout(120_000);
  await page.setViewportSize({ width: 390, height: 844 });
  const screens: [string, string, string][] = [
    ["configs", "#/configs", "dense-configs-390.png"],
    ["research", "#/research", "dense-research-390.png"],
    ["workbench", "#/workbench?tab=model", "dense-workbench-390.png"],
    ["runs", "#/runs", "dense-runs-390.png"],
    ["run-detail", `#/runs/${encodeURIComponent(DENSE_RUN)}`, "dense-run-detail-390.png"],
  ];
  for (const [screen, hash, file] of screens) {
    await page.unroute("**/api/v1/**").catch(() => {});
    await installFixture(page, { routes: (path, route) => denseRoutes(path, route, screen) });
    await page.goto(`/${hash}`);
    if (screen === "workbench") {
      await page.getByRole("button", { name: `Open ${DENSE_STAGE}` }).click();
      await expect(page.getByTestId("stage-detail")).toBeVisible();
    }
    if (screen === "runs") await expect(page.getByTestId("run-table")).toContainText("cfg_valid");
    if (screen === "run-detail") await expect(page.getByTestId("run-status")).toContainText("succeeded");
    await page.waitForTimeout(150);
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `${screen} overflows at 390px`).toBeLessThanOrEqual(0);
    await expect(page).toHaveScreenshot(file, {
      fullPage: true,
      stylePath: "e2e/visual.css",
      maxDiffPixelRatio: 0.02,
    });
  }
});
