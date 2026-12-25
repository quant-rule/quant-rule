import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";
import { openScreen } from "./navigation";

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const RUN = "sha256:" + "b".repeat(64);
const CONFIG = "sha256:" + "d".repeat(64);

const DATASET = {
  data_version: DATA,
  name: "candles.csv",
  candles: 20,
  first_bar: 1_704_067_200,
  last_bar: 1_704_068_340,
  bytes: 640,
};

const CONFIG_SUMMARY = {
  config_id: "cfg_valid",
  name: "valid/run.json",
  origin: "repository",
  valid: true,
  message: null,
  config_hash: CONFIG,
};

const CONFIG_DETAIL = {
  summary: CONFIG_SUMMARY,
  created_at: "2026-11-14T00:00:00Z",
  run: { schema: "quantrule.run/v4" },
  data: { instrument: "BTCUSDT", from: 1_704_067_200, to: 1_704_068_340 },
  model: { schema: "quantrule.model/v4" },
  execution: { fill_timeframe: "5m" },
  portfolio: { initial_cash: 10000 },
  strategy: { strategy_id: "strategy:trend@2025-01-01", execution_timeframe: "5m" },
  references: [],
};

const COVERAGE = {
  data_version: DATA,
  first_bar: 1_704_067_200,
  last_bar: 1_704_068_340,
  timeframes: [{ timeframe: "1m", bars: 20, partial_buckets: 0, gaps: 0, missing: 0, coverage_share: 1, first_bar: 1_704_067_200, last_bar: 1_704_068_340 }],
  partitions: [{ partition: "strategy_validation", from: "2024-01-01", to: "2024-12-31", overlap_from: "2024-01-01T00:00:00Z", overlap_to: "2024-01-01T00:20:00Z", overlap_days: 1, covered: true, instruments: ["BTCUSD", "ETHUSD"] }],
  holdout_covered: false,
  excluded_2023: false,
};

const REPORT = {
  run_id: RUN,
  status: "succeeded",
  data_version: DATA,
  config_hash: CONFIG,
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

const ANALYSIS = {
  schema: "quantrule.run-analysis/v1",
  run_id: RUN,
  status: "succeeded",
  available: true,
  note: null,
  source_digest: DIGEST,
  sources: [],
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

const DETAIL = {
  run_id: RUN,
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
  provenance: { data_version: DATA, config_hash: CONFIG, model_version: "model:price-core@2026-12-25", image_digest: null },
  artifacts: [],
  digest: DIGEST,
  error: null,
  allowed_actions: ["fetch"],
};

const TRADE = {
  trade_id: 1,
  side: "long",
  quantity: 2,
  entry_bar: 10,
  entry_time: "2025-01-01T00:00:00Z",
  entry_price: 100,
  exit_bar: 20,
  exit_time: "2025-01-02T00:00:00Z",
  exit_price: 110,
  gross_pnl: 20,
  execution_fees: 1,
  commission: 2,
  funding: 0.5,
  net_pnl: 16.5,
  return_fraction: 0.00165,
  hold_bars: 10,
  exit_reason: "target",
};

test("researcher selects data, submits a backtest, evaluates it, inspects a trade and compares", async ({ page }) => {
  let submitted: Record<string, unknown> | null = null;
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/catalog/datasets") {
        await route.fulfill({ json: [DATASET] });
        return true;
      }
      if (path === `/catalog/datasets/${DATA}`) {
        await route.fulfill({ json: { summary: DATASET, object_key: "datasets/aaa", sha256: DATA, quality: { rows_read: 20, accepted: 20, rejected: 0, duplicates: 0, out_of_order: 0, invalid: 0, skipped: [] }, created_at: "2026-11-13T00:00:00Z" } });
        return true;
      }
      if (path === "/inspect/coverage") {
        await route.fulfill({ json: COVERAGE });
        return true;
      }
      if (path === "/catalog/configs") {
        await route.fulfill({ json: [CONFIG_SUMMARY] });
        return true;
      }
      if (path === "/catalog/configs/cfg_valid") {
        await route.fulfill({ json: CONFIG_DETAIL });
        return true;
      }
      if (path === "/runs" && route.request().method() === "POST") {
        submitted = route.request().postDataJSON() as Record<string, unknown>;
        await route.fulfill({ status: 202, json: { run_id: RUN, status: "queued", created: true } });
        return true;
      }
      if (path === "/runs") {
        await route.fulfill({ json: [{ run_id: RUN, status: "succeeded", config_id: "cfg_valid", data_version: DATA, submitted_at: "2025-01-01T00:00:00Z", elapsed_ms: 1200, allowed_actions: ["fetch"] }] });
        return true;
      }
      if (path === `/runs/${RUN}/report`) {
        await route.fulfill({ json: REPORT });
        return true;
      }
      if (path === `/runs/${RUN}/analysis`) {
        await route.fulfill({ json: ANALYSIS });
        return true;
      }
      if (path === `/runs/${RUN}/trades`) {
        await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: true, note: null, total: 1, limit: 100, trades: [TRADE] } });
        return true;
      }
      if (path === `/runs/${RUN}/equity`) {
        await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: true, note: null, points: [{ date: "2025-01-01T00:00:00Z", cash: 10000, position_value: 0, equity: 10000, peak_equity: 10000, drawdown: 0 }, { date: "2025-01-02T00:00:00Z", cash: 9000, position_value: 1100, equity: 10100, peak_equity: 10100, drawdown: 0 }] } });
        return true;
      }
      if (path === `/runs/${RUN}/compare`) {
        await route.fulfill({ json: { candidate_run_id: RUN, baseline_run_id: "sha256:" + "9".repeat(64), candidate_status: "succeeded", baseline_status: "succeeded", available: true, note: null, rows: [{ metric: "total_return", candidate: 0.02, baseline: 0.01, delta: 0.01, direction: "higher" }, { metric: "max_drawdown", candidate: 0.01, baseline: 0.02, delta: -0.01, direction: "lower" }] } });
        return true;
      }
      if (path === `/runs/${RUN}/lineage`) {
        await route.fulfill({ json: { run_id: RUN, references: [], recorded_at: null } });
        return true;
      }
      if (path === `/runs/${RUN}/annotations`) {
        await route.fulfill({ json: { run_id: RUN, versions: [] } });
        return true;
      }
      if (path === `/runs/${RUN}`) {
        await route.fulfill({ json: DETAIL });
        return true;
      }
      return false;
    },
  });

  // 1. Select and inspect data.
  await page.goto("/");
  await openScreen(page, "Datasets");
  await expect(page.getByTestId("dataset-table")).toContainText("candles.csv");
  await page.getByTestId("dataset-detail-open").click();
  await expect(page.getByTestId("dataset-detail")).toContainText("candles.csv");
  await expect(page.getByTestId("dataset-coverage")).toContainText("1m");

  // 2. Configure and submit a backtest.
  await openScreen(page, "Configs");
  await page.getByTestId("config-submit").getByLabel("Config").selectOption("cfg_valid");
  await expect(page.getByTestId("config-submit-partitions")).toContainText("strategy_validation");
  await expect(page.getByTestId("config-submit-partitions")).toContainText("BTCUSD, ETHUSD");
  await page.getByTestId("run-submit-selected").click();
  await expect.poll(() => submitted).toEqual({ data_version: DATA, config_id: "cfg_valid" });
  await page.getByRole("button", { name: "View runs" }).click();

  // 3. Open the result and evaluate it.
  await expect(page.getByTestId("run-table")).toContainText("cfg_valid");
  await page.getByRole("button", { name: `Open ${RUN}` }).click();
  await expect(page.getByTestId("run-status")).toContainText("succeeded");
  await expect(page.getByTestId("run-context")).toContainText("BTCUSDT");
  await page.getByTestId("run-report-open").click();
  await expect(page.getByTestId("run-report-metrics")).toContainText("11,240");

  // 4. Inspect a trade.
  await page.getByTestId("run-trades-open").click();
  await expect(page.getByTestId("run-trades-table")).toContainText("target");
  await expect(page.getByTestId("run-trades-table")).toContainText("long");

  // 5. Compare two results and check candidate/baseline identity context.
  await page.getByTestId("run-compare-open").click();
  await expect(page.getByTestId("run-compare-context")).toContainText("Comparability");
  await page.getByTestId("run-compare-baseline").fill("sha256:" + "9".repeat(64));
  await page.getByTestId("run-compare-submit").click();
  await expect(page.getByTestId("run-compare-table")).toContainText("total_return");
  await expect(page.getByText("Open baseline context")).toBeVisible();
});
