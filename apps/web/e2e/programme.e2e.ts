import { expect, test } from "@playwright/test";
import { installFixture } from "./fixtures";

const PROGRAMME = {
  schema: "quantrule.programme/v1",
  programme_id: "PROGRAM-2026-11-04-04",
  title: "V5 Model Program",
  status: "closed",
  premise: "a multi-day horizon may absorb cost",
  economic_rationale: "cost is per trade",
  tier: "model",
  frozen: ["data", "strategy", "execution", "portfolio", "analytics"],
  partitions: [
    { name: "model_dev", from: "2018-01-01", to: "2020-12-31", use: "development" },
  ],
  budget: { max_parallel_cells: 1, iteration_cap: 1, holdout: "closed" },
  cells: [
    { cell_id: "CELL-01", hypothesis: "a trend continues", family: "type 3", family_state: "trend", primary: true },
  ],
  charter: "docs/governance/2026-11-04/v5-program-charter.md",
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
        baseline_id: "MODEL-2026-11-04-04..05",
        tier: "model",
        run_id: "MODEL-2026-11-04-04..05",
        improvement_id: null,
        accepted_by: "Human",
        accepted_on: "2026-11-04",
        scope: "1m, 4 ATR over 20 bars",
        supersedes: null,
        created_at: "2026-11-04T00:00:00Z",
      },
    ],
  },
};

async function mock(page: import("@playwright/test").Page, links = true): Promise<void> {
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/programme") {
        await route.fulfill({
          json: {
            ...PROGRAMME,
            links: links ? PROGRAMME.links : { runs: [], baselines: [] },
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
  await page.getByRole("button", { name: /Programme/ }).click();
  const panel = page.getByTestId("programme");
  await expect(panel).toContainText("V5 Model Program");
  await expect(panel).toContainText("a multi-day horizon");
  await expect(page.getByTestId("programme-budget")).toContainText("closed");
  await expect(page.getByTestId("programme-partitions")).toContainText("model_dev");
  await expect(page.getByTestId("programme-cells")).toContainText("CELL-01");
  await expect(page.getByTestId("programme-links")).toContainText("MODEL-2026-11-17-01");
  await expect(page.getByTestId("programme-links")).toContainText("MODEL-2026-11-04-04..05");
  await page.getByRole("button", { name: "MODEL-2026-11-17-01" }).click();
  await expect.poll(() => new URL(page.url()).hash.split("?")[0]).toBe("#/research/MODEL-2026-11-17-01");
});

test("shows an empty links state for a new profile", async ({ page }) => {
  await mock(page, false);
  await page.goto("/");
  await page.getByRole("button", { name: /Programme/ }).click();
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
  await page.getByRole("button", { name: /Programme/ }).click();
  await expect(page.getByTestId("programme-iteration-count")).toHaveText("12 / 5");
  await expect(page.getByTestId("programme-over-cap")).toBeVisible();
});
