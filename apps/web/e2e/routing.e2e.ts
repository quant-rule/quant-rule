import { expect, test } from "@playwright/test";
import type { Route } from "@playwright/test";
import { installFixture } from "./fixtures";

const RUN = "sha256:" + "b".repeat(64);
const OTHER = "sha256:" + "c".repeat(64);
const DATA = "sha256:" + "d".repeat(64);

function summary(runId: string) {
  return {
    run_id: runId,
    status: "succeeded",
    config_id: "cfg_abc",
    data_version: DATA,
    submitted_at: "2026-11-13T12:00:00Z",
    elapsed_ms: 1_200,
    allowed_actions: ["fetch"],
  };
}

function detail(runId: string) {
  return {
    run_id: runId,
    status: "succeeded",
    owner: "default",
    stages: [{ name: "data", state: "done", elapsed_ms: 1_200 }],
    model_artifact_id: null,
    provenance: {
      data_version: DATA,
      config_hash: null,
      config_hash_unavailable: "not_recorded",
      model_version: "M1.0",
      image_digest: null,
      image_digest_unavailable: "not_recorded",
    },
    artifacts: [],
    digest: "sha256:" + "e".repeat(64),
    error: null,
    allowed_actions: ["fetch"],
  };
}

/** A run fixture with two records, enough to move between them. */
async function install(page: import("@playwright/test").Page): Promise<void> {
  await installFixture(page, {
    routes: async (rawPath, route: Route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/runs") {
        await route.fulfill({ json: [summary(RUN), summary(OTHER)] });
        return true;
      }
      if (path === `/runs/${RUN}` || path === `/runs/${OTHER}`) {
        await route.fulfill({ json: detail(path.endsWith(RUN) ? RUN : OTHER) });
        return true;
      }
      if (path.startsWith("/runs/") && path.endsWith("/annotations")) {
        await route.fulfill({ json: [] });
        return true;
      }
      if (path.startsWith("/runs/") && path.endsWith("/lineage")) {
        await route.fulfill({ json: { run_id: RUN, recorded_at: null, references: [] } });
        return true;
      }
      if (path.startsWith("/runs/") && path.endsWith("/report")) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            data_version: DATA,
            config_hash: null,
            model_artifact_id: null,
            digest: null,
            available: false,
            note: "no metrics",
            metrics: null,
          },
        });
        return true;
      }
      if (path.startsWith("/runs/") && path.endsWith("/equity")) {
        await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: false, note: "none", points: [] } });
        return true;
      }
      if (path.startsWith("/runs/") && path.endsWith("/trades")) {
        await route.fulfill({
          json: { run_id: RUN, status: "succeeded", available: false, note: "none", total: 0, limit: 100, trades: [] },
        });
        return true;
      }
      return false;
    },
  });
}

test("a run is addressable on cold load", async ({ page }) => {
  await install(page);
  await page.goto(`/#/runs/${encodeURIComponent(RUN)}`);
  await expect(page.getByRole("heading", { name: "Run detail" })).toBeVisible();
  await expect(page.getByTestId("run-status")).toContainText("succeeded");
});

test("opening a record writes the URL and survives a reload", async ({ page }) => {
  await install(page);
  await page.goto("/#/runs");
  await page.getByTestId("run-table").getByRole("button", { name: "Open" }).first().click();
  await expect(page.getByRole("heading", { name: "Run detail" })).toBeVisible();
  await expect(page).toHaveURL(new RegExp(encodeURIComponent(RUN)));

  await page.reload();
  await expect(page.getByRole("heading", { name: "Run detail" })).toBeVisible();
});

test("Back returns to the list and Forward reopens the record", async ({ page }) => {
  await install(page);
  await page.goto("/#/runs");
  await page.getByTestId("run-table").getByRole("button", { name: "Open" }).first().click();
  await expect(page.getByRole("heading", { name: "Run detail" })).toBeVisible();

  await page.goBack();
  await expect(page.getByRole("heading", { name: "Run detail" })).toHaveCount(0);

  await page.goForward();
  await expect(page.getByRole("heading", { name: "Run detail" })).toBeVisible();
});

test("the open tab is addressable", async ({ page }) => {
  await install(page);
  await page.goto(`/#/runs/${encodeURIComponent(RUN)}?tab=equity`);
  await expect(page.getByTestId("run-equity")).toBeVisible();
  await expect(page.getByTestId("run-report")).toHaveCount(0);
  await expect(page.getByTestId("breadcrumb")).toContainText("bbbbbbbb");
  await expect(page.getByTestId("breadcrumb")).toContainText("equity");
});

test("a direct link to another section opens that record", async ({ page }) => {
  await install(page);
  await page.goto(`/#/runs/${encodeURIComponent(OTHER)}`);
  await expect(page.getByTestId("run-status")).toContainText(OTHER.slice(0, 12));
});
