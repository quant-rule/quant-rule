import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import { createHash } from "node:crypto";
import { installFixture } from "./fixtures";

const PACK_BODY =
  "{\"kind\":\"strategy\",\"name\":\"parity-pack\",\"owner\":\"operator\",\"payload\":{},\"schema\":\"quantrule.pack/v1\",\"version\":\"1.0.0\"}\n";
const SIGNAL_BODY = "{\"schema\":\"quantrule.signal-artifact/v1\",\"rows\":[]}\n";
const PACK = "sha256:" + createHash("sha256").update(PACK_BODY).digest("hex");
const SIGNAL = "sha256:" + createHash("sha256").update(SIGNAL_BODY).digest("hex");
const MODEL = "sha256:" + "9".repeat(64);
const DATA = "sha256:" + "d".repeat(64);

type PackState = "draft" | "validated" | "frozen" | "retired";

function actions(state: PackState): string[] {
  switch (state) {
    case "draft":
      return ["validate", "fetch"];
    case "validated":
      return ["freeze", "fetch"];
    case "frozen":
      return ["retire", "fetch"];
    case "retired":
      return ["fetch"];
  }
}

function summary(state: PackState) {
  return {
    pack_id: PACK,
    kind: "strategy",
    name: "parity-pack",
    version: "1.0.0",
    owner: "operator",
    state,
    bytes: Buffer.byteLength(PACK_BODY),
    created_at: "2026-11-22T00:00:00Z",
    allowed_actions: actions(state),
  };
}

function record(state: PackState) {
  const { allowed_actions, ...pack } = summary(state);
  return {
    summary: pack,
    object_key: "packs/" + PACK.slice(7),
    sha256: PACK,
    validations: [],
    events: [],
    allowed_actions,
  };
}

function signalRecord() {
  return {
    summary: {
      artifact_id: SIGNAL,
      kind: "signal",
      bytes: Buffer.byteLength(SIGNAL_BODY),
      created_at: "2026-11-22T00:04:00Z",
    },
    object_key: "artifacts/" + SIGNAL.slice(7),
    sha256: SIGNAL,
  };
}

test("a pack moves through validate, freeze, retire and downloads", async ({ page }) => {
  let state: PackState = "draft";
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/catalog/packs" && route.request().method() === "GET") {
        await route.fulfill({ json: [summary(state)] });
        return true;
      }
      if (path === `/catalog/packs/${PACK}`) {
        await route.fulfill({ json: record(state) });
        return true;
      }
      if (path === `/catalog/packs/${PACK}/validate`) {
        state = "validated";
        await route.fulfill({ json: record(state) });
        return true;
      }
      if (path === `/catalog/packs/${PACK}/freeze`) {
        state = "frozen";
        await route.fulfill({ json: record(state) });
        return true;
      }
      if (path === `/catalog/packs/${PACK}/retire`) {
        state = "retired";
        await route.fulfill({ json: record(state) });
        return true;
      }
      if (path === `/catalog/packs/${PACK}/bytes`) {
        await route.fulfill({
          status: 200,
          headers: { "content-type": "application/json" },
          body: Buffer.from(PACK_BODY),
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Packs");
  await expect(page.getByTestId("packs-table")).toContainText("parity-pack");
  await page.getByRole("button", { name: `Open pack ${PACK}` }).click();
  await expect(page.getByTestId("pack-detail")).toContainText("State");
  await expect(page.getByTestId("pack-detail")).toContainText("draft");
  await expect
    .poll(() => new URL(page.url()).hash)
    .toBe(`#/packs/${encodeURIComponent(PACK)}`);

  await page.getByTestId("pack-detail").getByRole("button", { name: "Close" }).click();
  await expect(page.getByTestId("pack-detail")).toHaveCount(0);
  await expect.poll(() => new URL(page.url()).hash).toBe("#/packs");

  await page.getByRole("button", { name: `Open pack ${PACK}` }).click();
  await expect(page.getByTestId("pack-detail")).toContainText("draft");
  await page.reload();
  await expect(page.getByTestId("pack-detail")).toContainText("draft");

  await page.getByTestId("pack-validate").click();
  await expect(page.getByTestId("pack-detail")).toContainText("validated");
  await expect(page.getByTestId("pack-freeze").getByRole("button")).toBeEnabled();
  await page.getByTestId("pack-freeze").click();
  await expect(
    page.getByTestId("pack-lifecycle-confirm").getByTestId("command-preview"),
  ).toContainText(`quantrule pack freeze ${PACK}`);
  await page.getByTestId("pack-lifecycle-confirm").getByRole("button", { name: "Freeze pack" }).click();
  await expect(page.getByTestId("pack-detail")).toContainText("frozen");
  await expect(page.getByTestId("pack-retire").getByRole("button")).toBeEnabled();
  await page.getByTestId("pack-retire").click();
  await expect(
    page.getByTestId("pack-lifecycle-confirm").getByTestId("command-preview"),
  ).toContainText(`quantrule pack retire ${PACK}`);
  await page.getByTestId("pack-lifecycle-confirm").getByRole("button", { name: "Retire pack" }).click();
  await expect(page.getByTestId("pack-detail")).toContainText("retired");
  for (const action of ["pack-validate", "pack-freeze", "pack-retire"]) {
    await expect(page.getByTestId(action).getByRole("button")).toBeDisabled();
  }
  await expect(page.getByTestId("pack-fetch").getByRole("button")).toBeEnabled();

  const pending = page.waitForEvent("download");
  await page.getByTestId("pack-fetch").click();
  expect(await pending).not.toBeNull();
  await expect(page.getByText(/matched the record and was saved/)).toBeVisible();
});

test("a pack is registered from a local file", async ({ page }) => {
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/catalog/packs" && route.request().method() === "GET") {
        await route.fulfill({ json: [summary("draft")] });
        return true;
      }
      if (path === "/catalog/packs" && route.request().method() === "POST") {
        await route.fulfill({ status: 201, json: record("draft") });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Packs");
  await page.getByTestId("pack-create").setInputFiles({
    name: "parity-pack.json",
    mimeType: "application/json",
    buffer: Buffer.from(PACK_BODY),
  });
  await page.getByTestId("pack-register").click();
  await page.getByTestId("pack-register-confirm").getByRole("button", { name: "Register pack" }).click();
  await expect(page.getByTestId("pack-created")).toBeVisible();
  await expect(page.getByTestId("pack-detail")).toContainText("parity-pack");
});

test("signal create computes alpha and the download is the document", async ({ page }) => {
  let signals: ReturnType<typeof signalRecord>[] = [];
  const signalQueries: URLSearchParams[] = [];
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/catalog/packs") {
        await route.fulfill({ json: [summary("frozen")] });
        return true;
      }
      if (path === "/signals" && route.request().method() === "GET") {
        signalQueries.push(new URL(route.request().url()).searchParams);
        await route.fulfill({ json: signals });
        return true;
      }
      if (path === "/signals" && route.request().method() === "POST") {
        const artifact = signalRecord();
        signals = [artifact];
        await route.fulfill({
          status: 201,
          json: {
            schema: "quantrule.signal-response/v1",
            artifact,
            created: true,
          },
        });
        return true;
      }
      if (path === `/signals/${SIGNAL}`) {
        await route.fulfill({ json: signalRecord() });
        return true;
      }
      if (path === `/signals/${SIGNAL}/bytes`) {
        await route.fulfill({
          status: 200,
          headers: { "content-type": "application/octet-stream" },
          body: Buffer.from(SIGNAL_BODY),
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Packs");
  await page.getByRole("tab", { name: "Signals" }).click();
  await expect.poll(() => signalQueries.at(-1)?.get("limit")).toBe("50");
  await page.getByTestId("signal-limit").fill("20");
  await page.getByTestId("signal-limit").press("Tab");
  await expect.poll(() => signalQueries.at(-1)?.get("limit")).toBe("20");
  await page.getByLabel("Model artifact id").fill(MODEL);
  await page.getByLabel("Data version").fill(DATA);
  await page.getByLabel("Config id").fill("cfg_abc");
  await page.getByLabel("Strategy pack").selectOption(PACK);
  await page.getByTestId("signal-create").click();
  await expect(page.getByTestId("signal-created")).toBeVisible();
  await expect(page.getByTestId("signal-table")).toContainText("signal");
  await page.getByRole("button", { name: `Open signal ${SIGNAL}` }).click();
  await expect(page.getByTestId("signal-detail")).toContainText("computed alpha");
  await expect(page.locator('[data-field="summary.artifact_id"]')).toHaveText(SIGNAL);
  await expect(page.getByTestId("signal-raw")).toBeVisible();

  const pending = page.waitForEvent("download");
  await page.getByTestId("signal-fetch").click();
  expect(await pending).not.toBeNull();
  await expect(page.getByText(/matched the record and was saved/)).toBeVisible();
});

test("a v2 deployment disables signal create with the same message", async ({ page }) => {
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/catalog/packs") {
        await route.fulfill({ json: [summary("frozen")] });
        return true;
      }
      if (path === "/signals" && route.request().method() === "GET") {
        await route.fulfill({ json: [] });
        return true;
      }
      if (path === "/signals" && route.request().method() === "POST") {
        await route.fulfill({
          status: 503,
          json: {
            v: "quantrule.api/v1",
            error: {
              code: "service.unavailable",
              message: "the strategy service is not configured",
            },
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Packs");
  await page.getByRole("tab", { name: "Signals" }).click();
  await page.getByLabel("Model artifact id").fill(MODEL);
  await page.getByLabel("Data version").fill(DATA);
  await page.getByLabel("Config id").fill("cfg_abc");
  await page.getByLabel("Strategy pack").selectOption(PACK);
  await page.getByTestId("signal-create").click();
  await expect(page.getByRole("status")).toContainText(
    "does not run the strategy service",
  );
  await expect(page.getByTestId("signal-create")).toBeDisabled();
});

test("a transient strategy-service outage recovers without reload", async ({ page }) => {
  let attempts = 0;
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/catalog/packs") {
        await route.fulfill({ json: [summary("frozen")] });
        return true;
      }
      if (path === "/signals" && route.request().method() === "GET") {
        await route.fulfill({ json: [] });
        return true;
      }
      if (path === "/signals" && route.request().method() === "POST") {
        attempts += 1;
        if (attempts === 1) {
          await route.fulfill({
            status: 503,
            json: {
              v: "quantrule.api/v1",
              error: { code: "service.unavailable", message: "temporarily unavailable" },
            },
          });
          return true;
        }
        const artifact = signalRecord();
        await route.fulfill({
          status: 201,
          json: {
            schema: "quantrule.signal-response/v1",
            artifact,
            created: true,
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Packs");
  await page.getByRole("tab", { name: "Signals" }).click();
  await page.getByLabel("Model artifact id").fill(MODEL);
  await page.getByLabel("Data version").fill(DATA);
  await page.getByLabel("Config id").fill("cfg_abc");
  await page.getByLabel("Strategy pack").selectOption(PACK);
  await page.getByTestId("signal-create").click();
  await expect(page.getByTestId("signal-create")).toBeDisabled();
  await page.getByTestId("signal-retry").click();
  await expect(page.getByTestId("signal-create")).toBeEnabled();
  await page.getByTestId("signal-create").click();
  await expect(page.getByTestId("signal-created")).toBeVisible();
});

test("a pack route change opens the second pack", async ({ page }) => {
  const ALPHA = "sha256:" + "a".repeat(64);
  const BETA = "sha256:" + "b".repeat(64);
  const pack = (id: string, name: string) => ({
    ...summary("draft"),
    pack_id: id,
    name,
  });
  const detail = (id: string, name: string) => ({
    summary: pack(id, name),
    object_key: `packs/${name}`,
    sha256: id,
    validations: [],
    events: [],
    allowed_actions: [],
  });
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/catalog/packs" && route.request().method() === "GET") {
        await route.fulfill({ json: [pack(ALPHA, "alpha-pack"), pack(BETA, "beta-pack")] });
        return true;
      }
      if (path === `/catalog/packs/${ALPHA}`) {
        await route.fulfill({ json: detail(ALPHA, "alpha-pack") });
        return true;
      }
      if (path === `/catalog/packs/${BETA}`) {
        await route.fulfill({ json: detail(BETA, "beta-pack") });
        return true;
      }
      return false;
    },
  });

  await page.goto(`/#/packs/${encodeURIComponent(ALPHA)}`);
  await expect(page.getByTestId("pack-detail")).toContainText("alpha-pack");

  await page.evaluate((id) => {
    window.location.hash = `#/packs/${encodeURIComponent(id)}`;
  }, BETA);
  await expect(page.getByTestId("pack-detail")).toContainText("beta-pack");
  await expect(page.getByTestId("pack-detail")).not.toContainText("alpha-pack");
});
