import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

/**
 * The analysis and chart routes through the browser.
 *
 * The run detail opens the Analysis tab from a URL, the Charts tab lists the
 * manifest, and both the single-SVG and ZIP downloads use the canonical
 * evidence routes. The browser never computes a metric or a chart number.
 */

const DIGEST = "sha256:" + "a".repeat(64);
const RUN = "sha256:" + "b".repeat(64);
const DATA = "sha256:" + "c".repeat(64);

function detail() {
  return {
    run_id: RUN,
    status: "succeeded",
    owner: "default",
    config_id: "cfg_abc",
    stages: [
      { name: "data", state: "done", elapsed_ms: 1200 },
      { name: "model", state: "done", elapsed_ms: 2400 },
      { name: "backtest", state: "done", elapsed_ms: 3600 },
      { name: "evidence", state: "done", elapsed_ms: 120 },
    ],
    model_artifact_id: null,
    provenance: {
      data_version: DATA,
      config_hash: DIGEST,
      model_version: "M1.0",
      image_digest: DIGEST,
    },
    artifacts: [],
    digest: DIGEST,
    error: null,
    allowed_actions: ["fetch"],
  };
}

function analysis() {
  return {
    schema: "quantrule.run-analysis/v1",
    run_id: RUN,
    status: "succeeded",
    available: true,
    note: null,
    source_digest: DIGEST,
    sources: [{ name: "portfolio/metrics.json", sha256: DIGEST }],
    period: { from: "2025-01-01T00:00:00Z", to: "2025-12-31T00:00:00Z", days: 365, observations: 252 },
    assumptions: {
      risk_free_rate: 0,
      confidence: 0.95,
      bootstrap_resamples: 5000,
      monte_carlo_paths: 5000,
      seed: 0,
      periods_per_year: 252,
      benchmark_basis: "price_return_no_costs",
      regime_rule: "trailing_20d_2pct_median_vol",
    },
    metrics: [
      { id: "total_return", section: "returns", value: 0.124, unit: "fraction", direction: "higher", source: "published", status: "available", reason: null, observations: 252 },
      { id: "win_rate", section: "trades", value: 0.548, unit: "fraction", direction: "higher", source: "published", status: "available", reason: null, observations: 142 },
      { id: "max_drawdown", section: "risk", value: 0.084, unit: "fraction", direction: "lower", source: "published", status: "available", reason: null, observations: 252 },
    ],
    checks: [{ id: "look_ahead_bias", status: "covered_by_test_suite", reason: "workspace_causality_tests" }],
    monthly_returns: [],
    yearly_returns: [],
    regimes: [],
  };
}

const MANIFEST = {
  run_id: RUN,
  available: true,
  note: null,
  charts: [
    { id: "equity", section: "returns", available: true, reason: null },
    { id: "trade_pnl", section: "trades", available: true, reason: null },
    { id: "benchmark", section: "benchmark", available: true, reason: null },
  ],
};

const SVG = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 540"><rect width="960" height="540" fill="#f7f7f4"/><path d="M72 400 L480 300 L928 180" fill="none" stroke="#1f4fd8" stroke-width="3"/></svg>`;

test("the analysis tab reads the derived route and filters by section", async ({ page }) => {
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/runs") {
        await route.fulfill({ json: [{ run_id: RUN, status: "succeeded", config_id: "cfg_abc", data_version: DATA, submitted_at: "2025-01-01T00:00:00Z", elapsed_ms: 1200 }] });
        return true;
      }
      if (path === `/runs/${RUN}`) { await route.fulfill({ json: detail() }); return true; }
      if (path === `/runs/${RUN}/analysis`) { await route.fulfill({ json: analysis() }); return true; }
      return false;
    },
  });
  await page.goto(`/#/runs/${RUN}?tab=analysis`);
  await expect(page.getByTestId("run-analysis")).toBeVisible();
  await expect(page.getByTestId("analysis-section")).toHaveValue("summary");
  await expect(page.getByTestId("analysis-summary-note")).toBeVisible();
  await expect(page.getByTestId("analysis-table")).toHaveCount(0);
  await expect(page.getByTestId("analysis-kpis")).toContainText("Win rate");
  await page.getByTestId("analysis-section").selectOption("risk");
  await expect(page.getByTestId("analysis-table")).toContainText("max_drawdown");
  await page.getByTestId("analysis-definition-max_drawdown").click();
  await expect(page.getByTestId("analysis-definition")).toContainText("drawdown");
  await expect(page.getByTestId("analysis-definition")).toContainText("direction lower");
  await expect(page.getByTestId("analysis-table")).not.toContainText("win_rate");
});

test("the charts tab downloads one SVG and the canonical ZIP", async ({ page }) => {
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/runs") {
        await route.fulfill({ json: [{ run_id: RUN, status: "succeeded", config_id: "cfg_abc", data_version: DATA, submitted_at: "2025-01-01T00:00:00Z", elapsed_ms: 1200 }] });
        return true;
      }
      if (path === `/runs/${RUN}`) { await route.fulfill({ json: detail() }); return true; }
      if (path === `/runs/${RUN}/charts`) { await route.fulfill({ json: MANIFEST }); return true; }
      if (path.startsWith(`/runs/${RUN}/charts/`) && !path.endsWith("/charts.zip")) {
        await route.fulfill({ contentType: "image/svg+xml", body: SVG });
        return true;
      }
      if (path === `/runs/${RUN}/charts.zip`) {
        await route.fulfill({ contentType: "application/zip", body: Buffer.from("PK\x03\x04fixture") });
        return true;
      }
      return false;
    },
  });
  await page.goto(`/#/runs/${RUN}?tab=charts`);
  await expect(page.getByTestId("run-charts")).toBeVisible();
  await expect(page.getByTestId("chart-equity")).toContainText("Equity");
  await expect(page.getByTestId("chart-trade_pnl")).toContainText("Trade net P&L");
  await expect(page.getByTestId("chart-source-equity")).toContainText("quantrule run equity");
  await expect(page.getByTestId("chart-source-equity")).toContainText("quantrule run charts");
  await expect(page.getByTestId("chart-source-trade_pnl")).toContainText("quantrule run trades");

  const zip = page.waitForEvent("download");
  await page.getByTestId("charts-download-all").click();
  const zipDownload = await zip;
  expect(zipDownload.suggestedFilename()).toContain("charts.zip");

  const one = page.waitForEvent("download");
  await page.getByTestId("chart-equity").getByRole("button", { name: "SVG" }).click();
  const oneDownload = await one;
  expect(oneDownload.suggestedFilename()).toBe("equity.svg");
});
