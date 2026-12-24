import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Page, Route } from "@playwright/test";
import { installFixture } from "./fixtures";

type RunState = "queued" | "running" | "succeeded" | "failed" | "cancelled";

const DIGEST = "sha256:" + "a".repeat(64);
const RUN_ID = "sha256:" + "b".repeat(64);
const DATA = "sha256:" + "c".repeat(64);

function actions(status: RunState): string[] {
  if (status === "queued" || status === "running") {
    return ["cancel"];
  }
  return status === "succeeded" ? ["fetch"] : [];
}

function run(status: RunState) {
  return {
    run_id: RUN_ID,
    status,
    config_id: "cfg_abc",
    data_version: DATA,
    submitted_at: "2026-11-13T12:00:00Z",
    elapsed_ms: null,
    allowed_actions: actions(status),
  };
}

function runAt(id: string, status: RunState, submitted: string, config = "cfg_abc") {
  return {
    run_id: id,
    status,
    config_id: config,
    data_version: DATA,
    submitted_at: submitted,
    elapsed_ms: status === "succeeded" ? 1_200 : null,
    allowed_actions: status === "succeeded" ? ["fetch"] : ["cancel"],
  };
}

async function shell(route: Route): Promise<boolean> {
  const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
  if (path === "/version") {
    await route.fulfill({
      json: {
        product: "1.0.0",
        api: "quantrule.api/v1",
        image_digest: DIGEST,
        contracts: [],
      },
    });
    return true;
  }
  if (path === "/health" || path === "/ready") {
    await route.fulfill({
      json: {
        v: "quantrule.api/v1",
        state: "healthy",
        services: [],
        queue_depth: 0,
        workers: 1,
        image_digest: DIGEST,
      },
    });
    return true;
  }
  if (path === "/profiles") {
    await route.fulfill({
      json: [{ profile_id: "default", name: "Default", datasets: 0, runs: 0, simulations: 0 }],
    });
    return true;
  }
  return false;
}

async function openRuns(page: Page): Promise<void> {
  await page.goto("/");
  await openScreen(page, "Backtests");
}

test("polls a queued run through running to succeeded", async ({ page }) => {
  await page.clock.install();
  const sequence: RunState[] = ["queued", "running", "succeeded"];
  let reads = 0;

  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
    if (path === "/runs") {
      const status = sequence[Math.min(reads, sequence.length - 1)];
      reads += 1;
      return route.fulfill({ json: [run(status)] });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await openRuns(page);
  await expect(page.getByTestId("run-table").getByText("queued", { exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: /^Cancel/ })).toBeVisible();

  await page.clock.fastForward(2_100);
  await expect(page.getByTestId("run-table").getByText("running", { exact: true })).toBeVisible();

  await page.clock.fastForward(2_100);
  await expect(page.getByTestId("run-table").getByText("succeeded", { exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: /^Cancel/ })).toHaveCount(0);
});

test("refresh and one Resume continue after the watch timeout", async ({ page }) => {
  await page.clock.install();
  let reads = 0;

  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
    if (path === "/runs") {
      reads += 1;
      return route.fulfill({ json: [run("queued")] });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await openRuns(page);
  await page.locator('[data-field="timeout"]').fill("1");
  await page.clock.fastForward(2_100);
  await expect(page.getByText(/Polling stopped after 1 s/)).toBeVisible();
  const beforeRefresh = reads;

  await page.getByRole("button", { name: "Refresh" }).click();
  await expect.poll(() => reads).toBeGreaterThan(beforeRefresh);

  const beforeResume = reads;
  await page.getByRole("button", { name: "Resume" }).click();
  await expect(page.getByTestId("run-poll")).toContainText("Live polling");
  await page.clock.fastForward(2_100);
  await expect.poll(() => reads).toBeGreaterThan(beforeResume);
});

test("a failed report read is retried on Refresh", async ({ page }) => {
  let reportReads = 0;

  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
    if (path === "/runs") {
      return route.fulfill({ json: [run("succeeded")] });
    }
    if (path === `/runs/${encodeURIComponent(RUN_ID)}/report`) {
      reportReads += 1;
      if (reportReads === 1) {
        return route.fulfill({ status: 500, json: { code: "internal", message: "no" } });
      }
      return route.fulfill({
        json: {
          schema: "quantrule.run-report/v1",
          run_id: RUN_ID,
          status: "succeeded",
          available: true,
          metrics: {
            total_return: 0.02,
            max_drawdown: 0.01,
            trades: 1,
            profit_factor: 2,
          },
        },
      });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await openRuns(page);
  await expect.poll(() => reportReads).toBe(1);
  await page.getByRole("button", { name: "Refresh" }).click();
  await expect.poll(() => reportReads).toBeGreaterThan(1);
});

test("cancels an active run and shows the server's new state", async ({ page }) => {
  let status: RunState = "queued";

  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const path = new URL(request.url()).pathname.replace("/api/v1", "");
    if (path === `/runs/${encodeURIComponent(RUN_ID)}/cancel` && request.method() === "POST") {
      status = "cancelled";
      return route.fulfill({ json: { run_id: RUN_ID, status, owner: "default" } });
    }
    if (path === "/runs") {
      return route.fulfill({ json: [run(status)] });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await openRuns(page);
  await page.getByRole("button", { name: /^Cancel/ }).click();
  await expect(page.getByTestId("run-table").getByText("cancelled", { exact: true })).toBeVisible();
  await expect(page.getByRole("button", { name: /^Cancel/ })).toHaveCount(0);
});

test("an error clears the rows instead of showing stale runs", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
    if (path === "/runs") {
      return route.fulfill({
        status: 503,
        json: { error: { code: "queue.unavailable", message: "no queue is configured" } },
      });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await openRuns(page);
  await expect(page.getByText(/queue\.unavailable/)).toBeVisible();
  await expect(page.getByRole("table")).toHaveCount(0);
});

test("the list survives a reload because the server is the truth", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
    if (path === "/runs") {
      return route.fulfill({ json: [run("succeeded")] });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await openRuns(page);
  await expect(page.getByTestId("run-table").getByText("succeeded", { exact: true })).toBeVisible();

  await page.reload();
  await openScreen(page, "Backtests");
  await expect(page.getByTestId("run-table").getByText("succeeded", { exact: true })).toBeVisible();
});

test("filters the run list server-side", async ({ page }) => {
  const queries: URLSearchParams[] = [];
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const url = new URL(route.request().url());
    const path = url.pathname.replace("/api/v1", "");
    if (path === "/runs") {
      queries.push(url.searchParams);
      return route.fulfill({ json: [run("succeeded")] });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await openRuns(page);
  await expect(page.getByLabel("Run limit")).toHaveValue("50");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("50");
  await page.getByLabel("Run status").selectOption("succeeded");
  await expect.poll(() => queries.at(-1)?.get("status")).toBe("succeeded");

  await page.getByLabel("Run limit").fill("20");
  await page.getByLabel("Run limit").press("Tab");
  await expect(page.getByLabel("Run limit")).toHaveValue("20");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("20");
});

test("a running row without the cancel action shows no cancel control", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
    if (path === "/runs") {
      return route.fulfill({ json: [{ ...run("running"), allowed_actions: [] }] });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await openRuns(page);
  await expect(page.getByTestId("run-table").getByText("running", { exact: true })).toBeVisible();
  await expect(page.getByTestId("run-cancel")).toHaveCount(0);
});

function hashQuery(page: import("@playwright/test").Page): URLSearchParams {
  const hash = page.url().split("#")[1] ?? "";
  return new URLSearchParams(hash.split("?")[1] ?? "");
}

test("sorts, pages, restores filters, hides columns, and acts on a selection", async ({ page }) => {
  const A = "sha256:" + "1".repeat(64);
  const B = "sha256:" + "2".repeat(64);
  const C = "sha256:" + "3".repeat(64);
  const rows = [
    runAt(A, "succeeded", "2026-11-15T00:00:00Z", "cfg_c"),
    runAt(B, "failed", "2026-11-14T00:00:00Z", "cfg_a"),
    runAt(C, "running", "2026-11-13T00:00:00Z", "cfg_b"),
  ];
  const archives: string[] = [];
  let comparisons = 0;
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const url = new URL(request.url());
    const path = url.pathname.replace("/api/v1", "");
    if (path === "/runs" && request.method() === "GET") {
      const status = url.searchParams.get("status");
      return route.fulfill({ json: status === null ? rows : rows.filter((row) => row.status === status) });
    }
    if (path.endsWith("/archive") && request.method() === "POST") {
      archives.push(path);
      return route.fulfill({ json: {} });
    }
    if (path.endsWith("/compare") && request.method() === "GET") {
      comparisons += 1;
      return route.fulfill({
        json: {
          candidate_run_id: A,
          baseline_run_id: B,
          candidate_status: "succeeded",
          baseline_status: "failed",
          available: true,
          note: null,
          rows: [
            { metric: "total_return", candidate: 0.02, baseline: 0.01, delta: 0.01, direction: "higher" },
          ],
        },
      });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await page.goto("/#/runs?status=failed");
  await openScreen(page, "Backtests");
  await expect(page.getByLabel("Run status")).toHaveValue("failed");
  await expect(page.getByTestId("run-table")).toContainText("failed");
  await expect(page.getByTestId("run-table")).not.toContainText("succeeded");

  await page.getByLabel("Run status").selectOption("");
  await expect.poll(() => hashQuery(page).get("status")).toBeNull();
  await expect(page.getByTestId("run-table")).toContainText("succeeded");

  await page.getByTestId("run-table").getByRole("button", { name: /^Status/ }).click();
  await expect(page.getByTestId("run-table").locator('th[data-column="status"]')).toHaveAttribute("aria-sort", "ascending");
  const firstStatus = page.getByTestId("run-table").locator("tbody tr").first().locator('[data-field="status"]');
  await expect(firstStatus).toHaveText("failed");

  await page.getByTestId("run-columns").getByText("Columns").click();
  await page.getByTestId("run-columns").getByLabel("data_version").uncheck();
  await expect(page.getByTestId("run-table").locator('[data-field="data_version"]')).toHaveCount(0);
  await expect.poll(() => hashQuery(page).get("columns")).not.toContain("data_version");

  await page.getByLabel("Run limit").fill("2");
  await page.getByLabel("Run limit").press("Tab");
  await expect(page.getByTestId("run-table").locator("tbody tr")).toHaveCount(2);
  await page.getByRole("button", { name: "Next" }).click();
  await expect.poll(() => hashQuery(page).get("offset")).toBe("2");
  await expect(page.getByTestId("run-table").locator("tbody tr")).toHaveCount(1);

  await page.getByLabel("Run limit").fill("3");
  await page.getByLabel("Run limit").press("Tab");
  await page.getByLabel(`Select ${A}`).check();
  await page.getByLabel(`Select ${B}`).check();
  await page.getByRole("button", { name: "Compare selected" }).click();
  await expect(page.getByTestId("run-bulk-compare")).toContainText("total_return");
  await expect(page.getByTestId("run-bulk-compare")).toContainText("higher");
  expect(comparisons).toBe(1);

  await page.getByRole("button", { name: "Archive selected" }).click();
  await expect.poll(() => archives.length).toBe(2);
  await expect(page.getByTestId("run-bulk")).toContainText("Archived 2 runs");
});

test("a route query change updates run filters and survives Back and Forward", async ({
  page,
}) => {
  const queries: URLSearchParams[] = [];
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/runs" && route.request().method() === "GET") {
        queries.push(new URL(route.request().url()).searchParams);
        await route.fulfill({ json: [run("failed"), run("succeeded")] });
        return true;
      }
      return false;
    },
  });
  await page.goto("/#/runs?status=failed&limit=20");
  await expect(page.getByLabel("Run status")).toHaveValue("failed");
  await expect(page.getByLabel("Run limit")).toHaveValue("20");
  await expect.poll(() => queries.at(-1)?.get("status")).toBe("failed");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("20");

  await page.evaluate(() => {
    window.location.hash = "#/runs?status=succeeded&limit=10";
  });
  await expect(page.getByLabel("Run status")).toHaveValue("succeeded");
  await expect(page.getByLabel("Run limit")).toHaveValue("10");
  await expect.poll(() => queries.at(-1)?.get("status")).toBe("succeeded");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("10");

  await page.goBack();
  await expect(page.getByLabel("Run status")).toHaveValue("failed");
  await expect(page.getByLabel("Run limit")).toHaveValue("20");
  await page.goForward();
  await expect(page.getByLabel("Run status")).toHaveValue("succeeded");
  await expect(page.getByLabel("Run limit")).toHaveValue("10");
});
