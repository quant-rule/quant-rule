import { expect, test } from "@playwright/test";
import type { Page, Route } from "@playwright/test";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { installFixture } from "../../../../apps/web/e2e/fixtures";
import { openRun, openSimulation, seededRun, installServer, CHECK, STAMP } from "../../../../apps/web/e2e/simulation-fixtures";

const OUT = new URL("../dossier/screenshots-01/", import.meta.url).pathname;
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
  test.setTimeout(600_000);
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
  const CONFIG_DETAIL_INVALID = { ...CONFIG_DETAIL, summary: CONFIGS[1], execution: { fee_rate: 0.0025, fill_timeframe: "15m" }, portfolio: { initial_cash: 25000 } };
  await reset(page, { routes: async (path, route) => {
    if (path === "/catalog/configs") { await route.fulfill({ json: CONFIGS }); return true; }
    if (path === "/catalog/configs/cfg_valid") { await route.fulfill({ json: CONFIG_DETAIL }); return true; }
    if (path === "/catalog/configs/cfg_invalid") { await route.fulfill({ json: CONFIG_DETAIL_INVALID }); return true; }
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/stages/runs") { await route.fulfill({ json: [] }); return true; }
    if (path === "/inspect/coverage") { await route.fulfill({ json: COVERAGE }); return true; }
    return false;
  }});
  await go(page, "#/configs");
  await page.getByTestId("config-submit").getByLabel("Config").selectOption("cfg_valid");
  await expect(page.getByTestId("config-submit-partitions")).toContainText("strategy_validation");
  await shot(page, "configs-submit.png", "Configs — run submission card with dataset coverage and partitions", "configs screen", "Submit card");
  await page.evaluate(() => window.scrollTo(0, 0));
  await shot(page, "configs-list.png", "Configs — list, upload and run submission", "configs screen");
  await page.getByTestId("config-table").getByRole("button", { name: "Details" }).first().click();
  await page.waitForTimeout(150);
  await shot(page, "configs-detail.png", "Config — detail record", "configs screen", "Detail");
  await page.getByTestId("config-inspect-open").first().click();
  await page.waitForTimeout(150);
  await slices(page, "configs-sections", "Config — normalized sections", "configs screen", 2);
  await page.getByTestId("config-diff-panel").getByRole("button", { name: "Compare" }).click();
  await expect(page.getByTestId("config-diff")).toBeVisible();
  await page.getByTestId("config-diff-panel").scrollIntoViewIfNeeded();
  await page.waitForTimeout(120);
  await shot(page, "configs-diff.png", "Configs — two-config leaf-path diff", "configs screen", "Diff");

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
  await page.getByTestId("pack-retire").getByRole("button").click();
  await expect(page.getByTestId("pack-lifecycle-confirm")).toBeVisible();
  await shot(page, "packs-retire-confirm.png", "Packs — retire confirmation with command preview", "packs screen", "Retire confirmation");
  await page.getByTestId("pack-lifecycle-confirm").getByRole("button", { name: "Cancel" }).click();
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
    if (path === `/runs/${RUN}/digest`) { await route.fulfill({ json: { run_id: RUN, digest: DIGEST } }); return true; }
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
  await page.getByTestId("run-verify").click();
  await expect(page.getByTestId("run-verify-result")).toContainText("matches");
  await shot(page, "run-verify-result.png", "Run detail — canonical digest verification result", "backtests screen", "Verified");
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
  await page.reload();
  await page.setViewportSize({ width: 390, height: 844 });
  await go(page, "#/overview");
  await expect(page.getByTestId("theme-toggle")).toBeVisible();
  await shot(page, "overview-narrow.png", "Overview — narrow 390 layout", "overview screen", "Narrow");
  await page.setViewportSize({ width: 1440, height: 960 });

  const sha256 = (text: string): string =>
    "sha256:" + createHash("sha256").update(text).digest("hex");
  const viewportShot = async (testId: string, file: string, title: string, view: string, state = "Populated"): Promise<void> => {
    await page.getByTestId(testId).scrollIntoViewIfNeeded();
    await page.waitForTimeout(120);
    await shot(page, file, title, view, state);
  };

  // 20. Theme, dashboard definition, and help search variants.
  await emptyFixture(page);
  await go(page, "#/overview");
  await page.getByTestId("theme-toggle").click();
  await shot(page, "overview-paper.png", "Overview — Paper theme", "overview screen", "Paper theme");
  await page.getByTestId("theme-toggle").click();
  await reset(page, { routes: dashRoutes });
  await go(page, "#/dashboard");
  await expect(page.getByTestId("dashboard")).toContainText("Research context");
  await page.getByTestId("dashboard-metric-total_return").locator("summary").click();
  await viewportShot("dashboard-metric-total_return", "dashboard-definition-open.png", "Dashboard — expanded metric definition", "dashboard screen", "Definition");
  await emptyFixture(page);
  await go(page, "#/help?tab=metrics");
  await page.getByTestId("help-guide-search").fill("sharpe");
  await page.waitForTimeout(120);
  await shot(page, "help-guide-search.png", "Help — filtered metric dictionary search", "help screen", "Search");

  // 21. Diagnostics — populated Data, Model, Strategy, and Portfolio stage views.
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === `/catalog/datasets/${DATA}`) { await route.fulfill({ json: { summary: dataset, object_key: "datasets/bbb", sha256: DATA, quality: { rows_read: 8, accepted: 4, rejected: 4, duplicates: 1, out_of_order: 1, invalid: 2, skipped: [{ line: 4, reason: "duplicate" }, { line: 7, reason: "invalid" }] }, created_at: "2026-11-13T00:00:00Z" } }); return true; }
    if (path === "/inspect/coverage") { await route.fulfill({ json: COVERAGE }); return true; }
    return false;
  }});
  await go(page, "#/workbench?tab=data");
  await expect(page.getByTestId("dataset-table")).toContainText("candles.csv");
  await shot(page, "workbench-data-populated.png", "Diagnostics — Data tab dataset table", "workbench screen", "Data");
  await page.getByTestId("dataset-detail-open").click();
  await expect(page.getByTestId("dataset-detail")).toContainText("candles.csv");
  await shot(page, "workbench-data-detail.png", "Diagnostics — Data tab dataset detail dialog", "workbench screen", "Data detail");

  const STAGE_M = "sha256:" + "f".repeat(64);
  const ART_M = "sha256:" + "9".repeat(64);
  const EVENTS_M = "timeframe_secs,event_index,event_code\n300,0,1\n900,0,2\n300,1,3\n";
  const REPORT_M = '{"model_version":"1.3.0","view_contract":"quantrule.model-view/v4","data_version":"fixture","requested_period":{"from":null,"to":null},"flat_report":{"timeframes":[{"timeframe_secs":900,"bars":0,"expected_bars":1,"coverage_share":0.0},{"timeframe_secs":300,"bars":3,"expected_bars":3,"coverage_share":1.0}]}}';
  const modelSummary = { stage_run_id: STAGE_M, kind: "model", state: "succeeded", config_id: "cfg_abc", submitted_at: "2026-11-17T00:00:00Z", artifact_id: ART_M, evidence: false, allowed_actions: ["fetch", "delete"] };
  const modelStageDetail = {
    stage_run_id: STAGE_M, kind: "model", state: "succeeded", owner: "default", config_id: "cfg_abc",
    input: { kind: "data_version", data_version: DATA },
    provenance: { data_version: DATA, config_hash: CONFIG, model_version: "model:price-core@2026-12-13", image_digest: IMAGE },
    artifact: { artifact_id: ART_M, files: [
      { name: "events.csv", bytes: Buffer.byteLength(EVENTS_M), sha256: sha256(EVENTS_M) },
      { name: "report.json", bytes: Buffer.byteLength(REPORT_M), sha256: sha256(REPORT_M) },
    ] },
    submitted_at: "2026-11-17T00:00:00Z", error: null, attempts: 1, evidence: false, allowed_actions: ["fetch", "delete"],
  };
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/catalog/configs") { await route.fulfill({ json: [CONFIGS[0]] }); return true; }
    if (path === "/stages/runs") { await route.fulfill({ json: [modelSummary] }); return true; }
    if (path === `/stages/runs/${STAGE_M}`) { await route.fulfill({ json: modelStageDetail }); return true; }
    if (path === `/stages/runs/${STAGE_M}/artifacts/events.csv`) { await route.fulfill({ status: 200, headers: { "content-type": "text/csv" }, body: Buffer.from(EVENTS_M) }); return true; }
    if (path === `/stages/runs/${STAGE_M}/artifacts/report.json`) { await route.fulfill({ status: 200, headers: { "content-type": "application/json" }, body: Buffer.from(REPORT_M) }); return true; }
    return false;
  }});
  await page.goto("/#/workbench?tab=model");
  await page.reload();
  await expect(page.getByTestId("stage-table")).toContainText("model");
  await shot(page, "workbench-model-list.png", "Diagnostics — Model stage list and submit form", "workbench screen", "Model list");
  await page.getByRole("button", { name: `Open ${STAGE_M}` }).click();
  await expect(page.getByTestId("stage-detail")).toContainText("model:price-core@2026-12-13");
  await page.getByLabel("Event timeframe").fill("5m");
  await page.getByTestId("stage-events").click();
  await expect(page.getByText("2 event(s) at 5m.")).toBeVisible();
  await slices(page, "workbench-model-populated", "Diagnostics — Model stage detail, events and coverage", "workbench screen", 3);
  await page.getByTestId("stage-delete").getByRole("button").click();
  await expect(page.getByTestId("stage-delete-confirm")).toBeVisible();
  await shot(page, "workbench-model-delete-confirm.png", "Diagnostics — stage delete confirmation with command preview", "workbench screen", "Delete confirmation");
  await page.getByTestId("stage-delete-confirm").getByRole("button", { name: "Cancel" }).click();

  const STAGE_S = "sha256:" + "8".repeat(64);
  const MODEL_STAGE = "sha256:" + "6".repeat(64);
  const DECISIONS_S = '{"schema":"quantrule.strategy-decision/v1","timeframe_secs":60,"bar_index":0,"decision":"enter","side":"long","reason":"entry","position_before":"flat","position_after":"long","atr14":1.5}\n{"schema":"quantrule.strategy-decision/v1","timeframe_secs":60,"bar_index":1,"decision":"hold","side":null,"reason":null,"position_before":"long","position_after":"long","atr14":1.5}\n';
  const PROVENANCE_S = '{"schema":"quantrule.stage-provenance/v1","stage":"strategy","artifact":"decisions"}\n';
  const SUMMARY_S = "QuantRule strategy run\n";
  const strategySummary = { stage_run_id: STAGE_S, kind: "strategy", state: "succeeded", config_id: "cfg_abc", submitted_at: "2026-11-17T00:00:01Z", artifact_id: DIGEST, evidence: false, allowed_actions: ["fetch", "delete"] };
  const strategyStageDetail = {
    stage_run_id: STAGE_S, kind: "strategy", state: "succeeded", owner: "default", config_id: "cfg_abc",
    input: { kind: "model_artifact", model_artifact_id: MODEL_STAGE },
    provenance: { data_version: DATA, config_hash: CONFIG, model_version: "model:price-core@2026-12-13", image_digest: IMAGE },
    artifact: { artifact_id: DIGEST, files: [
      { name: "decisions.ndjson", bytes: Buffer.byteLength(DECISIONS_S), sha256: sha256(DECISIONS_S) },
      { name: "provenance.json", bytes: Buffer.byteLength(PROVENANCE_S), sha256: sha256(PROVENANCE_S) },
      { name: "summary.txt", bytes: Buffer.byteLength(SUMMARY_S), sha256: sha256(SUMMARY_S) },
    ] },
    submitted_at: "2026-11-17T00:00:01Z", error: null, attempts: 1, evidence: false, allowed_actions: ["fetch", "delete"],
  };
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/catalog/configs") { await route.fulfill({ json: [CONFIGS[0]] }); return true; }
    if (path === "/stages/runs") { await route.fulfill({ json: [strategySummary] }); return true; }
    if (path === `/stages/runs/${STAGE_S}`) { await route.fulfill({ json: strategyStageDetail }); return true; }
    if (path === `/stages/runs/${STAGE_S}/artifacts/decisions.ndjson`) { await route.fulfill({ status: 200, headers: { "content-type": "application/x-ndjson" }, body: Buffer.from(DECISIONS_S) }); return true; }
    return false;
  }});
  await page.goto("/#/workbench?tab=strategy");
  await page.reload();
  await expect(page.getByTestId("strategy-table")).toContainText("strategy");
  await shot(page, "workbench-strategy-list.png", "Diagnostics — Strategy stage list and submit form", "workbench screen", "Strategy list");
  await page.getByRole("button", { name: `Open ${STAGE_S}` }).click();
  await expect(page.getByTestId("strategy-decisions")).toContainText("enter");
  await page.getByLabel("Decision bar").fill("1");
  await page.getByTestId("strategy-explain").click();
  await expect(page.getByTestId("strategy-explanation")).toBeVisible();
  await slices(page, "workbench-strategy-populated", "Diagnostics — Strategy detail, decisions and one-bar explanation", "workbench screen", 3);

  const STAGE_P = "sha256:" + "5".repeat(64);
  const DECISIONS_ART = "sha256:" + "7".repeat(64);
  const METRICS_P = '{"schema":"quantrule.portfolio-metrics/v1","initial_cash":10000.0,"final_equity":10020.0,"net_pnl":20.0,"execution_fees":1.0,"commission":2.0,"funding_paid":3.0,"funding_received":0.0,"max_drawdown":0.01,"exposure":0.5,"halted":false}\n';
  const P_FILES: Record<string, string> = {
    "execution/orders.csv": "order_id,side,state\n0,buy,filled\n",
    "execution/fills.csv": "fill_id,side,quantity,price,bar\n0,buy,10,100.0,1\n",
    "execution/rejections.csv": "order_id,reason\n",
    "execution/summary.txt": "QuantRule execution run\ncosts: fee=1 slippage=2\n",
    "execution/provenance.json": '{"schema":"quantrule.stage-provenance/v1","stage":"execution","artifact":"fills"}\n',
    "portfolio/trades.csv": "trade_id,side\n0,long\n",
    "portfolio/equity.csv": "date,equity\n0,10000\n",
    "portfolio/funding.csv": "bar,amount\n",
    "portfolio/risk_events.csv": "bar,drawdown\n",
    "portfolio/metrics.json": METRICS_P,
    "portfolio/summary.txt": "QuantRule portfolio replay\nfinal_equity: 10020\nhalted: false\n",
    "portfolio/provenance.json": '{"schema":"quantrule.stage-provenance/v1","stage":"portfolio","artifact":"portfolio"}\n',
  };
  const portfolioSummary = { stage_run_id: STAGE_P, kind: "portfolio", state: "succeeded", config_id: "cfg_abc", submitted_at: "2026-11-17T00:00:02Z", artifact_id: DIGEST, evidence: false, allowed_actions: ["fetch", "delete"] };
  const portfolioStageDetail = {
    stage_run_id: STAGE_P, kind: "portfolio", state: "succeeded", owner: "default", config_id: "cfg_abc",
    input: { kind: "decisions_artifact", decisions_artifact_id: DECISIONS_ART },
    provenance: { data_version: DATA, config_hash: CONFIG, model_version: "model:price-core@2026-12-13", image_digest: IMAGE },
    artifact: { artifact_id: DIGEST, files: Object.entries(P_FILES).map(([name, body]) => ({ name, bytes: Buffer.byteLength(body), sha256: sha256(body) })) },
    submitted_at: "2026-11-17T00:00:02Z", error: null, attempts: 1, evidence: false, allowed_actions: ["fetch", "delete"],
  };
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/catalog/configs") { await route.fulfill({ json: [CONFIGS[0]] }); return true; }
    if (path === "/stages/runs") { await route.fulfill({ json: [portfolioSummary] }); return true; }
    if (path === `/stages/runs/${STAGE_P}`) { await route.fulfill({ json: portfolioStageDetail }); return true; }
    const artifact = Object.entries(P_FILES).find(([name]) => path === `/stages/runs/${STAGE_P}/artifacts/${name}`);
    if (artifact !== undefined) { await route.fulfill({ status: 200, headers: { "content-type": "application/octet-stream" }, body: Buffer.from(artifact[1]) }); return true; }
    return false;
  }});
  await page.goto("/#/workbench?tab=portfolio");
  await page.reload();
  await expect(page.getByTestId("portfolio-table")).toContainText("portfolio");
  await shot(page, "workbench-portfolio-list.png", "Diagnostics — Portfolio stage list and submit form", "workbench screen", "Portfolio list");
  await page.getByRole("button", { name: `Open ${STAGE_P}` }).click();
  await expect(page.getByTestId("portfolio-metrics")).toContainText("10,020");
  await slices(page, "workbench-portfolio-populated", "Diagnostics — Portfolio detail, metrics, equity and typed tables", "workbench screen", 4);

  // 22. Programme — model roster, selection, and ELPM diagnostic report.
  const CLAIM = { claim_id: "C-01", subject: "trend persistence", kind: "event", claim_type: "predictive", metric: "net_return", trust_grade: "B", acceptance_status: "accepted", predictive_status: "eligible", eligible: true, model_version: "model:price-core@2026-12-13", owner_model: "price-core", timeframes: ["1h"] };
  const BASE = { baseline_id: "MODEL-2026-11-04-04..05", tier: "model", model_version: "model:price-core@2026-12-13", run_id: "MODEL-2026-11-04-04..05", improvement_id: null, accepted_by: "Human", accepted_on: "2026-11-04", scope: "1m, 4 ATR over 20 bars", supersedes: null, created_at: "2026-11-04T00:00:00Z" };
  const MODELS = { schema: "quantrule.model-portfolio/v1", registry_version: "2026-12-13.1", models: [{ line: "model:price-core@2026-12-13", area: "price", executable: true, indicators: ["ema", "atr"], owned_events: ["level.cross"], computation_inputs: ["ohlcv"], claims: [CLAIM], eligible_claims: 1, total_claims: 1 }], baselines: [BASE] };
  const SELECTION = { schema: "quantrule.model-selection/v1", config_id: "cfg_abc", strategy_id: "strategy:trend@2025-01-01", selection_digest: DIGEST, selected_models: [{ model_id: "model:price-core@2026-12-13", owner_model: null, baseline_ref: BASE.baseline_id, executable: true, claim_ids: ["C-01"], claims: [CLAIM], eligible_claims: 1, total_claims: 1 }] };
  const ELPM = { schema: "quantrule.elpm-report/v1", model_version: "model:liquidation-pressure@2026-12-20", data_version: DATA, timeframe: "5m", timeframe_secs: 300, as_of_bar_index: 2, as_of_timestamp: 1704067500, available: true, unavailable_reason_code: null, distribution_coverage_code: 2, reference_close: 100.0, window_start_bar_index: 0, window_end_bar_index: 2, lookback: 3, grid: { k_min: -10, k_max: 10, anchor: 100.0, multiplier: 1.0025, price_scale: 10000, mass_scale: 100, boundary_count: 21, bin_count: 20, grid_hash: "sha256:" + "9".repeat(64) }, readings: [{ name: "reading_0", mass_units: "12345" }, { name: "reading_1", mass_units: "0" }], out_of_range: [{ name: "out_of_range_0", mass_units: "67" }], distribution: [{ side_code: 1, leverage_scenario_id: "5x", price_bin_index: -3, pressure_mass_units: "89" }], distribution_schema: "quantrule.elpm-distribution/v1" };
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    if (path === "/programme") { await route.fulfill({ json: PROGRAMME }); return true; }
    if (path === "/models") { await route.fulfill({ json: MODELS }); return true; }
    if (path === "/models/selection/cfg_abc") { await route.fulfill({ json: SELECTION }); return true; }
    if (path === "/model/elpm/report") { await route.fulfill({ json: ELPM }); return true; }
    if (path === "/research/baselines") { await route.fulfill({ json: [BASE] }); return true; }
    if (path === "/research/baselines/model") { await route.fulfill({ json: BASE }); return true; }
    if (path === "/research/runs" || path === "/research/invalidations" || path === "/stages/runs" || path === "/catalog/packs" || path === "/catalog/datasets" || path === "/catalog/configs") { await route.fulfill({ json: [] }); return true; }
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    return false;
  }});
  await go(page, "#/programme");
  await expect(page.getByTestId("model-roster")).toContainText("model:price-core@2026-12-13");
  await page.getByTestId("model-roster").locator("details summary").first().click();
  await page.getByTestId("model-roster").getByLabel("Configuration id").fill("cfg_abc");
  await page.getByTestId("model-roster").getByRole("button", { name: "Read selection" }).click();
  await expect(page.getByTestId("model-selection")).toContainText("strategy:trend@2025-01-01");
  await page.getByTestId("elpm-report").getByLabel("Data version").fill(DATA);
  await page.getByTestId("elpm-report").getByLabel("Config id").fill("cfg_abc");
  await page.getByTestId("elpm-report").getByLabel("Timeframe").fill("5m");
  await page.getByTestId("elpm-report").getByRole("button", { name: "Read ELPM report" }).click();
  await expect(page.getByTestId("elpm-report")).toContainText("available: yes");
  await viewportShot("model-roster", "programme-model-roster.png", "Programme — model roster, claim grades and accepted baselines", "programme screen", "Model roster");
  await viewportShot("model-selection", "programme-model-selection.png", "Programme — strategy model selection", "programme screen", "Model selection");
  await viewportShot("elpm-report", "programme-elpm-available.png", "Programme — ELPM diagnostic report, readings and distribution", "programme screen", "ELPM report");

  // 23. Research — full pre-registration, preflight, submit, compare, decision, and registries.
  const RID = "MODEL-2026-11-17-01";
  const R_BASELINE = BASE;
  const R_INVALIDATION = { invalidation_id: "INVALIDATION-2026-11-10-01", date: "2026-11-10", commit: "worktree", removed: "MODEL-2026-11-10-01", reason: "the fixture tombstone", superseded_by: null, created_at: "2026-11-10T00:00:00Z" };
  const R_MANIFEST = { schema: "quantrule.improvement-run/v3", improvement_id: RID, tier: "model", hypothesis: "the fixture hypothesis", created_utc: "2026-11-17T00:00:00Z", changed: "model", frozen: ["strategy", "portfolio"], partition: "model_dev", data_version: DATA, config_id: "cfg_abc", criteria_id: null, green_criteria: { return_target: 0.1 }, holdout_access: "none", baseline: null, code_commit: "c236539f", seed: 0, command: "run submit", analytics: true };
  const researchDetail = (state: "created" | "submitted" | "decided", decision: string | null = null) => ({
    improvement_id: RID, tier: "model", state, decision, decision_note: decision === null ? null : "the fixture decision", manifest: R_MANIFEST,
    pipeline_run_id: state === "created" ? null : RUN, canonical_digest: state === "decided" ? DIGEST : null,
    created_at: "2026-11-17T00:00:00Z", submitted_at: state === "created" ? null : "2026-11-17T00:05:00Z", decided_at: state === "decided" ? "2026-11-17T00:10:00Z" : null,
    allowed_actions: state === "created" ? ["submit", "compare"] : state === "submitted" ? ["decide", "compare"] : ["compare"],
  });
  let rState: "created" | "submitted" | "decided" = "created";
  const rSummary = () => ({ improvement_id: RID, tier: "model", state: rState, decision: rState === "decided" ? "accepted" : null, created_at: "2026-11-17T00:00:00Z", submitted_at: rState === "created" ? null : "2026-11-17T00:05:00Z", decided_at: rState === "decided" ? "2026-11-17T00:10:00Z" : null, archived_at: null, allowed_actions: ["submit", "compare", "archive", "erase"] });
  const rValidation = (body: { tier: string; partition: string; green_criteria: unknown }) => { const valid = body.partition.startsWith(body.tier); return { valid, tier: body.tier, partition: body.partition, holdout_access: body.partition === "portfolio_holdout" ? "final" : "none", config_from: "2018-01-01", config_to: "2020-12-31", dataset_first_bar: 1_704_067_200, dataset_last_bar: 1_704_067_320, fee_rate: 0, slippage_bps: 1.5, checks: [{ id: "config", passed: true, message: null }, { id: "coupled", passed: true, message: null }, { id: "partition", passed: valid, message: valid ? null : `partition ${body.partition} belongs to another tier` }, { id: "manifest", passed: valid, message: valid ? null : `partition ${body.partition} belongs to another tier` }] }; };
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    const method = route.request().method();
    if (path === "/research/runs" && method === "GET") { await route.fulfill({ json: [rSummary()] }); return true; }
    if (path === "/research/runs" && method === "POST") { rState = "created"; await route.fulfill({ status: 201, json: researchDetail("created") }); return true; }
    if (path === "/research/validate" && method === "POST") { await route.fulfill({ json: rValidation(route.request().postDataJSON()) }); return true; }
    if (path === "/inspect/coverage") { await route.fulfill({ json: COVERAGE }); return true; }
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/catalog/configs") { await route.fulfill({ json: [CONFIGS[0]] }); return true; }
    if (path === `/research/runs/${RID}` && method === "GET") { await route.fulfill({ json: researchDetail(rState, rState === "decided" ? "accepted" : null) }); return true; }
    if (path === `/research/runs/${RID}/submit` && method === "POST") { rState = "submitted"; await route.fulfill({ status: 202, json: researchDetail("submitted") }); return true; }
    if (path === `/research/runs/${RID}/compare` && method === "GET") { await route.fulfill({ json: { improvement_id: RID, tier: "model", candidate_run_id: RUN, baseline_id: R_BASELINE.baseline_id, candidate_digest: DIGEST, baseline_digest: null, rows: [{ metric: "1m.coverage_share", candidate: 1, baseline: null, delta: null }], criteria_note: null, criteria: [{ metric: "1m.coverage_share", operator: "gte", target: 0.9, observed: 1, passed: true, reason: null, unit: "ratio" }], note: "the baseline has no pipeline run; baseline metrics are unavailable" } }); return true; }
    if (path === `/research/runs/${RID}/decision` && method === "POST") { rState = "decided"; await route.fulfill({ json: researchDetail("decided", "accepted") }); return true; }
    if (path === `/research/runs/${RID}/archive` && method === "POST") { await route.fulfill({ json: { improvement_id: RID } }); return true; }
    if (path === `/research/runs/${RID}` && method === "DELETE") { await route.fulfill({ json: { improvement_id: RID } }); return true; }
    if (path === "/research/baselines") { await route.fulfill({ json: [R_BASELINE] }); return true; }
    if (path === "/research/baselines/model") { await route.fulfill({ json: R_BASELINE }); return true; }
    if (path === "/research/invalidations") { await route.fulfill({ json: [R_INVALIDATION] }); return true; }
    if (path === `/runs/${RUN}/email` && method === "POST") { await route.fulfill({ json: { sent: true, recipient: "operator@quantrule.test", email_id: "email-1", sent_at: "2026-12-06T12:00:00Z", reason: null } }); return true; }
    return false;
  }});
  await go(page, "#/research");
  await expect(page.getByTestId("research-create")).toBeVisible();
  await page.getByLabel("Hypothesis").fill("the fixture hypothesis");
  await page.getByLabel("Data version").fill(DATA);
  await page.getByLabel("Config id").fill("cfg_abc");
  await page.getByLabel("Code commit").fill("c236539f");
  await page.getByLabel("Criterion 1 metric").selectOption("profit_factor");
  await page.getByLabel("Criterion 1 target").fill("0.9");
  await page.getByLabel("Criterion 1 unit").fill("ratio");
  await expect(page.getByTestId("research-create").getByTestId("command-preview")).toContainText("quantrule research create");
  await slices(page, "research-create-form", "Research — pre-registration form, criteria editor and summary", "research screen", 2);
  await page.getByRole("button", { name: "Validate preflight" }).click();
  await expect(page.getByTestId("research-preflight")).toContainText("ready");
  await expect(page.getByTestId("research-preflight-checks")).toContainText("pass");
  await slices(page, "research-preflight", "Research — preflight checks, coverage and ready-to-create summary", "research screen", 3);
  await page.getByRole("button", { name: "Create pre-registration" }).click();
  await expect(page.getByTestId("research-detail")).toContainText("created");
  await slices(page, "research-submit-step", "Research — created pre-registration and submit step", "research screen", 3);
  await page.getByRole("button", { name: "Submit pipeline run" }).click();
  await expect(page.getByTestId("research-detail")).toContainText("submitted");
  await page.getByTestId("research-compare-action").click();
  await expect(page.getByTestId("research-compare")).toContainText("1m.coverage_share");
  const decide = page.getByTestId("research-decide");
  await decide.getByLabel("Decision").selectOption("accepted");
  await decide.getByLabel("Note").fill("the fixture passed");
  await decide.getByLabel("Confirm consequence (accepted only)").check();
  await expect(decide.getByTestId("research-decision-gate")).toContainText("Every condition");
  await slices(page, "research-detail", "Research — improvement detail, comparison and human decision form", "research screen", 4);
  await page.getByRole("button", { name: "Record decision" }).click();
  await expect(page.getByTestId("research-detail")).toContainText("accepted");
  await page.getByRole("button", { name: "Show model" }).first().click();
  await expect(page.getByTestId("baseline-detail")).toBeVisible();
  await slices(page, "research-decided", "Research — recorded decision, accepted baseline detail and tombstones", "research screen", 3);
  await page.getByTestId("research-archive").click();
  await expect(page.getByTestId("research-archive-confirm")).toBeVisible();
  await shot(page, "research-archive-confirm.png", "Research — archive confirmation with command preview", "research screen", "Archive confirmation");
  await page.getByTestId("research-archive-confirm").getByRole("button", { name: "Cancel" }).click();
  await page.getByTestId("research-erase").click();
  await expect(page.getByTestId("research-erase-dialog")).toBeVisible();
  await shot(page, "research-erase-dialog.png", "Research — typed-confirmation erase dialog", "research screen", "Erase dialog");
  await page.getByTestId("research-erase-dialog").getByRole("button", { name: "Cancel" }).click();

  // 24. Simulation — populated marks, oracle review, meta, check, exit lab, decision flow, states.
  await page.unroute("**/api/v1/**").catch(() => {});
  const simExt = seededRun("marking");
  simExt.marks = [{ mark_id: "loaded-human-1", chart: 0, bar: 2, marked_time_utc: STAMP, action: "entry", quality: "good", side: "long", origin: "human", note: "loaded from the server" }];
  const serverExt = await installServer(page, simExt);
  serverExt.metaRows = true;
  await page.route("**/api/v1/stages/runs*", async (route) => { await route.fulfill({ json: [] }); });
  await openRun(page, simExt);
  await expect(page.getByTestId("sim-marks")).toContainText("loaded from the server");
  await page.getByTestId("sim-mark-delete-loaded-human-1").click();
  await expect(page.getByTestId("sim-mark-delete-confirm")).toBeVisible();
  await shot(page, "simulation-mark-delete-confirm.png", "Simulation — mark delete confirmation with unmark command preview", "simulation screen", "Delete confirmation");
  await page.getByTestId("sim-mark-delete-confirm").getByRole("button", { name: "Cancel" }).click();
  await page.getByTestId("sim-oracle").click();
  await expect(page.getByTestId("sim-review-oracle-total")).toHaveText("2");
  await viewportShot("sim-review", "simulation-review-matrix.png", "Simulation — human versus oracle review matrix", "simulation screen", "Reviewed");
  await viewportShot("simulation-meta", "simulation-meta-row.png", "Simulation — indicator-at-marks row, candidate and cells", "simulation screen", "Meta rows");
  await page.getByTestId("simulation-exit-lab-run").click();
  await expect(page.getByTestId("simulation-exit-lab-meta")).toBeVisible();
  await viewportShot("simulation-exit-lab", "simulation-exit-lab-result.png", "Simulation — exit lab label and check tables", "simulation screen", "Exit lab");
  await page.getByTestId("sim-check-run").click();
  await expect(page.getByTestId("sim-check-verdict")).toHaveText("survives");
  await viewportShot("sim-check", "simulation-check-survives.png", "Simulation — stored check verdict, thresholds, side and legend", "simulation screen", "Checked");
  await page.getByTestId("sim-decision-test").check();
  await page.getByTestId("sim-decision").getByLabel("Note").fill("The boundary holds; send it to Strategy Research.");
  await viewportShot("sim-decision", "simulation-decision-form.png", "Simulation — decision outcome and consequence form", "simulation screen", "Decision form");
  await page.getByTestId("sim-decision-submit").click();
  await expect(page.getByTestId("sim-decision-confirm")).toBeVisible();
  await shot(page, "simulation-decision-confirm.png", "Simulation — decision confirmation dialog", "simulation screen", "Decision confirmation");
  await page.getByTestId("sim-decision-confirm").getByRole("button", { name: "Confirm" }).click();
  await expect(page.getByTestId("sim-status")).toHaveText("decided");
  await expect(page.getByTestId("sim-lock")).toBeVisible();
  await viewportShot("sim-lock", "simulation-decided-lock.png", "Simulation — decided run with marking locked", "simulation screen", "Decided");
  await viewportShot("sim-decision-record", "simulation-decision-record.png", "Simulation — recorded human decision", "simulation screen", "Decision record");

  await page.unroute("**/api/v1/**").catch(() => {});
  const runUnder = seededRun("checked");
  const serverUnder = await installServer(page, runUnder);
  serverUnder.check = { ...CHECK, verdict: "underpowered", passed: false, failures: [{ code: "too_few_events", side: "long" }], sides: [{ ...CHECK.sides[0], verdict: "underpowered", underpowered: true }] };
  await page.route("**/api/v1/stages/runs*", async (route) => { await route.fulfill({ json: [] }); });
  await openRun(page, runUnder);
  await expect(page.getByTestId("sim-check-verdict")).toHaveText("underpowered");
  await viewportShot("sim-check", "simulation-check-underpowered.png", "Simulation — underpowered check verdict", "simulation screen", "Underpowered");

  await page.unroute("**/api/v1/**").catch(() => {});
  const runNoPattern = seededRun("checked");
  const serverNoPattern = await installServer(page, runNoPattern);
  serverNoPattern.check = { ...CHECK, verdict: "no_pattern", passed: false, failures: [{ code: "mean_net_not_positive", side: "long" }], sides: [{ ...CHECK.sides[0], verdict: "no_pattern", underpowered: false }] };
  await page.route("**/api/v1/stages/runs*", async (route) => { await route.fulfill({ json: [] }); });
  await openRun(page, runNoPattern);
  await expect(page.getByTestId("sim-check-verdict")).toHaveText("no_pattern");
  await viewportShot("sim-check", "simulation-check-no-pattern.png", "Simulation — no-pattern check verdict", "simulation screen", "No pattern");

  await page.unroute("**/api/v1/**").catch(() => {});
  const runDisc = seededRun("marking");
  const serverDisc = await installServer(page, runDisc);
  await page.route("**/api/v1/stages/runs*", async (route) => { await route.fulfill({ json: [] }); });
  await openSimulation(page);
  await expect(page.getByTestId("simulation-table")).toContainText(runDisc.premise);
  serverDisc.online = false;
  await page.getByTestId("simulation-refresh").click();
  await expect(page.getByTestId("simulation-disconnected")).toBeVisible();
  await shot(page, "simulation-disconnected.png", "Simulation — disconnected list state and retry", "simulation screen", "Disconnected");

  // 25. History — populated rows, dry-run preview, archive and erase dialogs.
  const HIST_RUN = "sha256:" + "7".repeat(64);
  const HIST_STAGE = "sha256:" + "d".repeat(64);
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    if (path === "/runs") { await route.fulfill({ json: [{ run_id: HIST_RUN, status: "failed", config_id: "cfg_abc", data_version: DATA, submitted_at: "2026-11-20T00:00:00Z", elapsed_ms: null, archived_at: null, allowed_actions: ["archive", "erase"] }] }); return true; }
    if (path === "/stages/runs") { await route.fulfill({ json: [{ stage_run_id: HIST_STAGE, kind: "model", state: "succeeded", config_id: "cfg_abc", submitted_at: "2026-11-20T00:00:00Z", artifact_id: null, evidence: false, allowed_actions: ["delete"] }] }); return true; }
    return false;
  }});
  await go(page, "#/history");
  await expect(page.getByTestId("history-table")).toContainText("failed");
  await shot(page, "history-runs-populated.png", "History — populated Runs tab with archive and erase actions", "history screen", "Populated");
  await page.getByTestId("history-preview-archive").click();
  await expect(page.getByTestId("history-preview")).toContainText("would archive run");
  await shot(page, "history-dry-run.png", "History — dry-run archive preview with no request", "history screen", "Dry run");
  await page.getByTestId("history-archive").click();
  await expect(page.getByTestId("history-archive-confirm")).toBeVisible();
  await shot(page, "history-archive-confirm.png", "History — archive confirmation with command preview", "history screen", "Archive confirmation");
  await page.getByTestId("history-archive-confirm").getByRole("button", { name: "Cancel" }).click();
  await page.getByTestId("history-erase").click();
  await expect(page.getByTestId("history-erase-dialog")).toBeVisible();
  await shot(page, "history-erase-dialog.png", "History — typed-confirmation erase dialog", "history screen", "Erase dialog");
  await page.getByTestId("history-erase-dialog").getByRole("button", { name: "Cancel" }).click();
  await page.getByTestId("history-tab-stage").click();
  await expect(page.getByTestId("history-table")).toContainText("succeeded");
  await shot(page, "history-stages-populated.png", "History — populated Stages tab with delete-only action", "history screen", "Stages");

  // 26. Account login code/link steps, session revoke confirmation, and account menu in accounts mode.
  await reset(page, { auth: { mode: "accounts", registration: "open", signedIn: false }, profiles: [] });
  await page.goto("/");
  await page.getByLabel("Email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in link" }).click();
  await expect(page.getByTestId("auth-verify")).toBeVisible();
  await shot(page, "login-code-step.png", "Login — email code verification step", "login screen", "Code step");
  await reset(page, { auth: { mode: "accounts", registration: "open", signedIn: false }, profiles: [] });
  await page.goto("/#token=fixture-link-token");
  await page.reload();
  await expect(page.getByTestId("auth-link-confirm")).toBeVisible();
  await shot(page, "login-link-confirm.png", "Login — magic-link confirmation before consuming the token", "login screen", "Link confirm");
  await reset(page, { auth: { mode: "accounts", signedIn: true }, profiles: [{ profile_id: "default", name: "Default", datasets: 1, runs: 2, simulations: 1 }, { profile_id: "alpha", name: "Alpha", datasets: 0, runs: 0, simulations: 0 }] });
  await page.goto("/#/profile");
  await page.reload();
  await page.getByRole("tab", { name: "Sessions", exact: true }).click();
  await expect(page.getByTestId("auth-session-list")).toContainText("session-browser");
  await page.getByTestId("auth-session-revoke").click();
  await expect(page.getByTestId("account-revoke-confirm")).toBeVisible();
  await shot(page, "profile-revoke-confirm.png", "Profile — session revoke confirmation with command preview", "profile screen", "Revoke confirmation");
  await page.getByTestId("account-revoke-confirm").getByRole("button", { name: "Cancel" }).click();
  await page.getByTestId("user-menu-open").click();
  await expect(page.getByTestId("user-menu")).toBeVisible();
  await shot(page, "overlay-account-menu-accounts.png", "Account menu — accounts mode with sign-out", "global overlay", "Accounts");

  // 27. Connection — token required, degraded, version mismatch, and contract gate/mismatch.
  const TOKEN = "qr_browser_token_0123456789abcdef";
  await reset(page, { token: TOKEN });
  await page.goto("/#/connection");
  await page.reload();
  await expect(page.getByTestId("connection-state")).toContainText("token required");
  await shot(page, "connection-token-required.png", "Connection — bearer token required state", "connection screen", "Token required");
  await reset(page, { health: { state: "degraded", services: [{ name: "postgres", state: "down", detail: "connection refused" }] } });
  await page.goto("/#/connection");
  await page.reload();
  await expect(page.getByText("degraded", { exact: true })).toBeVisible();
  await shot(page, "connection-degraded.png", "Connection — degraded health with named down dependency", "connection screen", "Degraded");
  await reset(page, { version: { api: "quantrule.api/v2" } });
  await page.goto("/#/connection");
  await page.reload();
  await expect(page.getByText("version mismatch", { exact: true })).toBeVisible();
  await shot(page, "connection-version-mismatch.png", "Connection — API version mismatch state", "connection screen", "Version mismatch");
  const stale = "sha256:" + "f".repeat(64);
  await reset(page, { version: { client_contract: stale } });
  await page.goto("/#/connection");
  await page.reload();
  await expect(page.getByText("contract mismatch", { exact: true })).toBeVisible();
  await shot(page, "connection-contract-mismatch.png", "Connection — client contract mismatch state", "connection screen", "Contract mismatch");
  await go(page, "#/runs");
  await expect(page.getByTestId("contract-gate")).toBeVisible();
  await shot(page, "connection-contract-gate.png", "Contract gate — stale client blocked before content and data calls", "connection screen", "Contract gate");

  // 28. Run again prefill view in Configs.
  await reset(page, { routes: async (rawPath, route) => {
    const path = decodeURIComponent(rawPath);
    if (path === "/catalog/configs") { await route.fulfill({ json: [{ config_id: "cfg_abc", name: "btc-run.json", origin: "repository", valid: true, message: null, config_hash: DIGEST }] }); return true; }
    if (path === "/catalog/configs/cfg_abc") { await route.fulfill({ json: { summary: { config_id: "cfg_abc", name: "btc-run.json", origin: "repository", valid: true, message: null, config_hash: DIGEST }, created_at: "2025-01-01T00:00:00Z", run: { schema: "quantrule.run/v4" }, data: { data_version: DATA, instrument: "BTCUSDT" }, model: { schema: "quantrule.model/v4" }, execution: { fill_timeframe: "5m" }, portfolio: { policy_id: "single-position-conservative" }, strategy: { strategy_id: "strategy:trend@2025-01-01", execution_timeframe: "5m" }, references: [] } }); return true; }
    if (path === "/catalog/datasets") { await route.fulfill({ json: [dataset] }); return true; }
    if (path === "/inspect/coverage") { await route.fulfill({ json: COVERAGE }); return true; }
    if (path === `/runs/${RUN}`) { await route.fulfill({ json: { run_id: RUN, status: "succeeded", owner: "default", config_id: "cfg_abc", stages: [], model_artifact_id: null, provenance: { data_version: DATA, config_hash: DIGEST, model_version: "model:price-core@2026-12-13", image_digest: null }, artifacts: [], digest: DIGEST, error: null, allowed_actions: ["fetch"] } }); return true; }
    if (path.startsWith(`/runs/${RUN}/`)) { await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: false, note: "unavailable", points: [], trades: [], total: 0, limit: 100, rows: [], charts: [], references: [], versions: [] } }); return true; }
    if (path === "/runs") { await route.fulfill({ json: [] }); return true; }
    if (path === "/stages/runs") { await route.fulfill({ json: [] }); return true; }
    return false;
  }});
  await page.goto(`/#/runs/${encodeURIComponent(RUN)}`);
  await page.reload();
  await expect(page.getByTestId("run-rerun")).toBeVisible();
  await page.getByTestId("run-rerun").click();
  await expect(page.getByTestId("rerun-prefill")).toBeVisible();
  await shot(page, "configs-rerun-prefill.png", "Configs — Run again prefill with frozen model artifact", "configs screen", "Rerun prefill");

  writeFileSync(join(OUT, "capture-manifest.json"), JSON.stringify({ figures }, null, 2) + "\n");
});
