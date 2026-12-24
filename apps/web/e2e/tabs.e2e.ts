import { expect, test } from "@playwright/test";
import type { Route } from "@playwright/test";
import { installFixture } from "./fixtures";
import { expectTablist, type TabSpec } from "./tabs";

const RUN = "sha256:" + "b".repeat(64);
const DATA = "sha256:" + "d".repeat(64);
const CONFIG = "sha256:" + "e".repeat(64);
const IMAGE = "sha256:" + "f".repeat(64);

const PROFILE_TABS: readonly TabSpec[] = [
  { id: "account", name: "Account" },
  { id: "sessions", name: "Sessions" },
  { id: "tokens", name: "Agent access" },
  { id: "notifications", name: "Notifications" },
  { id: "profiles", name: "Research profiles" },
];

const HELP_TABS: readonly TabSpec[] = [
  { id: "commands", name: "Commands" },
  { id: "panels", name: "Panels" },
  { id: "metrics", name: "Metrics" },
  { id: "charts", name: "Charts" },
  { id: "colors", name: "Colours" },
  { id: "glossary", name: "Glossary" },
  { id: "workflows", name: "Workflows" },
  { id: "layout", name: "CLI layout" },
  { id: "shortcuts", name: "Shortcuts" },
];

const WORKBENCH_TABS: readonly TabSpec[] = [
  { id: "data", name: "Data" },
  { id: "model", name: "Model" },
  { id: "strategy", name: "Strategy" },
  { id: "portfolio", name: "Portfolio" },
];

const ARTIFACT_TABS: readonly TabSpec[] = [
  { id: "packs", name: "Packs" },
  { id: "signals", name: "Signals" },
];

const RUN_TABS: readonly TabSpec[] = [
  { id: "record", name: "Record" },
  { id: "report", name: "Report" },
  { id: "analysis", name: "Analysis" },
  { id: "charts", name: "Charts" },
  { id: "trades", name: "Trades" },
  { id: "equity", name: "Equity" },
  { id: "compare", name: "Compare" },
];

const HISTORY_TABS: readonly TabSpec[] = [
  { id: "run", name: "Runs" },
  { id: "stage", name: "Stages" },
  { id: "research", name: "Research" },
  { id: "simulation", name: "Simulations" },
  { id: "dataset", name: "Datasets" },
];

test("profile hub tabs expose ARIA relationships and roving keyboard focus", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open", signedIn: true },
    profiles: [
      {
        profile_id: "alice-research",
        name: "Alice research",
        datasets: 0,
        runs: 0,
        simulations: 0,
      },
    ],
  });
  await page.goto("/#/profile");
  await expectTablist(page, "Account views", PROFILE_TABS, "profile", "account");
});

test("help tabs expose ARIA relationships and roving keyboard focus", async ({
  page,
}) => {
  await installFixture(page);
  await page.goto("/#/help");
  await expectTablist(page, "Help sections", HELP_TABS, "help", "commands");
});

test("workbench tabs expose ARIA relationships and roving keyboard focus", async ({
  page,
}) => {
  await installFixture(page, {
    routes: async (path, route) => {
      if (
        path === "/catalog/datasets" ||
        path === "/catalog/configs" ||
        path === "/stages/runs"
      ) {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto("/#/workbench");
  await expectTablist(page, "Diagnostic stage tabs", WORKBENCH_TABS, "workbench", "data");
});

test("artifact tabs expose ARIA relationships and roving keyboard focus", async ({
  page,
}) => {
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/catalog/packs" || path === "/signals") {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto("/#/packs");
  await expectTablist(
    page,
    "Research artifact tabs",
    ARTIFACT_TABS,
    "packs",
    "packs",
  );
});

test("run detail tabs expose ARIA relationships and roving keyboard focus", async ({
  page,
}) => {
  await installFixture(page, {
    routes: async (rawPath: string, route: Route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/runs") {
        await route.fulfill({
          json: [
            {
              run_id: RUN,
              status: "succeeded",
              config_id: "cfg_abc",
              data_version: DATA,
              submitted_at: "2026-11-13T12:00:00Z",
              elapsed_ms: 1_200,
            },
          ],
        });
        return true;
      }
      if (path === `/runs/${RUN}`) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            owner: "default",
            config_id: "cfg_abc",
            stages: [{ name: "data", state: "done", elapsed_ms: 1_200 }],
            model_artifact_id: null,
            provenance: {
              data_version: DATA,
              config_hash: CONFIG,
              config_hash_unavailable: null,
              model_version: "M1.0",
              image_digest: IMAGE,
              image_digest_unavailable: null,
            },
            artifacts: [],
            digest: "sha256:" + "a".repeat(64),
            error: null,
            allowed_actions: ["fetch"],
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/annotations` || path === `/runs/${RUN}/lineage`) {
        await route.fulfill({
          json:
            path.endsWith("/lineage")
              ? { run_id: RUN, recorded_at: null, references: [] }
              : [],
        });
        return true;
      }
      if (path === `/runs/${RUN}/analysis`) {
        await route.fulfill({
          json: {
            schema: "quantrule.analysis/v1",
            run_id: RUN,
            status: "succeeded",
            available: false,
            note: "no_trades",
            source_digest: null,
            sources: [],
            period: { from: null, to: null, days: 0, observations: 0 },
            assumptions: {
              risk_free_rate: 0,
              confidence: 0.95,
              bootstrap_resamples: 5000,
              monte_carlo_paths: 0,
              seed: 0,
              periods_per_year: null,
              benchmark_basis: "none",
              regime_rule: "none",
            },
            metrics: [],
            checks: [],
            monthly_returns: [],
            yearly_returns: [],
            regimes: [],
          },
        });
        return true;
      }
      if (path === `/catalog/configs/cfg_abc`) {
        await route.fulfill({
          json: {
            config_id: "cfg_abc",
            name: "run.json",
            origin: "repository",
            valid: true,
            message: null,
            config_hash: CONFIG,
            sections: {},
            summary: {
              config_id: "cfg_abc",
              name: "run.json",
              origin: "repository",
              valid: true,
              message: null,
              config_hash: CONFIG,
            },
            created_at: "2026-11-13T12:00:00Z",
            data: {},
            run: {},
            model: {},
            execution: {},
            portfolio: {},
            strategy: {},
            references: [],
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/report`) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            data_version: DATA,
            config_hash: CONFIG,
            model_artifact_id: null,
            digest: null,
            available: false,
            note: "no metrics",
            metrics: null,
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/equity`) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            available: false,
            note: "none",
            points: [],
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/trades`) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            available: false,
            note: "none",
            total: 0,
            limit: 100,
            trades: [],
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/charts`) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            available: false,
            note: "none",
            charts: [],
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/compare`) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            available: false,
            note: "none",
            rows: [],
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto(`/#/runs/${encodeURIComponent(RUN)}`);
  await expectTablist(page, "Run views", RUN_TABS, "run-view", "record");
});

test("history tabs expose ARIA relationships and roving keyboard focus", async ({
  page,
}) => {
  await installFixture(page, {
    routes: async (path, route) => {
      if (
        path === "/runs" ||
        path === "/stages/runs" ||
        path === "/research/runs" ||
        path === "/simulation/runs" ||
        path === "/catalog/datasets"
      ) {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto("/#/history");
  await expectTablist(page, "History kinds", HISTORY_TABS, "history", "run");
});

test("workbench tab follows a route query change", async ({ page }) => {
  await installFixture(page, {
    routes: async (path, route) => {
      if (
        path === "/catalog/datasets" ||
        path === "/catalog/configs" ||
        path === "/stages/runs"
      ) {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto("/#/workbench?tab=model");
  await expect(page.getByRole("tab", { name: "Model" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await page.evaluate(() => {
    window.location.hash = "#/workbench?tab=strategy";
  });
  await expect(page.getByRole("tab", { name: "Strategy" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await page.goBack();
  await expect(page.getByRole("tab", { name: "Model" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
});
