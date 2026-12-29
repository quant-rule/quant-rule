import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import { installFixture } from "./fixtures";

const PROGRAMME = {
  schema: "quantrule.programme/v1",
  programme_id: "PROGRAM-2026-12-28-01",
  title: "Balance-Price Ten-Premise Campaign",
  status: "closed",
  premise:
    "Ten model-tier premises test whether the causal balance_price volume-profile median reading and the derived state/event transforms named in the charter carry forward directional, magnitude, risk, structural, and context information on model_dev.",
  economic_rationale:
    "balance_price is the volume-weighted median of the rolling profile: the price splitting recent traded volume into equal halves.",
  tier: "model",
  frozen: ["data", "strategy", "execution", "portfolio"],
  partitions: [
    { name: "model_dev", from: "2018-01-01", to: "2020-12-31", use: "Exploration and screening" },
    { name: "model_validation", from: "2021-01-01", to: "2022-12-31", use: "Not opened" },
    { name: "model_confirmation", from: "2023-01-01", to: "2023-12-31", use: "Not opened" },
  ],
  budget: { max_parallel_cells: 1, iteration_cap: 1, holdout: "closed" },
  cells: [
    {
      cell_id: "CELL-01",
      hypothesis: "balance_price displacement sign predicts the forward barrier outcome in its sign direction",
      family: "indicator direction, BP-01-side",
      primary: true,
    },
    {
      cell_id: "CELL-02",
      hypothesis: "balance_price close reclaim signals continuation and loss signals negative direction",
      family: "indicator direction, BP-02-reclaim",
      primary: true,
    },
    {
      cell_id: "CELL-03",
      hypothesis: "balance_price migration sign predicts the forward barrier outcome in its sign direction",
      family: "indicator direction, BP-03-migration",
      primary: true,
    },
    {
      cell_id: "CELL-04",
      hypothesis: "higher balance_price stability precedes a wider forward realized range",
      family: "indicator magnitude, BP-04-compression",
      primary: true,
    },
    {
      cell_id: "CELL-05",
      hypothesis: "larger absolute displacement from balance_price ranks forward realized range higher",
      family: "indicator magnitude, BP-05-stretch",
      primary: true,
    },
    {
      cell_id: "CELL-06",
      hypothesis: "larger upper balance_price stretch ranks forward downside excursion higher",
      family: "indicator risk, BP-06-downside-risk",
      primary: true,
    },
    {
      cell_id: "CELL-07",
      hypothesis: "a balance_price test produces a stronger path reaction than matched non-event bars",
      family: "event structure, BP-07-test",
      primary: true,
    },
    {
      cell_id: "CELL-08",
      hypothesis: "POC above balance_price increases the directional effect of a balance_price reclaim",
      family: "indicator context, BP-08-poc-skew",
      primary: true,
    },
    {
      cell_id: "CELL-09",
      hypothesis: "elevated relative volume increases the path reaction of a balance_price test",
      family: "indicator context, BP-09-test-volume",
      primary: true,
    },
    {
      cell_id: "CELL-10",
      hypothesis: "a value-area breakout aligned with the balance_price side has a larger directional effect",
      family: "event context, BP-10-va-side",
      primary: true,
    },
  ],
  charter: "docs/governance/2026-12-28/balance-price-ten-premise-campaign.md",
  adr: "docs/adr/2026-12-02/1415-programme-view.md",
  links: {
    runs: [
      {
        improvement_id: "MODEL-2026-11-17-01",
        tier: "model",
        state: "submitted",
        decision: null,
        created_at: "2026-11-17T00:00:00Z",
        submitted_at: "2026-11-17T00:05:00Z",
        decided_at: null,
      },
    ],
    baselines: [
      {
        baseline_id: "MODEL-2026-12-28-01",
        tier: "model",
        run_id: "MODEL-2026-12-28-01",
        improvement_id: null,
        accepted_by: "Human",
        accepted_on: "2026-12-28",
        scope: "1m, 4 ATR over 20 bars",
        supersedes: null,
        created_at: "2026-12-28T00:00:00Z",
      },
    ],
    iterations_used: 1,
  },
};

async function mock(page: import("@playwright/test").Page, links = true): Promise<void> {
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/programme") {
        await route.fulfill({
          json: {
            ...PROGRAMME,
            links: links ? PROGRAMME.links : { runs: [], baselines: [], iterations_used: 0 },
          },
        });
        return true;
      }
      return false;
    },
  });
}

test("renders the programme record, budget, cells, and links", async ({ page }) => {
  await mock(page);
  await page.goto("/");
  await openScreen(page, "Programme");
  const panel = page.getByTestId("programme");
  await expect(panel).toContainText("Balance-Price Ten-Premise Campaign");
  await expect(panel).toContainText("Ten model-tier premises");
  await expect(page.getByTestId("programme-summary")).toContainText("3 partitions");
  await expect(page.getByTestId("programme-summary")).toContainText("10 cells");
  await expect(page.getByTestId("programme-budget")).toContainText("closed");
  await expect(page.getByTestId("programme-partitions")).toContainText("model_dev");
  await expect(page.getByTestId("programme-cells")).toContainText("CELL-10");
  await expect(page.getByTestId("programme-links")).toContainText("MODEL-2026-11-17-01");
  await expect(page.getByTestId("programme-links")).toContainText("MODEL-2026-12-28-01");
  await page.getByRole("button", { name: "MODEL-2026-11-17-01" }).click();
  await expect.poll(() => new URL(page.url()).hash.split("?")[0]).toBe("#/research/MODEL-2026-11-17-01");
});

test("shows an empty links state for a new profile", async ({ page }) => {
  await mock(page, false);
  await page.goto("/");
  await openScreen(page, "Programme");
  await expect(page.getByTestId("programme-links")).toContainText(
    "No improvement run or baseline is linked",
  );
});

test("shows the published iteration count over the cap", async ({ page }) => {
  const runs = Array.from({ length: 12 }, (_, index) => ({
    ...PROGRAMME.links.runs[0]!,
    improvement_id: `MODEL-2026-11-17-${String(index).padStart(2, "0")}`,
  }));
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/programme") {
        await route.fulfill({
          json: {
            ...PROGRAMME,
            budget: { ...PROGRAMME.budget, iteration_cap: 5 },
            links: { runs, baselines: [], iterations_used: 12 },
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Programme");
  await expect(page.getByTestId("programme-iteration-count")).toHaveText("12 / 5");
  await expect(page.getByTestId("programme-over-cap")).toBeVisible();
});

test("renders the shared ELPM report and unavailable bars without recalculating", async ({
  page,
}) => {
  const readings = Array.from({ length: 70 }, (_, index) => ({
    name: `reading_${index}`,
    mass_units: index === 0 ? "12345" : "0",
  }));
  const outOfRange = Array.from({ length: 10 }, (_, index) => ({
    name: `out_of_range_${index}`,
    mass_units: index === 9 ? "67" : "0",
  }));
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/programme") {
        await route.fulfill({ json: PROGRAMME });
        return true;
      }
      if (path === "/model/elpm/report") {
        const query = new URL(route.request().url()).searchParams;
        const unavailable = query.get("bar") === "0";
        await route.fulfill({
          json: {
            schema: "quantrule.elpm-report/v1",
            model_version: "model:liquidation-pressure@2026-12-20",
            data_version: query.get("data_version") ?? "",
            timeframe: query.get("timeframe") ?? "5m",
            timeframe_secs: 300,
            as_of_bar_index: unavailable ? 0 : 2,
            as_of_timestamp: 1704067500,
            available: !unavailable,
            unavailable_reason_code: unavailable ? 1 : null,
            distribution_coverage_code: unavailable ? null : 2,
            reference_close: unavailable ? null : 100.0,
            window_start_bar_index: unavailable ? null : 0,
            window_end_bar_index: unavailable ? null : 2,
            lookback: 3,
            grid: {
              k_min: -10,
              k_max: 10,
              anchor: 100.0,
              multiplier: 1.0025,
              price_scale: 10000,
              mass_scale: 100,
              boundary_count: 21,
              bin_count: 20,
              grid_hash: `sha256:${"9".repeat(64)}`,
            },
            readings: unavailable
              ? readings.map((field) => ({ ...field, mass_units: null }))
              : readings,
            out_of_range: unavailable
              ? outOfRange.map((field) => ({ ...field, mass_units: null }))
              : outOfRange,
            distribution: unavailable
              ? []
              : [
                  {
                    side_code: 1,
                    leverage_scenario_id: "5x",
                    price_bin_index: -3,
                    pressure_mass_units: "89",
                  },
                ],
            distribution_schema: "quantrule.elpm-distribution/v1",
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Programme");
  const panel = page.getByTestId("elpm-report");
  await expect(panel).toBeVisible();
  await panel.getByLabel("Data version").fill("sha256:" + "c".repeat(64));
  await panel.getByLabel("Config id").fill("cfg_elpm");
  await panel.getByLabel("Timeframe").fill("5m");
  await panel.getByRole("button", { name: "Read ELPM report" }).click();
  await expect(panel).toContainText("available: yes");
  await expect(panel).toContainText("coverage: partial");
  await expect(panel).toContainText("out_of_range_9");
  await expect(panel).toContainText("67");
  await expect(panel).toContainText("12345");
  await expect(panel).toContainText("long");
  await expect(panel).toContainText("5x");
  await expect(panel).toContainText("-3");
  await expect(panel).toContainText("89");

  await panel.getByLabel("Bar index").fill("0");
  await panel.getByRole("button", { name: "Read ELPM report" }).click();
  await expect(panel).toContainText("available: no");
  await expect(panel).toContainText("reason: window incomplete");
  await expect(panel.getByTestId("elpm-unavailable")).toContainText(
    "No data for this bar",
  );
  await expect(panel).not.toContainText("In-grid distribution");
});

test("ELPM report clears on a profile switch and drops the prior scope", async ({ page }) => {
  await installFixture(page, {
    profiles: [
      { profile_id: "default", name: "Default", datasets: 0, runs: 0, simulations: 0 },
      { profile_id: "alpha", name: "Alpha", datasets: 0, runs: 0, simulations: 0 },
    ],
    routes: async (path, route) => {
      if (path === "/programme") {
        await route.fulfill({ json: PROGRAMME });
        return true;
      }
      if (path === "/model/elpm/report") {
        await route.fulfill({
          json: {
            schema: "quantrule.elpm-report/v1",
            model_version: "model:default-elpm",
            data_version: "sha256:" + "c".repeat(64),
            timeframe: "5m",
            timeframe_secs: 300,
            as_of_bar_index: 0,
            as_of_timestamp: 1704067200,
            available: false,
            unavailable_reason_code: 1,
            distribution_coverage_code: null,
            reference_close: null,
            window_start_bar_index: null,
            window_end_bar_index: null,
            lookback: 1,
            grid: {
              k_min: -1,
              k_max: 1,
              anchor: 1,
              multiplier: 1,
              price_scale: 1,
              mass_scale: 1,
              boundary_count: 1,
              bin_count: 1,
              grid_hash: "sha256:" + "9".repeat(64),
            },
            readings: [],
            out_of_range: [],
            distribution: [],
            distribution_schema: "quantrule.elpm-distribution/v1",
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Programme");
  const panel = page.getByTestId("elpm-report");
  await panel.getByLabel("Data version").fill("sha256:" + "c".repeat(64));
  await panel.getByLabel("Config id").fill("cfg_elpm");
  await panel.getByLabel("Timeframe").fill("5m");
  await panel.getByRole("button", { name: "Read ELPM report" }).click();
  await expect(panel).toContainText("model:default-elpm");

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(panel).not.toContainText("model:default-elpm");
  await expect(panel.getByLabel("Data version")).toHaveValue("");
  await expect(panel).toContainText("Enter a dataset, config, and timeframe");
});

test("a missing iterations_used stays unavailable without inferring from runs", async ({
  page,
}) => {
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/programme") {
        await route.fulfill({
          json: {
            ...PROGRAMME,
            links: {
              runs: PROGRAMME.links.runs,
              baselines: PROGRAMME.links.baselines,
            },
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Programme");
  await expect(page.getByTestId("programme-iteration-count")).toHaveText("unavailable / 1");
  await expect(page.getByTestId("programme-budget")).toContainText(
    "does not infer one from the capped linked-run list",
  );
  await expect(page.getByTestId("programme-iteration-progress")).toHaveAttribute("value", "0");
});
