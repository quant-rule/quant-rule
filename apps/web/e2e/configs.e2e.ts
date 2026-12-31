import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Route } from "@playwright/test";

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "b".repeat(64);
const RUN = "sha256:" + "c".repeat(64);

const CONFIGS = [
  {
    config_id: "cfg_valid",
    name: "valid/run.json",
    origin: "repository",
    valid: true,
    message: null,
    config_hash: DIGEST,
  },
  {
    config_id: "cfg_invalid",
    name: "invalid/run.json",
    origin: "repository",
    valid: false,
    message: "missing-data.json: a readable file was expected",
    config_hash: null,
  },
];

const CONFIG_DETAIL = {
  summary: CONFIGS[0],
  created_at: "2026-11-14T00:00:00Z",
  run: { schema: "quantrule.run/v4", model_id: "M1.0" },
  data: { data_version: "test:v1", source: { kind: "csv" } },
  model: { schema: "quantrule.model/v4" },
  execution: { fee_rate: 0.0 },
  portfolio: { initial_cash: 10000 },
  strategy: null,
  references: [],
};

const DATASET = {
  data_version: DATA,
  name: "btc.csv",
  candles: 10,
  first_bar: 1_704_067_200,
  last_bar: 1_704_067_740,
  bytes: 320,
};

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

test("a valid config submits the chosen dataset and opens the run list", async ({ page }) => {
  let submitted: {
    data_version?: string;
    config_id?: string;
    model_artifact_id?: string;
  } | null = null;

  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const path = new URL(request.url()).pathname.replace("/api/v1", "");
    if (path === "/catalog/configs") {
      return route.fulfill({ json: CONFIGS });
    }
    if (path === "/catalog/configs/cfg_valid") {
      return route.fulfill({ json: CONFIG_DETAIL });
    }
    if (path === "/catalog/datasets") {
      return route.fulfill({ json: [DATASET] });
    }
    if (path === "/runs" && request.method() === "POST") {
      submitted = request.postDataJSON() as {
        data_version?: string;
        config_id?: string;
        model_artifact_id?: string;
      };
      return route.fulfill({
        status: 202,
        json: { run_id: RUN, status: "queued", created: true },
      });
    }
    if (path === "/runs" && request.method() === "GET") {
      return route.fulfill({ json: [] });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await page.goto("/");
  await openScreen(page, "Configs");

  await expect(page.getByRole("cell", { name: "valid/run.json", exact: true })).toBeVisible();
  await expect(page.getByRole("cell", { name: "invalid/run.json", exact: true })).toBeVisible();
  await expect(page.getByText(/missing-data\.json/)).toBeVisible();
  await expect(page.getByLabel("Dataset")).toHaveValue(DATA);
  await expect(
    page.getByTestId("config-submit").getByTestId("command-preview"),
  ).toContainText("quantrule run submit");
  await expect(
    page.getByRole("button", { name: "Submit invalid/run.json" }),
  ).toBeDisabled();

  await page.getByRole("button", { name: "Submit valid/run.json" }).click();
  await expect(page.getByText(/Run queued/)).toBeVisible();
  expect(submitted).toEqual({ data_version: DATA, config_id: "cfg_valid" });

  await page.getByLabel("Frozen model artifact").fill(DIGEST);
  await expect(page.getByLabel("Frozen model artifact")).toHaveAttribute(
    "data-field",
    "model-artifact",
  );
  await expect(page.getByLabel("Frozen model artifact")).toHaveAttribute(
    "data-value",
    JSON.stringify(DIGEST),
  );
  await page.getByRole("button", { name: "Submit valid/run.json" }).click();
  await expect
    .poll(() => submitted)
    .toEqual({
      data_version: DATA,
      config_id: "cfg_valid",
      model_artifact_id: DIGEST,
    });

  await page.getByRole("button", { name: "View runs" }).click();
  await expect(page.getByRole("heading", { name: "Backtests", level: 1 })).toBeVisible();
  await expect(page.getByText("No runs. Submit one from Configs.")).toBeVisible();
});

test("a config row opens its catalog record", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const path = new URL(request.url()).pathname.replace("/api/v1", "");
    if (path === "/catalog/configs") {
      return route.fulfill({ json: CONFIGS });
    }
    if (path === "/catalog/configs/cfg_valid") {
      return route.fulfill({ json: CONFIG_DETAIL });
    }
    if (path === "/catalog/datasets") {
      return route.fulfill({ json: [DATASET] });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await page.goto("/");
  await openScreen(page, "Configs");

  const row = page.getByTestId("config-table").locator('[data-field="config_id"]').first();
  await expect(row).toHaveAttribute("data-value", JSON.stringify("cfg_valid"));

  await page.getByTestId("config-table").getByRole("button", { name: "Details" }).first().click();
  const detail = page.getByTestId("config-detail");
  await expect(detail).toContainText("cfg_valid");
  await expect(detail).toContainText(DIGEST);
  await expect(detail.locator('[data-field="valid"]')).toHaveAttribute(
    "data-value",
    "true",
  );
  await expect(detail.locator('[data-field="config_hash"]')).toHaveAttribute(
    "data-value",
    JSON.stringify(DIGEST),
  );
  await expect(detail.getByText("Raw config record")).toBeVisible();
  await expect.poll(() => new URL(page.url()).hash).toBe("#/configs/cfg_valid");

  await page.reload();
  await expect(page.getByTestId("config-detail")).toContainText("cfg_valid");

  await page.getByTestId("config-inspect-open").first().click();
  const sections = page.getByTestId("config-inspect");
  await expect(sections).toBeVisible();
  await expect(sections.locator('[data-field="sections.run"]')).toContainText("quantrule.run/v4");
  await expect(sections).toContainText("server filesystem paths are redacted");

  await sections.getByRole("button", { name: "Close" }).click();
  await expect(page.getByTestId("config-detail")).toHaveCount(0);
  await expect(page.getByTestId("config-inspect")).toHaveCount(0);
  await expect.poll(() => new URL(page.url()).hash).toBe("#/configs");
  await page.reload();
  await expect(page.getByTestId("config-detail")).toHaveCount(0);
  await expect(page.getByTestId("config-inspect")).toHaveCount(0);
});

test("without a dataset every submit is disabled", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
    if (path === "/catalog/configs") {
      return route.fulfill({ json: CONFIGS });
    }
    if (path === "/catalog/configs/cfg_valid") {
      return route.fulfill({ json: CONFIG_DETAIL });
    }
    if (path === "/catalog/datasets") {
      return route.fulfill({ json: [] });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await page.goto("/");
  await openScreen(page, "Configs");

  await expect(page.getByText("Upload a dataset before submitting.")).toBeVisible();
  await expect(
    page.getByRole("button", { name: "Submit valid/run.json" }),
  ).toBeDisabled();
});


test("uploads a config bundle as a relative file map", async ({ page }) => {
  let posted: { name?: string; files?: Record<string, string> } | null = null;
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) return;
    const request = route.request();
    const path = new URL(request.url()).pathname.replace("/api/v1", "");
    if (path === "/catalog/configs" && request.method() === "GET") {
      return route.fulfill({ json: CONFIGS });
    }
    if (path === "/catalog/configs" && request.method() === "POST") {
      posted = request.postDataJSON() as { name?: string; files?: Record<string, string> };
      return route.fulfill({ json: CONFIGS[0] });
    }
    if (path === "/catalog/datasets") {
      return route.fulfill({ json: [DATASET] });
    }
    return route.fulfill({ status: 500, json: {} });
  });
  await page.goto("/");
  await openScreen(page, "Configs");
  await page.getByLabel("Config name").fill("my-config");
  await page.getByLabel("Config bundle files").setInputFiles([
    { name: "run.json", mimeType: "application/json", buffer: Buffer.from("{\"schema\":\"quantrule.run/v4\"}") },
    { name: "model.json", mimeType: "application/json", buffer: Buffer.from("{\"schema\":\"quantrule.model/v4\"}") },
  ]);
  await expect(
    page.getByTestId("config-upload").getByTestId("command-preview"),
  ).toContainText("quantrule config upload <directory> --name my-config");
  await page.getByTestId("config-upload").getByRole("button", { name: "Upload" }).click();
  await expect.poll(() => posted?.name).toBe("my-config");
  expect(posted?.files?.["run.json"]).toContain("quantrule.run/v4");
});
