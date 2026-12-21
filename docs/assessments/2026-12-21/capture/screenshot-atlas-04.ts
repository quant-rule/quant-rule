import { expect, test } from "@playwright/test";
import type { Page, Route } from "@playwright/test";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { installFixture } from "../../../../apps/web/e2e/fixtures";
import { openRun, openSimulation, seededRun, installServer } from "../../../../apps/web/e2e/simulation-fixtures";

const OUT = new URL("../dossier/screenshots-04/", import.meta.url).pathname;
mkdirSync(OUT, { recursive: true });

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const RUN = "sha256:" + "b".repeat(64);
const FROZEN = "sha256:" + "f".repeat(64);
const CONFIG = "sha256:" + "d".repeat(64);
const IMAGE = "sha256:" + "e".repeat(64);
const MISSING = "sha256:" + "9".repeat(64);
const ANALYSIS = JSON.parse(readFileSync(new URL("../../../../tests/fixtures/client-parity/analysis.json", import.meta.url), "utf8"));

interface Figure { file: string; title: string; view: string; state: string; }
const figures: Figure[] = [];

async function reset(page: Page, fixture: Parameters<typeof installFixture>[1] = {}): Promise<void> {
  await page.unroute("**/api/v1/**").catch(() => {});
  const routes = fixture.routes;
  await installFixture(page, {
    ...fixture,
    routes: routes === undefined ? undefined : async (rawPath, route) => routes(decodeURIComponent(rawPath), route),
  });
}

async function go(page: Page, hash: string): Promise<void> {
  await page.goto(`/${hash}`);
  await page.waitForTimeout(280);
}

async function shot(page: Page, file: string, title: string, view: string, state = "Populated"): Promise<void> {
  await page.waitForTimeout(180);
  const bodyText = await page.locator("body").innerText();
  if (bodyText.includes("test.unhandled")) throw new Error(`${title}: fixture error test.unhandled in ${file}`);
  await page.screenshot({ path: join(OUT, file) });
  figures.push({ file, title, view, state });
  writeFileSync(join(OUT, "capture-manifest.json"), JSON.stringify({ figures }, null, 2) + "\n");
}

async function slices(page: Page, base: string, title: string, view: string, max = 4): Promise<void> {
  const height = await page.evaluate(() => document.documentElement.scrollHeight);
  const count = Math.min(max, Math.max(1, Math.ceil(height / 900)));
  for (let index = 0; index < count; index += 1) {
    await page.evaluate((y) => window.scrollTo(0, y), index * 880);
    await page.waitForTimeout(120);
    const suffix = index === 0 ? "" : `-${index + 1}`;
    const label = index === 0 ? title : `${title} — lower view ${index + 1}`;
    await shot(page, `${base}${suffix}.png`, label, view, `Scroll slice ${index + 1}`);
  }
  await page.evaluate(() => window.scrollTo(0, 0));
}

const EMPTY_OVERVIEW = {
  counts: { active_runs: 0, recent_results: 0, pending_decisions: 0, baselines: 0, datasets: 0 },
  active_runs: [], recent_results: [], pending_decisions: [], baselines: [], latest_datasets: [],
};
const EMPTY_PATHS = [
  "/catalog/datasets", "/catalog/configs", "/catalog/packs", "/signals", "/runs",
  "/stages/runs", "/research/runs", "/research/baselines", "/research/invalidations",
  "/simulation/runs", "/models", "/history/runs", "/history/stages", "/history/research",
  "/history/simulations", "/history/datasets",
];

async function emptyFixture(page: Page): Promise<void> {
  await reset(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/overview") { await route.fulfill({ json: EMPTY_OVERVIEW }); return true; }
      if (EMPTY_PATHS.includes(path)) { await route.fulfill({ json: [] }); return true; }
      if (path === "/programme") { await route.fulfill({ json: null }); return true; }
      if (path === "/operations") {
        await route.fulfill({ json: { stage_retention_days: 30, stage_store: true, last_cleanup: null } });
        return true;
      }
      if (path === "/account") {
        await route.fulfill({ json: {
          user: { user_id: "user", email: "operator@quantrule.test", email_verified_at: null },
          profiles: [], preferences: { run_succeeded: false, run_failed: false, research_decided: false },
        } });
        return true;
      }
      return false;
    },
  });
}

const SCREENS: [string, string][] = [
  ["overview", "#/overview"], ["dashboard", "#/dashboard"], ["datasets", "#/datasets"],
  ["inspect", "#/inspect"], ["configs", "#/configs"], ["packs", "#/packs"],
  ["workbench", "#/workbench"], ["runs", "#/runs"], ["simulation", "#/simulation"],
  ["programme", "#/programme"], ["research", "#/research"], ["connection", "#/connection"],
  ["profile", "#/profile"], ["operations", "#/operations"], ["history", "#/history"], ["help", "#/help"],
];

test("capture frontend assessment atlas", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "assessment atlas is captured in Chromium");
  test.setTimeout(420_000);
  await page.setViewportSize({ width: 1440, height: 960 });

  // 1. Primary screens in their empty state.
  await emptyFixture(page);
  for (const [id, hash] of SCREENS) {
    await go(page, hash);
    const number = String(figures.length + 1).padStart(2, "0");
    if (id === "connection") {
      await shot(page, `baseline-${number}-connection.png`, "Connection — baseline gateway state", "connection screen", "Baseline");
      continue;
    }
    await shot(page, `empty-${number}-${id}.png`, `${id[0]!.toUpperCase()}${id.slice(1)} — empty state`, `${id} screen`, "Empty");
  }

  // 2. Overview populated.
  const OVERVIEW = {
    counts: { active_runs: 1, recent_results: 1, pending_decisions: 1, baselines: 1, datasets: 1 },
    active_runs: [{ run_id: RUN, status: "running", config_id: "cfg_abc", data_version: DATA, submitted_at: "2026-11-17T00:00:00Z", elapsed_ms: null }],
    recent_results: [{ run_id: DIGEST, status: "succeeded", config_id: "cfg_abc", data_version: DATA, submitted_at: "2026-11-16T00:00:00Z", elapsed_ms: 1200 }],
    pending_decisions: [{ improvement_id: "MODEL-2026-11-17-01", tier: "model", state: "submitted", submitted_at: "2026-11-17T00:05:00Z" }],
    baselines: [{ baseline_id: "MODEL-2026-11-04-04..05", tier: "model", run_id: "MODEL-2026-11-04-04..05", improvement_id: null, accepted_by: "Human", accepted_on: "2026-11-04", scope: "1m, 4 ATR over 20 bars", supersedes: null, created_at: "2026-11-04T00:00:00Z" }],
    latest_datasets: [{ data_version: DATA, name: "candles.csv", candles: 3, first_bar: 1_704_067_200, last_bar: 1_704_067_320, bytes: 96 }],
  };
  await reset(page, { routes: async (path, route) => {
    if (path === "/overview") { await route.fulfill({ json: OVERVIEW }); return true; }
    if (path === `/runs/${DIGEST}/equity`) { await route.fulfill({ json: { run_id: DIGEST, status: "succeeded", available: true, note: null, points: [
      { date: "2026-01-01T00:00:00Z", cash: 10000, position_value: 0, equity: 10000, peak_equity: 10000, drawdown: 0 },
      { date: "2026-01-02T00:00:00Z", cash: 10100, position_value: 0, equity: 10100, peak_equity: 10100, drawdown: 0 },
    ] } }); return true; }
    if (EMPTY_PATHS.includes(path)) { await route.fulfill({ json: [] }); return true; }
    return false;
  }});
  await go(page, "#/overview");
  await shot(page, "overview-populated.png", "Overview — populated", "overview screen");

  // 3. Dashboard populated, dark chart palette, and state/responsive variants.
  const report = {
    run_id: RUN, status: "succeeded", data_version: DATA, config_hash: DIGEST, model_artifact_id: null, digest: DATA,
    available: true, note: null, metrics: { initial_cash: 10000, final_equity: 11240, total_return: 0.124, realized_pnl: 1240, unrealized_pnl: 0, gross_pnl: 1368.4, net_pnl: 1240, execution_fees: 50, commission: 50, funding_paid: 28.4, funding_received: 0, max_drawdown: 0.084, max_drawdown_duration_bars: 22, trades: 142, wins: 78, losses: 64, win_rate: 0.548, profit_factor: 1.82, average_trade: 8.73, average_hold_bars: 4.2, exposure: 0.37, halted: false, monthly_returns: [{ year: 2025, month: 1, return_fraction: 0.02 }] },
  };
  const dashRoutes = async (path: string, route: Route) => {
    if (path === "/runs") { await route.fulfill({ json: [{ run_id: RUN, status: "succeeded", config_id: "cfg_abc", data_version: DIGEST, submitted_at: "2025-01-01T00:00:00Z", elapsed_ms: 1200 }] }); return true; }
    if (path === `/runs/${RUN}/analysis`) { await route.fulfill({ json: ANALYSIS }); return true; }
    if (path === `/runs/${RUN}/report`) { await route.fulfill({ json: report }); return true; }
    if (path === `/runs/${RUN}`) { await route.fulfill({ json: { run_id: RUN, status: "succeeded", owner: "operator@quantrule.test", config_id: "cfg_abc", stages: [], model_artifact_id: null, provenance: { data_version: DIGEST, config_hash: DIGEST, model_version: "model:price-core@2026-12-13", image_digest: null }, artifacts: [], digest: DIGEST, error: null } }); return true; }
    if (path === "/catalog/configs/cfg_abc") { await route.fulfill({ json: { summary: { config_id: "cfg_abc", name: "btc-run.json", origin: "repository", valid: true, message: null, config_hash: DIGEST }, created_at: "2025-01-01T00:00:00Z", run: { schema: "quantrule.run/v4" }, data: { instrument: "BTCUSDT" }, model: { schema: "quantrule.model/v4" }, execution: { fill_timeframe: "5m" }, portfolio: { policy_id: "single-position-conservative" }, strategy: { strategy_id: "strategy:trend@2025-01-01", execution_timeframe: "5m" }, references: [] } }); return true; }
    if (path === `/runs/${RUN}/equity`) { await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: true, note: null, points: [
      { date: "2025-01-01T00:00:00Z", cash: 10000, position_value: 0, equity: 10000, peak_equity: 10000, drawdown: 0 },
      { date: "2025-01-02T00:00:00Z", cash: 9000, position_value: 1100, equity: 10100, peak_equity: 10100, drawdown: 0 },
      { date: "2025-01-03T00:00:00Z", cash: 9200, position_value: 1100, equity: 10300, peak_equity: 10300, drawdown: 0 },
    ] } }); return true; }
    if (path.startsWith(`/runs/${RUN}/trades`)) { await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: true, note: null, total: 2, limit: 1000, trades: [
      { trade_id: 1, side: "long", quantity: 1, entry_bar: 0, entry_time: "2025-01-01T00:00:00Z", entry_price: 100, exit_bar: 2, exit_time: "2025-01-02T00:00:00Z", exit_price: 110, gross_pnl: 10, execution_fees: 0.1, commission: 0.1, funding: 0, net_pnl: 9.8, return_fraction: 0.001, hold_bars: 2, exit_reason: "target" },
    ] } }); return true; }
    if (path === `/runs/${RUN}/charts`) { await route.fulfill({ json: { run_id: RUN, available: true, note: null, charts: ["equity", "trade_pnl", "trade_return", "benchmark"].map((id) => ({ id, section: "returns", available: true, reason: null })) } }); return true; }
    if (path.startsWith(`/runs/${RUN}/charts/`) && !path.endsWith("/charts.zip")) { await route.fulfill({ contentType: "image/svg+xml", body: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 540"><rect width="960" height="540" fill="#0f0f0f"/><path d="M72 400 L480 300 L928 180" fill="none" stroke="#6ea8ff" stroke-width="3"/></svg>` }); return true; }
    return false;
  };
  await reset(page, { routes: dashRoutes });
  await go(page, "#/dashboard");
  const dashboard = page.getByTestId("dashboard");
  await expect(dashboard).toContainText("Research context");
  await expect(dashboard).toContainText("Net return");
  await expect(dashboard).toContainText("Max drawdown");
  for (const heading of ["Return", "Trade quality", "Risk-adjusted", "Risk"]) await expect(dashboard).toContainText(heading);
  await expect(dashboard).toContainText("Equity and drawdown");
  for (const action of ["report", "analysis", "charts", "trades", "equity", "compare"]) await expect(page.getByTestId(`dashboard-action-${action}`)).toBeVisible();
  await expect(page.getByTestId("run-context")).toContainText("BTCUSDT");
  await expect(page.getByTestId("dashboard-kpis").locator("[data-metric-id]")).toHaveCount(12);
  await expect(page.getByTestId("run-context-error")).toHaveCount(0);
  await slices(page, "dashboard-populated", "Dashboard — context-first research view", "dashboard screen", 4);
  await page.getByTestId("theme-toggle").click();
  await shot(page, "dashboard-paper.png", "Dashboard — Paper theme with dark chart palette", "dashboard screen", "Paper theme");
  await page.getByTestId("theme-toggle").click();
  await page.setViewportSize({ width: 390, height: 844 });
  await shot(page, "dashboard-narrow.png", "Dashboard — narrow 390 layout", "dashboard screen", "Narrow");
  await page.setViewportSize({ width: 1440, height: 960 });

  // 4. Datasets.
  const dataset = { data_version: DATA, name: "candles.csv", candles: 4, first_bar: 1_704_067_200, last_bar: 1_704_067_320, bytes: 128 };
  await reset(page, { routes: async (path, route) => {
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === `/catalog/datasets/${DATA}`) { await route.fulfill({ json: { summary: dataset, object_key: "datasets/bbb", sha256: DATA, quality: { rows_read: 8, accepted: 4, rejected: 4, duplicates: 1, out_of_order: 1, invalid: 2, skipped: [{ line: 4, reason: "duplicate" }, { line: 5, reason: "misaligned" }, { line: 6, reason: "out_of_order" }, { line: 7, reason: "invalid" }] }, created_at: "2026-11-13T00:00:00Z" } }); return true; }
    return false;
  }});
  await go(page, "#/datasets");
  await shot(page, "datasets-list.png", "Datasets — list and upload", "datasets screen");
  await go(page, `#/datasets/${encodeURIComponent(DATA)}`);
  await shot(page, "datasets-detail.png", "Dataset — stored record, quality and skipped rows", "datasets screen");

  // 5. Inspect.
  const TIMEFRAMES = { data_version: DATA, timeframes: [
    { timeframe: "1m", bars: 3, partial_buckets: 0, gaps: 0, missing: 0, first_bar: 1_704_067_200, last_bar: 1_704_067_320 },
    { timeframe: "5m", bars: 1, partial_buckets: 1, gaps: 0, missing: 0, first_bar: 1_704_067_200, last_bar: 1_704_067_200 },
  ] };
  const COVERAGE = { data_version: DATA, first_bar: 1_704_067_200, last_bar: 1_704_067_320, timeframes: [{ timeframe: "1m", bars: 3, partial_buckets: 0, gaps: 0, missing: 0, coverage_share: 1, first_bar: 1_704_067_200, last_bar: 1_704_067_320 }], partitions: [{ partition: "strategy_validation", from: "2024-01-01", to: "2024-12-31", overlap_from: "2024-01-01T00:00:00Z", overlap_to: "2024-01-02T00:00:00Z", overlap_days: 1, covered: true }], holdout_covered: false, excluded_2023: false };
  const EVENTS = { data_version: DATA, timeframe: "5m", events: [
    { event_code: 1, event_type: 1, event_subtype: 2, source: 2, occurred_bar: 10, available_bar: 11, direction: 1, reference_code: 7, primary_value: 101.5, reference_value: 100 },
    { event_code: 8, event_type: 3, event_subtype: 1, source: 4, occurred_bar: 11, available_bar: 12, direction: -1, reference_code: null, primary_value: 48.25, reference_value: null },
  ] };
  await reset(page, { routes: async (path, route) => {
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/inspect/candles") { await route.fulfill({ json: dataset }); return true; }
    if (path === "/inspect/timeframes") { await route.fulfill({ json: TIMEFRAMES }); return true; }
    if (path === "/inspect/coverage") { await route.fulfill({ json: COVERAGE }); return true; }
    if (path === "/inspect/events") { await route.fulfill({ json: EVENTS }); return true; }
    return false;
  }});
  await go(page, "#/inspect");
  const inspectModes: [string, string][] = [["candles", "Candles"], ["timeframes", "Timeframe ladder"], ["coverage", "Coverage and partitions"], ["events", "Event batch"]];
  for (const [mode, label] of inspectModes) {
    await page.getByLabel("Inspection").selectOption(mode);
    await page.locator("form.controls").getByRole("button", { name: "Inspect" }).click();
    await page.waitForTimeout(180);
    await shot(page, `inspect-${mode}.png`, `Inspect — ${label}`, "inspect screen", mode);
  }

  // 6. Configs.
  const CONFIGS = [
    { config_id: "cfg_valid", name: "valid/run.json", origin: "repository", valid: true, message: null, config_hash: DIGEST },
    { config_id: "cfg_invalid", name: "invalid/run.json", origin: "repository", valid: false, message: "missing-data.json: a readable file was expected", config_hash: null },
  ];
  const CONFIG_DETAIL = { summary: CONFIGS[0], created_at: "2026-11-14T00:00:00Z", run: { schema: "quantrule.run/v4", model_id: "model:price-core@2026-12-13" }, data: { data_version: "test:v1", instrument: "BTCUSDT", source: { kind: "csv" } }, model: { schema: "quantrule.model/v4" }, execution: { fee_rate: 0.0, fill_timeframe: "5m" }, portfolio: { initial_cash: 10000 }, strategy: { execution_timeframe: "5m", strategy_id: "strategy:trend@2025-01-01" }, references: [] };
  await reset(page, { routes: async (path, route) => {
    if (path === "/catalog/configs") { await route.fulfill({ json: CONFIGS }); return true; }
    if (path === "/catalog/configs/cfg_valid") { await route.fulfill({ json: CONFIG_DETAIL }); return true; }
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/stages/runs") { await route.fulfill({ json: [] }); return true; }
    if (path === "/inspect/coverage") { await route.fulfill({ json: COVERAGE }); return true; }
    return false;
  }});
  await go(page, "#/configs");
  await shot(page, "configs-list.png", "Configs — list, upload and run submission", "configs screen");
  await page.getByTestId("config-table").getByRole("button", { name: "Details" }).first().click();
  await page.waitForTimeout(150);
  await shot(page, "configs-detail.png", "Config — detail record", "configs screen", "Detail");
  await page.getByTestId("config-inspect-open").first().click();
  await page.waitForTimeout(150);
  await slices(page, "configs-sections", "Config — normalized sections", "configs screen", 2);

  // 7. Packs and Signals.
  let packState = "frozen";
  const packSummary = () => ({ pack_id: DIGEST, kind: "strategy", name: "parity-pack", version: "1.0.0", owner: "operator", state: packState, bytes: 120, created_at: "2026-11-22T00:00:00Z", allowed_actions: ["retire", "fetch"] });
  const packRecord = () => ({ summary: packSummary(), object_key: "packs/" + DIGEST.slice(7), sha256: DIGEST, validations: [], events: [], allowed_actions: ["retire", "fetch"] });
  const signalBody = { schema: "quantrule.signal-artifact/v1", rows: [] };
  const signalRecord = () => ({ summary: { artifact_id: DATA, kind: "signal", bytes: 80, created_at: "2026-11-22T00:04:00Z" }, object_key: "artifacts/" + DATA.slice(7), sha256: DATA });
  await reset(page, { routes: async (path, route) => {
    if (path === "/catalog/packs") { await route.fulfill({ json: [packSummary()] }); return true; }
    if (path === `/catalog/packs/${DIGEST}`) { await route.fulfill({ json: packRecord() }); return true; }
    if (path === "/signals") { await route.fulfill({ json: [signalRecord()] }); return true; }
    if (path === `/signals/${DATA}`) { await route.fulfill({ json: signalRecord() }); return true; }
    if (path === "/stages/runs") { await route.fulfill({ json: [] }); return true; }
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/catalog/configs") { await route.fulfill({ json: CONFIGS }); return true; }
    return false;
  }});
  await go(page, "#/packs");
  await shot(page, "packs-list.png", "Packs — definitions tab", "packs screen");
  await page.getByRole("button", { name: `Open pack ${DIGEST}` }).click();
  await page.waitForTimeout(150);
  await shot(page, "packs-detail.png", "Pack — lifecycle detail", "packs screen", "Detail");
  await page.getByRole("tab", { name: "Signals" }).click();
  await page.waitForTimeout(150);
  await slices(page, "packs-signals", "Signals — computed alpha tab and create form", "packs screen", 2);
  await page.getByRole("button", { name: `Open signal ${DATA}` }).click();
  await page.waitForTimeout(150);
  await shot(page, "packs-signal-detail.png", "Signal — artifact detail", "packs screen", "Signal detail");

  // 8. Diagnostics tabs.
  await emptyFixture(page);
  await go(page, "#/workbench");
  for (const tab of ["Data", "Model", "Strategy", "Portfolio"]) {
    await page.getByRole("tab", { name: tab, exact: true }).click();
    await page.waitForTimeout(160);
    await slices(page, `workbench-${tab.toLowerCase()}`, `Diagnostics — ${tab}`, "workbench screen", 2);
  }

  // 9. Backtests list and run detail tabs.
  const provenance = { data_version: DATA, config_hash: CONFIG, model_version: "model:price-core@2026-12-13", image_digest: IMAGE };
  const runDetail = { run_id: RUN, status: "succeeded", owner: "default", config_id: "cfg_abc", stages: [
    { name: "data", state: "done", elapsed_ms: 1200 }, { name: "model", state: "done", elapsed_ms: 2400 }, { name: "backtest", state: "done", elapsed_ms: 3600 }, { name: "evidence", state: "done", elapsed_ms: 120 },
  ], model_artifact_id: FROZEN, provenance, artifacts: [{ name: "results.json", bytes: 12, sha256: DIGEST }], digest: DIGEST, error: null, allowed_actions: ["fetch"] };
  const trade = { trade_id: 1, side: "long", quantity: 2, entry_bar: 10, entry_time: "2023-11-14T22:13:20Z", entry_price: 100, exit_bar: 20, exit_time: "2023-11-14T22:28:20Z", exit_price: 110, gross_pnl: 20, execution_fees: 1, commission: 2, funding: 0.5, net_pnl: 16.5, return_fraction: 0.00165, hold_bars: 10, exit_reason: "target" };
  const runEquity = { run_id: RUN, status: "succeeded", available: true, note: null, points: [
    { date: "2023-11-14T22:13:20Z", cash: 9000, position_value: 1000, equity: 10000, peak_equity: 10000, drawdown: 0 },
    { date: "2023-11-15T22:13:20Z", cash: 9200, position_value: 1100, equity: 10300, peak_equity: 10300, drawdown: 0 },
  ] };
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    if (path === "/runs") {
      await route.fulfill({ json: [
        { run_id: RUN, status: "succeeded", config_id: "cfg_abc", data_version: DATA, submitted_at: "2026-11-13T12:00:00Z", elapsed_ms: 1200 },
        { run_id: MISSING, status: "succeeded", config_id: "cfg_abc", data_version: DATA, submitted_at: "2026-11-12T12:00:00Z", elapsed_ms: 900 },
      ] });
      return true;
    }
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/catalog/configs") { await route.fulfill({ json: CONFIGS }); return true; }
    if (path === "/catalog/configs/cfg_abc") { await route.fulfill({ json: { summary: { config_id: "cfg_abc", name: "btc-run.json", origin: "repository", valid: true, message: null, config_hash: DIGEST }, created_at: "2025-01-01T00:00:00Z", run: { schema: "quantrule.run/v4" }, data: { instrument: "BTCUSDT" }, model: { schema: "quantrule.model/v4" }, execution: { fill_timeframe: "5m" }, portfolio: { policy_id: "single-position-conservative" }, strategy: { strategy_id: "strategy:trend@2025-01-01", execution_timeframe: "5m" }, references: [] } }); return true; }
    if (path === `/runs/${RUN}/analysis`) { await route.fulfill({ json: ANALYSIS }); return true; }
    if (path === `/runs/${RUN}/report`) { await route.fulfill({ json: report }); return true; }
    if (path === `/runs/${RUN}/trades`) { await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: true, note: null, total: 1, limit: 100, trades: [trade] } }); return true; }
    if (path === `/runs/${RUN}/equity`) { await route.fulfill({ json: runEquity }); return true; }
    if (path === `/runs/${RUN}/compare`) { await route.fulfill({ json: { candidate_run_id: RUN, baseline_run_id: MISSING, candidate_status: "succeeded", baseline_status: "succeeded", available: true, note: null, rows: [{ metric: "total_return", candidate: 0.02, baseline: 0.01, delta: 0.01, direction: "higher" }, { metric: "max_drawdown", candidate: 0.01, baseline: 0.02, delta: -0.01, direction: "lower" }] } }); return true; }
    if (path === `/runs/${RUN}/charts`) { await route.fulfill({ json: { run_id: RUN, available: true, note: null, charts: ["equity", "drawdown", "monthly_returns", "yearly_returns", "trade_pnl", "trade_return", "benchmark", "cost_breakdown"].map((id) => ({ id, section: "returns", available: true, reason: null })) } }); return true; }
    if (path.startsWith(`/runs/${RUN}/charts/`) && !path.endsWith("charts.zip")) { await route.fulfill({ contentType: "image/svg+xml", body: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 540"><rect width="960" height="540" fill="#0f0f0f"/><text x="32" y="40" fill="#f2f2f0" font-family="monospace" font-size="20">${path.split("/").pop()}</text><path d="M72 400 L480 300 L928 180" fill="none" stroke="#6ea8ff" stroke-width="3"/></svg>` }); return true; }
    if (path === `/runs/${RUN}/lineage`) { await route.fulfill({ json: { run_id: RUN, references: [{ kind: "model_artifact", id: FROZEN, hash: FROZEN }, { kind: "strategy_pack", id: DIGEST, hash: DIGEST, pack: { kind: "strategy", name: "compression-fade-5m", version: "1.0.0", owner: "operator", state: "frozen" } }], recorded_at: "2026-11-22T00:05:00Z" } }); return true; }
    if (path === `/runs/${RUN}/annotations`) { await route.fulfill({ json: { run_id: RUN, versions: [{ run_id: RUN, version: 1, owner: "default", note: "Review after validation.", tags: ["frontend"], created_at: "2026-12-02T00:00:00Z" }] } }); return true; }
    if (path.startsWith("/runs/")) { await route.fulfill({ json: runDetail }); return true; }
    return false;
  }});
  await go(page, "#/runs");
  await expect(page.getByTestId("run-table")).toContainText("cfg_abc");
  await expect(page.getByTestId("run-table")).toContainText("1.2s");
  await expect(page.locator("body")).not.toContainText("undefined");
  await expect(page.locator("body")).not.toContainText("NaN");
  await shot(page, "runs-list.png", "Backtests — run list", "backtests screen");
  await go(page, `#/runs/${encodeURIComponent(RUN)}`);
  await expect(page.getByTestId("run-context")).toContainText("BTCUSDT");
  await expect(page.getByTestId("run-context-error")).toHaveCount(0);
  await shot(page, "run-record-top.png", "Run detail — Record and shared context", "backtests screen", "Record");
  await slices(page, "run-record", "Run detail — Record, timeline, lineage and artifacts", "backtests screen", 3);
  const tabs: [string, string, number][] = [["Report", "run-report", 3], ["Analysis", "run-analysis", 3], ["Charts", "run-charts", 2], ["Trades", "run-trades", 1], ["Equity", "run-equity", 2], ["Compare", "run-compare", 1]];
  for (const [label, id, max] of tabs) {
    await page.getByRole("tab", { name: label, exact: true }).click();
    await page.waitForTimeout(220);
    await slices(page, id, `Run detail — ${label}`, "backtests screen", max);
  }

  // 10. Simulation list and run detail via the shared fixture server.
  const simRun = seededRun("marking");
  const server = await installServer(page, simRun);
  server.metaRows = true;
  await page.route("**/api/v1/stages/runs*", async (route) => {
    await route.fulfill({ json: [] });
  });
  await openSimulation(page);
  await page.waitForTimeout(150);
  await slices(page, "simulation-list", "Simulation — list and create form", "simulation screen", 2);
  await openRun(page, simRun);
  await page.waitForTimeout(200);
  await slices(page, "simulation-run", "Simulation — chart, marks, review and decision", "simulation screen", 4);
  await page.getByTestId("chart-focus").click();
  await page.waitForTimeout(100);
  await shot(page, "simulation-chart-focus.png", "Simulation chart — Focus chart, shortcut legend and readout", "simulation screen", "Focused");
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(120);
  await shot(page, "simulation-narrow.png", "Simulation — narrow 390 layout with internal chart scroll", "simulation screen", "Narrow");
  await page.setViewportSize({ width: 1440, height: 960 });

  // 11. Programme.
  const PROGRAMME = { schema: "quantrule.programme/v1", programme_id: "PROGRAM-2026-11-04-04", title: "V5 Model Program", status: "closed", premise: "a multi-day horizon may absorb cost", economic_rationale: "cost is per trade", tier: "model", frozen: ["data", "strategy", "execution", "portfolio", "analytics"], partitions: [{ name: "model_dev", from: "2018-01-01", to: "2020-12-31", use: "development" }], budget: { max_parallel_cells: 1, iteration_cap: 1, holdout: "closed" }, cells: [{ cell_id: "CELL-01", hypothesis: "a trend continues", family: "type 3", family_state: "trend", primary: true }], charter: "docs/governance/2026-11-04/v5-program-charter.md", adr: "docs/adr/2026-12-02/1415-programme-view.md", links: { runs: [{ improvement_id: "MODEL-2026-11-17-01", tier: "model", state: "submitted", decision: null, created_at: "2026-11-17T00:00:00Z", submitted_at: "2026-11-17T00:05:00Z", decided_at: null }], baselines: [] } };
  await reset(page, { routes: async (path, route) => {
    if (path === "/programme") { await route.fulfill({ json: PROGRAMME }); return true; }
    if (path === "/research/runs" || path === "/research/baselines" || path === "/research/invalidations") { await route.fulfill({ json: [] }); return true; }
    if (path === "/models" || path === "/stages/runs" || path === "/catalog/packs" || path === "/catalog/datasets" || path === "/catalog/configs") { await route.fulfill({ json: [] }); return true; }
    return false;
  }});
  await go(page, "#/programme");
  await slices(page, "programme", "Programme — charter, budget, cells, links", "programme screen", 3);

  // 12. Research create/list.
  await go(page, "#/research");
  await slices(page, "research", "Research — pre-registration, baselines and invalidations", "research screen", 3);

  // 13. Connection healthy and unreachable.
  await emptyFixture(page);
  await go(page, "#/connection");
  await shot(page, "connection-healthy.png", "Connection — healthy gateway and client contract", "connection screen");
  await reset(page, { unreachable: true });
  await page.reload();
  await expect(page.getByTestId("connection-state")).toContainText("unreachable");
  await expect(page.getByTestId("connection-remedy")).toContainText("Check that the gateway process is running");
  await shot(page, "connection-unreachable.png", "Connection — unreachable gateway state", "connection screen", "Unreachable");

  // 14. Profile tabs in accounts mode.
  await reset(page, { auth: { mode: "accounts", signedIn: true }, profiles: [{ profile_id: "default", name: "Default", datasets: 1, runs: 2, simulations: 1 }, { profile_id: "alpha", name: "Alpha", datasets: 0, runs: 0, simulations: 0 }] });
  await go(page, "#/profile");
  for (const tab of ["Identity", "Research profiles", "Sessions", "Notifications"]) {
    await page.getByRole("tab", { name: tab, exact: true }).click();
    await page.waitForTimeout(160);
    await shot(page, `profile-${tab.toLowerCase().replaceAll(" ", "-")}.png`, `Profile — ${tab}`, "profile screen", tab);
  }

  // 15. Operations retention and verification.
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    if (path === "/operations") { await route.fulfill({ json: { stage_retention_days: 30, stage_store: true, last_cleanup: { completed_utc: "2026-11-17T08:00:00Z", stages_removed: 2, objects_removed: 3, error: null } } }); return true; }
    if (path === `/runs/${RUN}/digest`) { await route.fulfill({ json: { run_id: RUN, digest: DIGEST } }); return true; }
    return false;
  }});
  await go(page, "#/operations");
  await page.getByTestId("operations-verify").getByLabel("Run id to verify").fill(RUN);
  await page.getByTestId("operations-verify").getByRole("button", { name: "Verify digest" }).click();
  await page.waitForTimeout(160);
  await slices(page, "operations", "Operations — health, retention and run verification", "operations screen", 3);

  // 16. History runtime-kind tabs.
  await emptyFixture(page);
  await go(page, "#/history");
  for (const tab of ["Runs", "Stages", "Research", "Simulations", "Datasets"]) {
    await page.getByRole("tab", { name: tab, exact: true }).click();
    await page.waitForTimeout(120);
    await shot(page, `history-${tab.toLowerCase()}.png`, `History — ${tab}`, "history screen", tab);
  }

  // 17. Help tabs.
  await go(page, "#/help");
  const helpTabs: [string, string][] = [["Commands", "commands"], ["Panels", "panels"], ["Metrics", "metrics"], ["Charts", "charts"], ["Colours", "colours"], ["Glossary", "glossary"], ["Workflows", "workflows"], ["CLI layout", "cli-layout"], ["Shortcuts", "shortcuts"]];
  for (const [label, id] of helpTabs) {
    await page.getByRole("tab", { name: label, exact: true }).click();
    await page.waitForTimeout(120);
    await slices(page, `help-${id}`, `Help — ${label}`, "help screen", 2);
  }

  // 18. Global overlays and entry states.
  await go(page, "#/overview");
  await page.getByTestId("command-palette-open").click();
  await page.waitForTimeout(100);
  await shot(page, "overlay-command-palette.png", "Command palette — global discovery overlay", "global overlay", "Open");
  await page.keyboard.press("Escape");
  await page.getByTestId("color-legend-open").click();
  await page.waitForTimeout(100);
  await shot(page, "overlay-color-legend.png", "Colour legend — semantic roles", "global overlay", "Open");
  await page.keyboard.press("Escape");
  await page.getByTestId("panel-guide-open").click();
  await page.waitForTimeout(100);
  await shot(page, "overlay-guide-drawer.png", "Panel guide drawer — contextual guidance", "global overlay", "Open");
  await page.getByRole("button", { name: "Close panel guide" }).click();
  await page.waitForTimeout(80);
  await page.getByTestId("user-menu-open").click();
  await page.waitForTimeout(80);
  await shot(page, "overlay-account-menu.png", "Account menu — identity, sessions and sign-out", "global overlay", "Open");

  // Login screen in signed-out accounts mode.
  await reset(page, { auth: { mode: "accounts", signedIn: false }, profiles: [] });
  await page.goto("/");
  await page.waitForTimeout(250);
  await shot(page, "login.png", "Login — signed-out account entry", "login screen");

  // 19. Representative responsive shell/primary screen views.
  await emptyFixture(page);
  await page.setViewportSize({ width: 390, height: 844 });
  await go(page, "#/overview");
  await shot(page, "overview-narrow.png", "Overview — narrow 390 layout", "overview screen", "Narrow");
  await page.setViewportSize({ width: 1440, height: 960 });

  writeFileSync(join(OUT, "capture-manifest.json"), JSON.stringify({ figures }, null, 2) + "\n");
});
