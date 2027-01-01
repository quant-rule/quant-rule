import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Page } from "@playwright/test";
import { installFixture } from "./fixtures";

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const RUN = "sha256:" + "b".repeat(64);
const IMPROVEMENT = "MODEL-2026-11-17-01";
const BASELINE = "MODEL-2026-11-04-04..05";

const FULL = {
  counts: {
    active_runs: 1,
    recent_results: 1,
    pending_decisions: 1,
    baselines: 1,
    datasets: 1,
  },
  active_runs: [
    {
      run_id: RUN,
      status: "running",
      config_id: "cfg_abc",
      data_version: DATA,
      submitted_at: "2026-11-17T00:00:00Z",
      elapsed_ms: null,
    },
  ],
  recent_results: [
    {
      run_id: DIGEST,
      status: "succeeded",
      config_id: "cfg_abc",
      data_version: DATA,
      submitted_at: "2026-11-16T00:00:00Z",
      elapsed_ms: 1200,
    },
  ],
  pending_decisions: [
    {
      improvement_id: IMPROVEMENT,
      tier: "model",
      state: "submitted",
      submitted_at: "2026-11-17T00:05:00Z",
    },
  ],
  baselines: [
    {
      baseline_id: BASELINE,
      tier: "model",
      run_id: BASELINE,
      improvement_id: null,
      accepted_by: "Human",
      accepted_on: "2026-11-04",
      scope: "1m, 4 ATR over 20 bars",
      supersedes: null,
      created_at: "2026-11-04T00:00:00Z",
    },
  ],
  latest_datasets: [
    {
      data_version: DATA,
      name: "candles.csv",
      candles: 3,
      first_bar: 1_704_067_200,
      last_bar: 1_704_067_320,
      bytes: 96,
    },
  ],
};

const EMPTY = {
  counts: {
    active_runs: 0,
    recent_results: 0,
    pending_decisions: 0,
    baselines: 0,
    datasets: 0,
  },
  active_runs: [],
  recent_results: [],
  pending_decisions: [],
  baselines: [],
  latest_datasets: [],
};

const SCOPE_PATHS = [
  "/catalog/datasets",
  "/catalog/configs",
  "/runs",
  "/research/runs",
  "/research/baselines",
  "/research/invalidations",
  "/simulation/runs",
  "/stages/runs",
  "/packs",
  "/signals",
];

async function mockOverview(page: Page): Promise<void> {
  await installFixture(page, {
    profiles: [
      { profile_id: "default", name: "Default", datasets: 1, runs: 1, simulations: 0 },
      { profile_id: "alpha", name: "Alpha", datasets: 0, runs: 0, simulations: 0 },
    ],
    routes: async (path, route) => {
      if (path === "/overview" && route.request().method() === "GET") {
        const profile = route.request().headers()["x-quantrule-profile"] ?? "default";
        await route.fulfill({ json: profile === "alpha" ? EMPTY : FULL });
        return true;
      }
      if (SCOPE_PATHS.includes(path)) {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
}

test("lands on the overview and opens the work it names", async ({ page }) => {
  await mockOverview(page);
  await page.goto("/");

  await expect(page.getByTestId("overview")).toBeVisible();
  await expect(page.getByTestId("overview")).toContainText("What to work on now");
  await expect(page.getByTestId("overview-active")).toContainText("running");
  await expect(page.getByTestId("overview-active")).toContainText("cfg_abc");
  await expect(page.getByTestId("research-desk")).toContainText("Research Desk");
  await expect(page.getByTestId("research-desk-step-data")).toContainText("ready");
  await expect(page.getByTestId("research-desk-step-decision")).toContainText("human review");
  await expect(page.getByTestId("overview-next-action")).toContainText("research decision");
  await expect(page.getByTestId("overview-results")).toContainText("succeeded");
  await expect(page.getByTestId("overview-results")).toContainText("1.2s");
  await expect(page.getByTestId("overview-decisions")).toContainText(IMPROVEMENT);
  await expect(page.getByTestId("overview-baselines")).toContainText(BASELINE);
  await expect(page.getByTestId("overview-data")).toContainText("candles.csv");
  await expect(page.getByTestId("overview-data")).toContainText("2024-01-01 00:00:00Z");
  await expect(
    page.getByRole("button", { name: /^active backtests:/ }),
  ).toBeVisible();

  await page.getByTestId("overview-active").getByRole("button").first().click();
  await expect.poll(() => new URL(page.url()).hash).toBe(`#/runs/${encodeURIComponent(RUN)}`);

  await openScreen(page, "Overview");
  await expect(page.getByTestId("overview-decisions")).toContainText(IMPROVEMENT);
  await page.getByTestId("overview-decisions").getByRole("button").first().click();
  await expect.poll(() => new URL(page.url()).hash.split("?")[0]).toBe(`#/research/${encodeURIComponent(IMPROVEMENT)}`);

  await openScreen(page, "Overview");
  await expect(page.getByTestId("overview-data")).toContainText("candles.csv");
  await page.getByTestId("overview-data").getByRole("button").first().click();
  await expect.poll(() => new URL(page.url()).hash).toBe(`#/datasets/${encodeURIComponent(DATA)}`);
});

test("opens the accepted baseline row at its detail", async ({ page }) => {
  const baseline = FULL.baselines[0]!;
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/overview" && route.request().method() === "GET") {
        await route.fulfill({ json: FULL });
        return true;
      }
      if (path === "/research/runs" || path === "/research/invalidations") {
        await route.fulfill({ json: [] });
        return true;
      }
      if (path === "/research/baselines") {
        await route.fulfill({ json: [baseline] });
        return true;
      }
      if (path === "/research/baselines/model") {
        await route.fulfill({ json: baseline });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await expect(page.getByTestId("overview-baselines")).toContainText(BASELINE);
  await page.getByTestId("overview-baselines").getByRole("button", { name: "Open" }).click();
  await expect.poll(() => new URL(page.url()).hash).toContain("baseline=");
  await expect(page.getByTestId("baseline-detail")).toContainText(BASELINE);
  await expect(page.getByTestId("baseline-detail")).toContainText("1m, 4 ATR over 20 bars");
});

test("shows an empty overview without inventing work", async ({ page }) => {
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/overview") {
        await route.fulfill({ json: EMPTY });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");

  await expect(page.getByTestId("overview-active")).toContainText(
    "No queued or running backtests",
  );
  await expect(page.getByTestId("overview-results")).toContainText(
    "No succeeded backtest yet",
  );
  await expect(page.getByTestId("overview-decisions")).toContainText(
    "No research record waits for a decision",
  );
  await expect(page.getByTestId("overview-baselines")).toContainText(
    "No accepted baseline yet",
  );
  await expect(page.getByTestId("overview-data")).toContainText("No dataset yet");
});

test("reloads the overview when the profile changes", async ({ page }) => {
  await mockOverview(page);
  await page.goto("/");
  await expect(page.getByTestId("overview-active")).toContainText("running");

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByTestId("overview-active")).toContainText(
    "No queued or running backtests",
  );
  await expect(page.getByTestId("overview-data")).toContainText("No dataset yet");
});

test("prioritizes a failed backtest over pending decisions", async ({ page }) => {
  const failed = {
    ...FULL,
    active_runs: [{ ...FULL.active_runs[0]!, status: "failed" }],
  };
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/overview") {
        await route.fulfill({ json: failed });
        return true;
      }
      if (SCOPE_PATHS.includes(path)) {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");

  await expect(page.getByTestId("overview-next-action")).toContainText("failed backtest needs attention");
  await expect(page.getByTestId("overview-next-action").getByRole("button")).toHaveText("Review backtests");
  await expect(page.getByTestId("research-desk-step-backtest")).toContainText("failed");
});
