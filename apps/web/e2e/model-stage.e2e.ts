import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Page, Route } from "@playwright/test";
import { createHash } from "node:crypto";

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const CONFIG = "sha256:" + "d".repeat(64);
const IMAGE = "sha256:" + "e".repeat(64);
const STAGE = "sha256:" + "f".repeat(64);
const ARTIFACT = "sha256:" + "9".repeat(64);
const EVENTS = "timeframe_secs,event_index,event_code\n300,0,1\n900,0,2\n300,1,3\n";
const REPORT =
  '{"model_version":"1.3.0","view_contract":"quantrule.model-view/v4",' +
  '"data_version":"fixture","requested_period":{"from":null,"to":null},' +
  '"flat_report":{"timeframes":[{"timeframe_secs":900,"bars":0,"expected_bars":1,"coverage_share":0.0},' +
  '{"timeframe_secs":300,"bars":3,"expected_bars":3,"coverage_share":1.0}]}}';
const EVENTS_SHA = "sha256:" + createHash("sha256").update(EVENTS).digest("hex");
const REPORT_SHA = "sha256:" + createHash("sha256").update(REPORT).digest("hex");

function actions(state: string, kind: "summary" | "detail" = "summary"): string[] {
  if (state === "queued" || state === "running") {
    return kind === "detail" ? ["cancel", "delete"] : ["cancel"];
  }
  return state === "succeeded" ? ["fetch", "delete"] : [];
}

function list(state: string, actionsOverride?: string[]) {
  return [
    {
      stage_run_id: STAGE,
      kind: "model",
      state,
      config_id: "cfg_abc",
      submitted_at: "2026-11-17T00:00:00Z",
      artifact_id: state === "succeeded" ? ARTIFACT : null,
      evidence: false,
      allowed_actions: actionsOverride ?? actions(state),
    },
  ];
}

function detail(state: string, actionsOverride?: string[]) {
  return {
    stage_run_id: STAGE,
    kind: "model",
    state,
    owner: "default",
    config_id: "cfg_abc",
    input: { kind: "data_version", data_version: DATA },
    provenance: {
      data_version: DATA,
      config_hash: CONFIG,
      model_version: "M1.0",
      image_digest: IMAGE,
    },
    artifact:
      state === "succeeded"
        ? {
            artifact_id: ARTIFACT,
            files: [
              {
                name: "events.csv",
                bytes: Buffer.byteLength(EVENTS),
                sha256: EVENTS_SHA,
              },
              {
                name: "report.json",
                bytes: Buffer.byteLength(REPORT),
                sha256: REPORT_SHA,
              },
            ],
          }
        : null,
    submitted_at: "2026-11-17T00:00:00Z",
    error: null,
    attempts: 1,
    evidence: false,
    allowed_actions: actionsOverride ?? actions(state, "detail"),
  };
}

async function shell(route: Route): Promise<boolean> {
  const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
  if (path === "/version") {
    await route.fulfill({
      json: { product: "1.0.0", api: "quantrule.api/v1", image_digest: DIGEST, contracts: [] },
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
      json: [{ profile_id: "default", name: "Default", datasets: 1, runs: 1, simulations: 0 }],
    });
    return true;
  }
  return false;
}

async function mockStage(
  page: Page,
  state: string,
  detailActions?: string[],
): Promise<{ deleted: () => boolean; queries: () => URLSearchParams[] }> {
  let deleted = false;
  let currentState = state;
  const queries: URLSearchParams[] = [];
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const url = new URL(request.url());
    const path = decodeURIComponent(url.pathname).replace("/api/v1", "");
    if (path === "/stages/runs" && request.method() === "GET") {
      queries.push(url.searchParams);
      return route.fulfill({ json: deleted ? [] : list(currentState, detailActions) });
    }
    if (path === "/stages/model/runs" && request.method() === "POST") {
      return route.fulfill({
        status: 202,
        json: { stage_run_id: STAGE, state: "queued", created: true },
      });
    }
    if (path === `/stages/runs/${STAGE}/cancel` && request.method() === "POST") {
      currentState = "cancelled";
      return route.fulfill({ status: 202, json: detail("cancelled") });
    }
    if (path === `/stages/runs/${STAGE}` && request.method() === "DELETE") {
      deleted = true;
      return route.fulfill({ status: 204, body: "" });
    }
    if (path === `/stages/runs/${STAGE}/artifacts/events.csv`) {
      return route.fulfill({
        status: 200,
        headers: { "content-type": "text/csv" },
        body: Buffer.from(EVENTS),
      });
    }
    if (path === `/stages/runs/${STAGE}/artifacts/report.json`) {
      return route.fulfill({
        status: 200,
        headers: { "content-type": "application/json" },
        body: Buffer.from(REPORT),
      });
    }
    if (path === `/stages/runs/${STAGE}` && request.method() === "GET") {
      return route.fulfill({ json: detail(currentState, detailActions) });
    }
    return route.fulfill({ status: 500, json: {} });
  });
  return { deleted: () => deleted, queries: () => queries };
}

async function openWorkbench(page: Page): Promise<void> {
  await page.goto("/");
  await openScreen(page, "Diagnostics");
  await page.getByRole("tab", { name: "Model" }).click();
  await expect(page.getByTestId("stage-submit").locator(".field-label")).toHaveCount(2);
}

test("submits, inspects, downloads, and deletes a model stage", async ({ page }) => {
  const stage = await mockStage(page, "succeeded");
  await openWorkbench(page);
  await expect.poll(() => stage.queries().at(-1)?.get("limit")).toBe("50");

  await expect(page.getByRole("tab", { name: "Data" })).toBeVisible();
  await page.getByLabel("Data version").fill(DATA);
  await expect(page.getByRole("button", { name: "Run model stage" })).toBeDisabled();
  await page.getByLabel("Config id").fill("cfg_abc");
  await expect(page.getByRole("button", { name: "Run model stage" })).toBeEnabled();
  await page.getByRole("button", { name: "Run model stage" }).click();

  const table = page.getByTestId("stage-table");
  await expect(table).toBeVisible();
  await expect(table).toContainText("model");
  await page.getByRole("button", { name: `Open ${STAGE}` }).click();

  await expect(page.getByTestId("stage-detail")).toContainText("M1.0");
  await expect(page.getByTestId("stage-detail")).toContainText("events.csv");
  await page.getByLabel("Event timeframe").fill("5m");
  await page.getByRole("button", { name: "Read events" }).click();
  await expect(page.getByText("2 event(s) at 5m.")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Coverage", exact: true })).toBeVisible();
  await expect(page.getByTestId("stage-detail")).toContainText("1.0000");
  await expect(page.locator('[data-field="coverage.0.coverage_share"]')).toHaveAttribute(
    "data-value",
    "1",
  );
  await expect(page.getByTestId("stage-events-raw")).toBeVisible();

  const pending = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download events.csv" }).click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe("events.csv");
  await expect(page.getByText("events.csv matched the stage record and was saved.")).toBeVisible();

  await page.getByTestId("stage-delete").click();
  await expect(
    page.getByTestId("stage-delete-confirm").getByTestId("command-preview"),
  ).toContainText(`quantrule stage delete ${STAGE}`);
  await page.getByTestId("stage-delete-confirm").getByRole("button", { name: "Delete stage" }).click();
  await expect(page.getByText("No stage runs. Submit a model stage above.")).toBeVisible();
  expect(stage.deleted()).toBe(true);
});

test("a stage detail is addressable, survives reload, and clears its URL on Back", async ({
  page,
}) => {
  await mockStage(page, "succeeded");
  await openWorkbench(page);
  await page.getByRole("button", { name: `Open ${STAGE}` }).click();
  await expect(page.getByTestId("stage-detail")).toContainText("M1.0");
  await expect
    .poll(() => new URL(page.url()).hash.split("?")[0])
    .toBe(`#/workbench/${encodeURIComponent(STAGE)}`);

  await page.reload();
  await expect(page.getByTestId("stage-detail")).toContainText("M1.0");
  await expect(page.getByRole("tab", { name: "Model" })).toHaveAttribute(
    "aria-selected",
    "true",
  );

  await page.getByRole("button", { name: "Back to stages" }).click();
  await expect(page.getByTestId("stage-detail")).toHaveCount(0);
  await expect
    .poll(() => new URL(page.url()).hash)
    .toBe("#/workbench?tab=model");

  await page.getByLabel("Open stage by id").fill(STAGE);
  await page.getByRole("button", { name: "Open stage" }).click();
  await expect(page.getByTestId("stage-detail")).toContainText("M1.0");
  await expect
    .poll(() => new URL(page.url()).hash.split("?")[0])
    .toBe(`#/workbench/${encodeURIComponent(STAGE)}`);

  await page.goBack();
  await expect(page.getByTestId("stage-detail")).toHaveCount(0);
  await expect
    .poll(() => new URL(page.url()).hash)
    .toBe("#/workbench?tab=model");
});

test("cancels a running stage", async ({ page }) => {
  await mockStage(page, "running");
  await openWorkbench(page);
  await page.getByRole("button", { name: `Open ${STAGE}` }).click();
  await page.getByTestId("stage-cancel").click();
  await expect(
    page.getByTestId("stage-cancel-confirm").getByTestId("command-preview"),
  ).toContainText(`quantrule stage cancel ${STAGE}`);
  await page.getByTestId("stage-cancel-confirm").getByRole("button", { name: "Stop stage" }).click();
  await expect(page.getByTestId("stage-detail")).toContainText("cancelled");
});

test("filters the stage list with the generated stage.list options", async ({ page }) => {
  const stage = await mockStage(page, "succeeded");
  await openWorkbench(page);
  await expect.poll(() => stage.queries().at(-1)?.get("limit")).toBe("50");
  await expect.poll(() => stage.queries().at(-1)?.get("kind")).toBe("model");

  await page.getByLabel("Stage status").selectOption("failed");
  await expect.poll(() => stage.queries().at(-1)?.get("status")).toBe("failed");

  await page.getByLabel("Stage limit").fill("20");
  await page.getByLabel("Stage limit").press("Tab");
  await expect.poll(() => stage.queries().at(-1)?.get("limit")).toBe("20");
});

test("withholds the fetch control when allowed_actions does not name it", async ({ page }) => {
  await mockStage(page, "succeeded", ["delete"]);
  await openWorkbench(page);
  await page.getByRole("button", { name: `Open ${STAGE}` }).click();

  const detail = page.getByTestId("stage-detail");
  await expect(detail).toBeVisible();
  await expect(page.getByTestId("stage-delete").getByRole("button")).toBeEnabled();
  await expect(page.getByTestId("stage-cancel")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Download events.csv" })).toHaveCount(0);
});

const STAGE_A = "sha256:" + "a".repeat(64);
const STAGE_B = "sha256:" + "b".repeat(64);
const EVENTS_A = "timeframe_secs,event_index,event_code\n300,0,1\n300,1,2\n";
const EVENTS_B = "timeframe_secs,event_index,event_code\n300,0,9\n";

function eventDetail(stageRunId: string, events: string) {
  return {
    stage_run_id: stageRunId,
    kind: "model",
    state: "succeeded",
    owner: "default",
    config_id: "cfg_abc",
    input: { kind: "data_version", data_version: DATA },
    provenance: {
      data_version: DATA,
      config_hash: CONFIG,
      model_version: "M1.0",
      image_digest: IMAGE,
    },
    artifact: {
      artifact_id: ARTIFACT,
      files: [
        {
          name: "events.csv",
          bytes: Buffer.byteLength(events),
          sha256: "sha256:" + createHash("sha256").update(events).digest("hex"),
        },
      ],
    },
    submitted_at: "2026-11-17T00:00:00Z",
    error: null,
    attempts: 1,
    evidence: false,
    allowed_actions: ["delete"],
  };
}

async function mockTwoStageEvents(
  page: Page,
): Promise<{ release: () => void; eventsRequests: () => number }> {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  let requests = 0;
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const path = decodeURIComponent(new URL(request.url()).pathname).replace("/api/v1", "");
    if (path === "/stages/runs" && request.method() === "GET") {
      return route.fulfill({
        json: [
          {
            stage_run_id: STAGE_A,
            kind: "model",
            state: "succeeded",
            config_id: "cfg_abc",
            submitted_at: "2026-11-17T00:00:00Z",
            artifact_id: ARTIFACT,
            evidence: false,
            allowed_actions: ["delete"],
          },
          {
            stage_run_id: STAGE_B,
            kind: "model",
            state: "succeeded",
            config_id: "cfg_abc",
            submitted_at: "2026-11-17T00:00:01Z",
            artifact_id: ARTIFACT,
            evidence: false,
            allowed_actions: ["delete"],
          },
        ],
      });
    }
    if (path === `/stages/runs/${STAGE_A}` && request.method() === "GET") {
      return route.fulfill({ json: eventDetail(STAGE_A, EVENTS_A) });
    }
    if (path === `/stages/runs/${STAGE_B}` && request.method() === "GET") {
      return route.fulfill({ json: eventDetail(STAGE_B, EVENTS_B) });
    }
    if (path === `/stages/runs/${STAGE_A}/artifacts/events.csv`) {
      requests += 1;
      await gate;
      return route.fulfill({ status: 200, body: Buffer.from(EVENTS_A) });
    }
    if (path === `/stages/runs/${STAGE_B}/artifacts/events.csv`) {
      return route.fulfill({ status: 200, body: Buffer.from(EVENTS_B) });
    }
    return route.fulfill({ status: 404, json: {} });
  });
  return { release: () => release(), eventsRequests: () => requests };
}

test("a late event read for the previous stage is dropped", async ({ page }) => {
  const server = await mockTwoStageEvents(page);
  await openWorkbench(page);
  await page.getByRole("button", { name: `Open ${STAGE_A}` }).click();
  await expect(page.getByTestId("stage-detail")).toContainText("aaaaaaaa");

  await page.getByRole("button", { name: "Read events" }).click();
  await expect.poll(() => server.eventsRequests()).toBe(1);

  await page.getByRole("button", { name: "Back to stages" }).click();
  await page.getByRole("button", { name: `Open ${STAGE_B}` }).click();
  await expect(page.getByTestId("stage-detail")).toContainText("bbbbbbbb");

  server.release();
  await page.waitForTimeout(100);

  await expect(page.getByTestId("stage-detail")).not.toContainText("2 event(s) at 5m.");
  await expect(page.locator('[data-field="event_code"]')).toHaveCount(0);

  await page.getByRole("button", { name: "Read events" }).click();
  await expect(page.getByText("1 event(s) at 5m.")).toBeVisible();
  await expect(page.locator('[data-field="event_code"]')).toHaveText(["9"]);
});
