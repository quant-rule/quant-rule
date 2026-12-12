import { expect, test } from "@playwright/test";
import { readFileSync } from "node:fs";
import { installFixture } from "./fixtures";

const RUN = "sha256:" + "b".repeat(64);
const DIGEST = "sha256:" + "a".repeat(64);

const SHARED_ANALYSIS = JSON.parse(
  readFileSync(new URL("../../../tests/fixtures/client-parity/analysis.json", import.meta.url), "utf8"),
);

function analysis() {
  return SHARED_ANALYSIS;
}

function report() {
  return {
    run_id: RUN,
    status: "succeeded",
    data_version: DIGEST,
    config_hash: DIGEST,
    model_artifact_id: null,
    digest: DIGEST,
    available: true,
    note: null,
    metrics: {
      initial_cash: 10000,
      final_equity: 11240,
      total_return: 0.124,
      realized_pnl: 1240,
      unrealized_pnl: 0,
      gross_pnl: 1368.4,
      net_pnl: 1240,
      execution_fees: 50,
      commission: 50,
      funding_paid: 28.4,
      funding_received: 0,
      max_drawdown: 0.084,
      max_drawdown_duration_bars: 22,
      trades: 142,
      wins: 78,
      losses: 64,
      win_rate: 0.548,
      profit_factor: 1.82,
      average_trade: 8.73,
      average_hold_bars: 4.2,
      exposure: 0.37,
      halted: false,
      monthly_returns: [{ year: 2025, month: 1, return_fraction: 0.02 }],
    },
  };
}

test("dashboard renders a published result and a derived analysis", async ({ page }) => {
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/runs") {
        await route.fulfill({ json: [{ run_id: RUN, status: "succeeded", config_id: "cfg_abc", data_version: DIGEST, submitted_at: "2025-01-01T00:00:00Z", elapsed_ms: 1200 }] });
        return true;
      }
      if (path === `/runs/${RUN}/analysis`) { await route.fulfill({ json: analysis() }); return true; }
      if (path === `/runs/${RUN}/report`) { await route.fulfill({ json: report() }); return true; }
      if (path === `/runs/${RUN}/equity`) {
        await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: true, note: null, points: [
          { date: "2025-01-01T00:00:00Z", cash: 10000, position_value: 0, equity: 10000, peak_equity: 10000, drawdown: 0 },
          { date: "2025-01-02T00:00:00Z", cash: 9000, position_value: 1100, equity: 10100, peak_equity: 10100, drawdown: 0 },
          { date: "2025-01-03T00:00:00Z", cash: 9200, position_value: 1100, equity: 10300, peak_equity: 10300, drawdown: 0 },
        ] } });
        return true;
      }
      if (path.startsWith(`/runs/${RUN}/trades`)) {
        await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: true, note: null, total: 2, limit: 1000, trades: [
          { trade_id: 1, side: "long", quantity: 1, entry_bar: 0, entry_time: "2025-01-01T00:00:00Z", entry_price: 100, exit_bar: 2, exit_time: "2025-01-02T00:00:00Z", exit_price: 110, gross_pnl: 10, execution_fees: 0.1, commission: 0.1, funding: 0, net_pnl: 9.8, return_fraction: 0.001, hold_bars: 2, exit_reason: "target" },
          { trade_id: 2, side: "short", quantity: 1, entry_bar: 3, entry_time: "2025-01-03T00:00:00Z", entry_price: 105, exit_bar: 4, exit_time: "2025-01-04T00:00:00Z", exit_price: 101, gross_pnl: 4, execution_fees: 0.1, commission: 0.1, funding: 0, net_pnl: 3.8, return_fraction: 0.0004, hold_bars: 1, exit_reason: "strategy" },
        ] } });
        return true;
      }
      if (path === `/runs/${RUN}/charts`) {
        await route.fulfill({ json: { run_id: RUN, available: true, note: null, charts: [
          { id: "equity", section: "returns", available: true, reason: null },
          { id: "trade_pnl", section: "trades", available: true, reason: null },
          { id: "trade_return", section: "trades", available: true, reason: null },
          { id: "benchmark", section: "benchmark", available: true, reason: null },
        ] } });
        return true;
      }
      if (path.startsWith(`/runs/${RUN}/charts/`) && !path.endsWith("/charts.zip")) {
        await route.fulfill({ contentType: "image/svg+xml", body: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 540"><rect width="960" height="540" fill="#f7f7f4"/><path d="M72 400 L480 300 L928 180" fill="none" stroke="#1f4fd8" stroke-width="3"/></svg>` });
        return true;
      }
      if (path === "/overview") {
        await route.fulfill({ json: { counts: { active_runs: 0, recent_results: 1, pending_decisions: 0, baselines: 0, datasets: 1 }, active_runs: [], recent_results: [], pending_decisions: [], baselines: [], latest_datasets: [] } });
        return true;
      }
      return false;
    },
  });
  await page.setViewportSize({ width: 1440, height: 1100 });
  await page.goto("/#/dashboard");
  await expect(page.getByTestId("dashboard-kpis")).toContainText("Win rate");
  await expect(page.getByTestId("dashboard-kpis")).toContainText("54.80%");
  await expect(page.getByTestId("dashboard-kpis")).toContainText("Profit factor");
  await expect(page.getByTestId("dashboard-distributions")).toBeVisible();
  await expect(page.getByTestId("dashboard-chart-equity")).toContainText("Equity");
  await expect(page.getByTestId("dashboard-distributions")).toContainText("Equity, trade distribution, and benchmark");
  await expect(page.getByTestId("dashboard-chart-trade_pnl")).toContainText("Trade net P&L");
  await expect(page.getByTestId("dashboard-chart-trade_return")).toContainText("Trade return");
  await expect(page.getByTestId("dashboard-chart-benchmark")).toContainText("Benchmark");
  await expect(page.getByTestId("dashboard-risk-statistics")).toContainText("Max drawdown");
  await expect(page.getByTestId("dashboard-risk-statistics")).toContainText("Statistical reliability");
  const firstKpi = page.getByTestId("dashboard-kpis").locator(".stat").first();
  await expect(firstKpi).toHaveAttribute("title", /.+/);
  await page.screenshot({ path: "test-results/dashboard-data-wide.png", fullPage: true });
});
