import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Page, Route } from "@playwright/test";
import { createHash } from "node:crypto";

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const CONFIG = "sha256:" + "d".repeat(64);
const IMAGE = "sha256:" + "e".repeat(64);
const MODEL = "sha256:" + "9".repeat(64);
const STAGE = "sha256:" + "8".repeat(64);
const MODEL_STAGE = "sha256:" + "6".repeat(64);
const MODEL_SHORT = "sha256:66666666";
const STAGE_SHORT = "sha256:88888888";
const DECISIONS =
  '{"schema":"quantrule.strategy-decision/v1","timeframe_secs":60,"bar_index":0,' +
  '"decision":"enter","side":"long","reason":"entry","position_before":"flat",' +
  '"position_after":"long","atr14":1.5}\n' +
  '{"schema":"quantrule.strategy-decision/v1","timeframe_secs":60,"bar_index":1,' +
  '"decision":"hold","side":null,"reason":null,"position_before":"long",' +
  '"position_after":"long","atr14":1.5}\n';
const DECISIONS_SHA = "sha256:" + createHash("sha256").update(DECISIONS).digest("hex");
const SUMMARY = "QuantRule strategy run\n";
const PROVENANCE =
  '{"schema":"quantrule.stage-provenance/v1","stage":"strategy","artifact":"decisions"}\n';

function detail(state: string) {
  return {
    stage_run_id: STAGE,
    kind: "strategy",
    state,
    owner: "default",
    config_id: "cfg_abc",
    input: { kind: "model_artifact", model_artifact_id: MODEL },
    provenance: {
      data_version: DATA,
      config_hash: CONFIG,
      model_version: "M1.0",
      image_digest: IMAGE,
    },
    artifact:
      state === "succeeded"
        ? {
            artifact_id: DIGEST,
            files: [
              {
                name: "decisions.ndjson",
                bytes: Buffer.byteLength(DECISIONS),
                sha256: DECISIONS_SHA,
              },
              {
                name: "provenance.json",
                bytes: Buffer.byteLength(PROVENANCE),
                sha256: "sha256:" + createHash("sha256").update(PROVENANCE).digest("hex"),
              },
              {
                name: "summary.txt",
                bytes: Buffer.byteLength(SUMMARY),
                sha256: "sha256:" + createHash("sha256").update(SUMMARY).digest("hex"),
              },
            ],
          }
        : null,
    submitted_at: "2026-11-17T00:00:01Z",
    error: null,
    attempts: 1,
    evidence: false,
    allowed_actions: ["fetch", "delete"],
  };
}

function modelDetail() {
  return {
    stage_run_id: MODEL_STAGE,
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
    artifact: null,
    submitted_at: "2026-11-17T00:00:00Z",
    error: null,
    attempts: 1,
    evidence: false,
    allowed_actions: ["delete"],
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
      json: [{ profile_id: "default", name: "Default", datasets: 1, runs: 0, simulations: 0 }],
    });
    return true;
  }
  return false;
}

async function mockStrategy(page: Page): Promise<void> {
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
            stage_run_id: MODEL_STAGE,
            kind: "model",
            state: "succeeded",
            config_id: "cfg_abc",
            submitted_at: "2026-11-17T00:00:00Z",
            artifact_id: null,
            evidence: false,
            allowed_actions: ["delete"],
          },
          {
            stage_run_id: STAGE,
            kind: "strategy",
            state: "succeeded",
            config_id: "cfg_abc",
            submitted_at: "2026-11-17T00:00:01Z",
            artifact_id: DIGEST,
            evidence: false,
            allowed_actions: ["fetch", "delete"],
          },
        ],
      });
    }
    if (path === "/stages/strategy/runs" && request.method() === "POST") {
      return route.fulfill({
        status: 202,
        json: { stage_run_id: STAGE, state: "queued", created: true },
      });
    }
    if (path === `/stages/runs/${MODEL_STAGE}` && request.method() === "GET") {
      return route.fulfill({ json: modelDetail() });
    }
    if (path === `/stages/runs/${STAGE}` && request.method() === "GET") {
      return route.fulfill({ json: detail("succeeded") });
    }
    if (path === `/stages/runs/${STAGE}/artifacts/decisions.ndjson`) {
      return route.fulfill({
        status: 200,
        headers: { "content-type": "application/x-ndjson" },
        body: Buffer.from(DECISIONS),
      });
    }
    return route.fulfill({ status: 404, json: {} });
  });
}

test("submits, explains, downloads, and shows the no-P&L boundary", async ({ page }) => {
  await mockStrategy(page);
  await page.goto("/");
  await openScreen(page, "Diagnostics");
  await page.getByRole("tab", { name: "Strategy" }).click();

  await expect(
    page.getByText(/standalone strategy simulates its own position/),
  ).toBeVisible();
  await expect(page.getByText(/consumes a frozen model artifact/)).toBeVisible();
  await expect(page.getByText(/replays a frozen decisions artifact for inspection/)).toHaveCount(0);
  await page.getByLabel("Model artifact id").fill(MODEL);
  await page.getByLabel("Config id").fill("cfg_abc");
  await page.getByRole("button", { name: "Run strategy stage" }).click();

  await expect(page.getByTestId("strategy-table")).toBeVisible();
  await page.getByRole("button", { name: `Open ${STAGE}` }).click();
  await expect(page.getByTestId("strategy-detail")).toContainText("No P&L");
  const duplicateIds = await page.evaluate(() => {
    const ids = [...document.querySelectorAll("[id]")].map((element) => element.id);
    return ids.filter((id, index) => ids.indexOf(id) !== index);
  });
  expect(duplicateIds).toEqual([]);
  await expect(page.getByTestId("strategy-decisions")).toContainText("enter");
  await expect(page.getByTestId("strategy-decisions")).toContainText("hold");
  await expect(
    page.getByTestId("strategy-decisions").locator('[data-field="decision"]').first(),
  ).toHaveText("enter");
  await page.getByLabel("Decision bar").fill("1");
  await page.getByTestId("strategy-explain").click();
  await expect(page.getByTestId("strategy-detail")).toContainText("hold");
  await expect(page.getByTestId("strategy-detail")).toContainText("long");
  await expect(page.getByTestId("strategy-explain-raw")).toBeVisible();

  const pending = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download decisions.ndjson" }).click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe("decisions.ndjson");
  await expect(page.getByText("decisions.ndjson matched the stage record and was saved.")).toBeVisible();
});

test("a model stage does not leak into the strategy tab", async ({ page }) => {
  await mockStrategy(page);
  await page.goto("/");
  await openScreen(page, "Diagnostics");
  await page.getByRole("tab", { name: "Model" }).click();

  await expect(page.getByTestId("stage-table")).toBeVisible();
  await expect(page.getByTestId("stage-table")).not.toContainText(STAGE_SHORT);
  await page.getByRole("button", { name: `Open ${MODEL_STAGE}` }).click();
  await expect(page.getByTestId("stage-detail")).toContainText(MODEL_SHORT);

  await page.getByRole("tab", { name: "Strategy" }).click();
  await expect(page.getByTestId("strategy-detail")).toHaveCount(0);
  await expect(page.getByTestId("strategy-table")).not.toContainText(MODEL_SHORT);

  await page.getByRole("tab", { name: "Model" }).click();
  await expect(page.getByTestId("stage-detail")).toHaveCount(0);
  await expect(page.getByTestId("stage-table")).toBeVisible();
});

const STAGE_A = "sha256:" + "a".repeat(64);
const STAGE_B = "sha256:" + "b".repeat(64);
const DECISIONS_A =
  '{"schema":"quantrule.strategy-decision/v1","timeframe_secs":60,"bar_index":0,' +
  '"decision":"enter","side":"long","reason":"entry-a","position_before":"flat",' +
  '"position_after":"long","atr14":1.5}\n' +
  '{"schema":"quantrule.strategy-decision/v1","timeframe_secs":60,"bar_index":1,' +
  '"decision":"hold","side":null,"reason":"hold-a","position_before":"long",' +
  '"position_after":"long","atr14":1.5}\n';
const DECISIONS_B =
  '{"schema":"quantrule.strategy-decision/v1","timeframe_secs":60,"bar_index":0,' +
  '"decision":"enter","side":"long","reason":"entry-b","position_before":"flat",' +
  '"position_after":"long","atr14":1.5}\n' +
  '{"schema":"quantrule.strategy-decision/v1","timeframe_secs":60,"bar_index":1,' +
  '"decision":"exit","side":null,"reason":"exit-b","position_before":"long",' +
  '"position_after":"flat","atr14":1.5}\n';

function strategyDetail(stageRunId: string, decisions: string) {
  return {
    stage_run_id: stageRunId,
    kind: "strategy",
    state: "succeeded",
    owner: "default",
    config_id: "cfg_abc",
    input: { kind: "model_artifact", model_artifact_id: MODEL },
    provenance: {
      data_version: DATA,
      config_hash: CONFIG,
      model_version: "M1.0",
      image_digest: IMAGE,
    },
    artifact: {
      artifact_id: DIGEST,
      files: [
        {
          name: "decisions.ndjson",
          bytes: Buffer.byteLength(decisions),
          sha256: "sha256:" + createHash("sha256").update(decisions).digest("hex"),
        },
      ],
    },
    submitted_at: "2026-11-17T00:00:01Z",
    error: null,
    attempts: 1,
    evidence: false,
    allowed_actions: ["fetch", "delete"],
  };
}

async function mockTwoStrategyStages(
  page: Page,
): Promise<{ release: () => void; holdNext: () => void; heldRequests: () => number }> {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  let hold = false;
  let held = 0;
  let aRequests = 0;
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
            kind: "strategy",
            state: "succeeded",
            config_id: "cfg_abc",
            submitted_at: "2026-11-17T00:00:01Z",
            artifact_id: DIGEST,
            evidence: false,
            allowed_actions: ["fetch", "delete"],
          },
          {
            stage_run_id: STAGE_B,
            kind: "strategy",
            state: "succeeded",
            config_id: "cfg_abc",
            submitted_at: "2026-11-17T00:00:02Z",
            artifact_id: DIGEST,
            evidence: false,
            allowed_actions: ["fetch", "delete"],
          },
        ],
      });
    }
    if (path === `/stages/runs/${STAGE_A}` && request.method() === "GET") {
      return route.fulfill({ json: strategyDetail(STAGE_A, DECISIONS_A) });
    }
    if (path === `/stages/runs/${STAGE_B}` && request.method() === "GET") {
      return route.fulfill({ json: strategyDetail(STAGE_B, DECISIONS_B) });
    }
    if (path === `/stages/runs/${STAGE_A}/artifacts/decisions.ndjson`) {
      aRequests += 1;
      if (hold && aRequests > 1) {
        held += 1;
        await gate;
      }
      return route.fulfill({ status: 200, body: Buffer.from(DECISIONS_A) });
    }
    if (path === `/stages/runs/${STAGE_B}/artifacts/decisions.ndjson`) {
      return route.fulfill({ status: 200, body: Buffer.from(DECISIONS_B) });
    }
    return route.fulfill({ status: 404, json: {} });
  });
  return {
    release: () => release(),
    holdNext: () => {
      hold = true;
    },
    heldRequests: () => held,
  };
}

test("a late explanation for the previous stage is dropped", async ({ page }) => {
  const server = await mockTwoStrategyStages(page);
  await page.goto("/");
  await openScreen(page, "Diagnostics");
  await page.getByRole("tab", { name: "Strategy" }).click();

  await page.getByRole("button", { name: `Open ${STAGE_A}` }).click();
  await expect(page.getByTestId("strategy-decisions")).toContainText("hold-a");

  server.holdNext();
  await page.getByLabel("Decision bar").fill("1");
  await page.getByTestId("strategy-explain").click();
  await expect.poll(() => server.heldRequests()).toBe(1);

  await page.getByRole("button", { name: "Back to strategies" }).click();
  await page.getByRole("button", { name: `Open ${STAGE_B}` }).click();
  await expect(page.getByTestId("strategy-decisions")).toContainText("exit-b");

  server.release();
  await page.waitForTimeout(100);

  await expect(page.getByTestId("strategy-explain-raw")).toHaveCount(0);
  await expect(page.getByTestId("strategy-detail")).not.toContainText("hold-a");

  await page.getByTestId("strategy-explain").click();
  await expect(page.getByTestId("strategy-explain-raw")).toBeVisible();
  await expect(page.getByTestId("strategy-explain-raw")).toContainText("exit-b");
});
