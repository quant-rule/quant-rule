import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Route } from "@playwright/test";
import { installFixture } from "./fixtures";

const RUN = "sha256:" + "b".repeat(64);
const DATA = "sha256:" + "c".repeat(64);

async function openHistory(
  page: import("@playwright/test").Page,
): Promise<void> {
  let archived = false;
  let erased = false;
  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      const decoded = decodeURIComponent(path);
      if (decoded === "/runs") {
        await route.fulfill({
          json: erased
            ? []
            : [
                {
                  run_id: RUN,
                  status: "failed",
                  config_id: "cfg_abc",
                  data_version: DATA,
                  submitted_at: "2026-11-20T00:00:00Z",
                  elapsed_ms: null,
                  archived_at: archived ? "2026-11-20T01:00:00Z" : null,
                  allowed_actions: archived ? ["erase"] : ["archive"],
                },
              ],
        });
        return true;
      }
      if (decoded === `/runs/${RUN}/archive`) {
        archived = true;
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "failed",
            config_id: "cfg_abc",
            data_version: DATA,
            submitted_at: "2026-11-20T00:00:00Z",
            elapsed_ms: null,
            archived_at: "2026-11-20T01:00:00Z",
            allowed_actions: ["erase"],
          },
        });
        return true;
      }
      if (decoded === `/runs/${RUN}` && route.request().method() === "DELETE") {
        erased = true;
        await route.fulfill({ json: { record_id: RUN, bytes: 0 } });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "History");
}

test("archives and erases a run with typed confirmation", async ({ page }) => {
  await openHistory(page);
  const table = page.getByTestId("history-table");
  await expect(table).toContainText("sha256:bbbb");
  await expect(table).toContainText("failed");

  await page.getByTestId("history-archive").click();
  await expect(
    page.getByTestId("history-archive-confirm").getByTestId("command-preview"),
  ).toContainText("quantrule history archive");
  await page.getByTestId("history-archive-confirm").getByRole("button", { name: "Archive" }).click();
  await expect(table).toContainText("2026-11-20T01:00:00Z");
  await expect(page.getByTestId("history-erase")).toBeVisible();

  await page.getByTestId("history-erase").click();
  await expect(
    page.getByTestId("history-erase-dialog").getByTestId("command-preview"),
  ).toContainText("quantrule history erase");
  const confirm = page.getByTestId("history-confirm-input");
  await confirm.fill("wrong");
  await expect(page.getByTestId("history-confirm-erase")).toBeDisabled();
  await confirm.fill(RUN);
  await page.getByTestId("history-confirm-erase").click();
  await expect(page.getByTestId("history-table")).toHaveCount(0);
  await expect(page.getByText("No run records.")).toBeVisible();
});

test("a later 401 clears history rows and their actions", async ({ page }) => {
  let unauthorized = false;
  await installFixture(page, {
    profiles: [
      { profile_id: "default", name: "Default", datasets: 0, runs: 1, simulations: 0 },
      { profile_id: "alpha", name: "Alpha", datasets: 0, runs: 1, simulations: 0 },
    ],
    routes: async (path: string, route: Route) => {
      if (decodeURIComponent(path) !== "/runs") {
        return false;
      }
      if (unauthorized) {
        await route.fulfill({
          status: 401,
          json: {
            v: "quantrule.api/v1",
            error: {
              code: "auth.unauthorized",
              message: "a bearer token is required",
            },
          },
        });
        return true;
      }
      await route.fulfill({
        json: [
          {
            run_id: RUN,
            status: "failed",
            config_id: "cfg_abc",
            data_version: DATA,
            submitted_at: "2026-11-20T00:00:00Z",
            elapsed_ms: null,
            archived_at: null,
            allowed_actions: ["archive"],
          },
        ],
      });
      return true;
    },
  });
  await page.goto("/");
  await openScreen(page, "History");
  await expect(page.getByTestId("history-table")).toContainText("sha256:bbbb");

  unauthorized = true;
  await page.getByRole("button", { name: "Refresh" }).click();
  await expect(page.getByTestId("history-table")).toHaveCount(0);
  await expect(page.getByTestId("history-archive")).toHaveCount(0);
  await expect(page.getByText("No run records.")).toBeVisible();
});

test("previews archive and erase without calling the server", async ({ page }) => {
  const mutations: string[] = [];
  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      const decoded = decodeURIComponent(path);
      if (decoded === "/runs") {
        await route.fulfill({
          json: [
            {
              run_id: RUN,
              status: "failed",
              config_id: "cfg_abc",
              data_version: DATA,
              submitted_at: "2026-11-20T00:00:00Z",
              elapsed_ms: null,
              archived_at: null,
              allowed_actions: ["archive", "erase"],
            },
          ],
        });
        return true;
      }
      if (route.request().method() !== "GET") {
        mutations.push(`${route.request().method()} ${decoded}`);
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "History");

  const search = page.getByTestId("history-search");
  await search.fill("no-such-record");
  await expect(page.getByText("No run record matches the search.")).toBeVisible();
  await expect(page.getByTestId("history-table")).toHaveCount(0);
  await search.fill("bbbb");
  await expect(page.getByTestId("history-table")).toContainText("failed");
  await search.fill("");
  await expect(page.getByTestId("history-table")).toContainText("failed");

  await page.getByTestId("history-preview-archive").click();
  const preview = page.getByTestId("history-preview");
  await expect(preview).toContainText(`would archive run ${RUN}`);
  await expect(preview.locator('[data-field="dry_run"]')).toHaveText("true");

  await page.getByTestId("history-preview-erase").click();
  await expect(preview).toContainText(`would erase run ${RUN}`);
  expect(mutations).toEqual([]);
});

test("uses the default 50 limit and excludes archived records", async ({ page }) => {
  const queries: URLSearchParams[] = [];
  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      if (decodeURIComponent(path) === "/runs") {
        queries.push(new URL(route.request().url()).searchParams);
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "History");

  await expect(page.getByLabel("History limit")).toHaveAttribute(
    "placeholder",
    "default 50",
  );
  await expect.poll(() => queries.at(-1)?.get("include_archived")).toBeNull();
  expect(queries.at(-1)?.get("limit")).toBe("50");
  const includeArchived = page.getByTestId("history-include-archived");
  await expect(includeArchived).not.toBeChecked();

  await includeArchived.check();
  await expect.poll(() => queries.at(-1)?.get("include_archived")).toBe("true");

  const limit = page.getByLabel("History limit");
  await limit.fill("20");
  await limit.press("Tab");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("20");

  await limit.fill("");
  await limit.press("Tab");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("50");
});

test("the stage tab has no archive and no archive filter", async ({ page }) => {
  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      if (decodeURIComponent(path) === "/stages/runs") {
        await route.fulfill({
          json: [
            {
              stage_run_id: "sha256:" + "d".repeat(64),
              kind: "model",
              state: "succeeded",
              config_id: "cfg_abc",
              submitted_at: "2026-11-20T00:00:00Z",
              artifact_id: null,
              evidence: false,
              allowed_actions: ["delete"],
            },
          ],
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "History");
  await page.getByTestId("history-tab-stage").click();
  await expect(page.getByTestId("history-table")).toContainText("succeeded");
  await expect(page.getByTestId("history-archive")).toHaveCount(0);
  await expect(page.getByTestId("history-include-archived")).toHaveCount(0);
});


test("a profile switch clears and reloads history without Refresh", async ({ page }) => {
  const defaultRun = "sha256:" + "1".repeat(64);
  const alphaRun = "sha256:" + "2".repeat(64);
  let releaseAlpha!: () => void;
  const alphaGate = new Promise<void>((resolve) => {
    releaseAlpha = resolve;
  });
  await installFixture(page, {
    profiles: [
      { profile_id: "default", name: "Default", datasets: 0, runs: 1, simulations: 0 },
      { profile_id: "alpha", name: "Alpha", datasets: 0, runs: 1, simulations: 0 },
    ],
    routes: async (path: string, route: Route) => {
      if (decodeURIComponent(path) !== "/runs") {
        return false;
      }
      const profile = route.request().headers()["x-quantrule-profile"] ?? "default";
      if (profile === "alpha") {
        await alphaGate;
      }
      const runId = profile === "alpha" ? alphaRun : defaultRun;
      await route.fulfill({
        json: [
          {
            run_id: runId,
            status: "succeeded",
            config_id: profile === "alpha" ? "cfg_alpha" : "cfg_default",
            data_version: DATA,
            submitted_at: "2026-11-20T00:00:00Z",
            elapsed_ms: null,
            archived_at: null,
            allowed_actions: ["archive"],
          },
        ],
      });
      return true;
    },
  });
  await page.goto("/");
  await openScreen(page, "History");
  await expect(page.getByTestId("history-table")).toContainText("11111111");

  await page.getByLabel("Active profile").selectOption("alpha");
  // The alpha response is held open; a row still on screen would be stale.
  await expect(page.getByTestId("history-table")).toHaveCount(0);
  await expect(page.getByText("Loading history…")).toBeVisible();

  releaseAlpha();
  await expect(page.getByTestId("history-table")).toContainText("22222222");
  await expect(page.getByTestId("history-table")).not.toContainText("11111111");
});

test("erases a stage after typed confirmation", async ({ page }) => {
  const stageId = "sha256:" + "d".repeat(64);
  let deleted = false;
  const deletes: string[] = [];
  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      const decoded = decodeURIComponent(path);
      if (decoded === "/stages/runs") {
        await route.fulfill({
          json: deleted
            ? []
            : [
                {
                  stage_run_id: stageId,
                  kind: "model",
                  state: "succeeded",
                  config_id: "cfg_abc",
                  submitted_at: "2026-11-20T00:00:00Z",
                  artifact_id: null,
                  evidence: false,
                  allowed_actions: ["delete"],
                },
              ],
        });
        return true;
      }
      if (decoded === `/stages/runs/${stageId}` && route.request().method() === "DELETE") {
        deleted = true;
        deletes.push(decoded);
        await route.fulfill({ status: 204, body: "" });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "History");
  await page.getByTestId("history-tab-stage").click();
  await expect(page.getByTestId("history-archive")).toHaveCount(0);

  await page.getByTestId("history-erase").click();
  await page.getByTestId("history-confirm-input").fill("wrong");
  await expect(page.getByTestId("history-confirm-erase")).toBeDisabled();
  await page.getByTestId("history-confirm-input").fill(stageId);
  await page.getByTestId("history-confirm-erase").click();

  await expect(page.getByText("No stage records.")).toBeVisible();
  expect(deletes).toEqual([`/stages/runs/${stageId}`]);
});

test("shows a protected refusal instead of hiding it", async ({ page }) => {
  const protectedId = "sha256:" + "f".repeat(64);
  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      const decoded = decodeURIComponent(path);
      if (decoded === "/runs") {
        await route.fulfill({
          json: [
            {
              run_id: protectedId,
              status: "succeeded",
              config_id: "cfg_abc",
              data_version: DATA,
              submitted_at: "2026-11-20T00:00:00Z",
              elapsed_ms: null,
              archived_at: "2026-11-20T01:00:00Z",
              allowed_actions: ["erase"],
            },
          ],
        });
        return true;
      }
      if (decoded === `/runs/${protectedId}` && route.request().method() === "DELETE") {
        await route.fulfill({
          status: 409,
          json: {
            v: "quantrule.api/v1",
            error: {
              code: "history.protected",
              message: "a succeeded run is evidence and cannot be erased",
            },
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "History");
  await page.getByTestId("history-erase").click();
  await page.getByTestId("history-confirm-input").fill(protectedId);
  await page.getByTestId("history-confirm-erase").click();
  await expect(page.getByRole("alert")).toContainText("history.protected");
  await expect(page.getByTestId("history-table")).toContainText("succeeded");
});
