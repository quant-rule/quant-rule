import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Route } from "@playwright/test";

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "b".repeat(64);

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
      json: [{ profile_id: "default", name: "Default", datasets: 0, runs: 0, simulations: 0 }],
    });
    return true;
  }
  return false;
}

test("a tolerant upload shows the skipped rows", async ({ page }) => {
  let tolerant = false;
  let uploadedName = "";

  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const url = new URL(request.url());
    const path = url.pathname.replace("/api/v1", "");
    if (path === "/catalog/datasets" && request.method() === "GET") {
      return route.fulfill({ json: [] });
    }
    if (path === "/catalog/datasets/tolerant" && request.method() === "POST") {
      tolerant = true;
      uploadedName = url.searchParams.get("name") ?? "";
      return route.fulfill({
        status: 201,
        json: {
          summary: {
            data_version: DATA,
            name: "candles.csv",
            candles: 4,
            first_bar: 1_704_067_200,
            last_bar: 1_704_067_200,
            bytes: 128,
          },
          object_key: "datasets/bbb",
          sha256: DATA,
          quality: {
            rows_read: 8,
            accepted: 4,
            rejected: 4,
            duplicates: 1,
            out_of_order: 1,
            invalid: 2,
            skipped: [
              { line: 4, reason: "duplicate" },
              { line: 5, reason: "misaligned" },
              { line: 6, reason: "out_of_order" },
              { line: 7, reason: "invalid" },
            ],
          },
          created_at: "2026-11-13T00:00:00Z",
        },
      });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await page.goto("/");
  await openScreen(page, "Datasets");
  await expect(page.getByText("No datasets. Upload a CSV.")).toBeVisible();

  await page.getByLabel("CSV file").setInputFiles({
    name: "candles.csv",
    mimeType: "text/csv",
    buffer: Buffer.from("date,open,high,low,close,volume\n"),
  });
  await page.getByLabel("Dataset name").fill("btc-1m");
  await page.getByLabel("Skip bad rows").check();

  await expect(page.getByLabel("CSV file")).toHaveAttribute("data-field", "csv-path");
  await expect(page.getByLabel("CSV file")).toHaveAttribute(
    "data-value",
    JSON.stringify("candles.csv"),
  );
  await expect(page.getByLabel("Dataset name")).toHaveAttribute("data-field", "name");
  await expect(page.getByLabel("Dataset name")).toHaveAttribute(
    "data-value",
    JSON.stringify("btc-1m"),
  );
  await expect(page.getByLabel("Skip bad rows")).toHaveAttribute(
    "data-value",
    "true",
  );

  await page.getByRole("button", { name: "Upload" }).click();

  await expect(page.getByText(/4 of 8 rows skipped/)).toBeVisible();
  await expect(page.getByText(/line 4/)).toBeVisible();
  expect(tolerant).toBe(true);
  expect(uploadedName).toBe("btc-1m");
});

test("a dataset row opens its stored record", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const path = decodeURIComponent(new URL(request.url()).pathname).replace("/api/v1", "");
    if (path === "/catalog/datasets" && request.method() === "GET") {
      return route.fulfill({
        json: [
          {
            data_version: DATA,
            name: "candles.csv",
            candles: 4,
            first_bar: 1_704_067_200,
            last_bar: 1_704_067_200,
            bytes: 128,
          },
        ],
      });
    }
    if (path === `/catalog/datasets/${DATA}` && request.method() === "GET") {
      return route.fulfill({
        json: {
          summary: {
            data_version: DATA,
            name: "candles.csv",
            candles: 4,
            first_bar: 1_704_067_200,
            last_bar: 1_704_067_200,
            bytes: 128,
          },
          object_key: "datasets/bbb",
          sha256: DATA,
          quality: null,
          created_at: "2026-11-13T00:00:00Z",
        },
      });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await page.goto("/");
  await openScreen(page, "Datasets");

  const row = page.getByTestId("dataset-table").locator('[data-field="data_version"]').first();
  await expect(row).toHaveAttribute("data-value", JSON.stringify(DATA));

  await page.getByTestId("dataset-table").getByRole("button", { name: "Details" }).click();
  const detail = page.getByTestId("dataset-detail");
  await expect(detail).toContainText("datasets/bbb");
  await expect(detail).toContainText("2026-11-13T00:00:00Z");
  await expect(detail.locator('[data-field="summary.name"]')).toHaveAttribute(
    "data-value",
    JSON.stringify("candles.csv"),
  );
  await expect(detail.locator('[data-field="quality"]')).toHaveAttribute(
    "data-value",
    "null",
  );
  await expect(detail.getByText("Raw dataset record")).toBeVisible();
  await expect
    .poll(() => new URL(page.url()).hash)
    .toBe(`#/datasets/${encodeURIComponent(DATA)}`);

  await page.reload();
  await expect(page.getByTestId("dataset-detail")).toContainText("datasets/bbb");

  await page.getByRole("button", { name: "Close dialog" }).click();
  await expect(page.getByTestId("dataset-detail")).toHaveCount(0);
  await expect.poll(() => new URL(page.url()).hash).toBe("#/datasets");
  await page.reload();
  await expect(page.getByTestId("dataset-detail")).toHaveCount(0);
});

test("a delayed dataset open cannot replace the newer selected dataset", async ({ page }) => {
  const ALPHA = "sha256:" + "1".repeat(64);
  const BETA = "sha256:" + "2".repeat(64);
  const dataset = (id: string, name: string) => ({
    data_version: id,
    name,
    candles: 4,
    first_bar: 1_704_067_200,
    last_bar: 1_704_067_320,
    bytes: 128,
  });
  const record = (id: string, name: string) => ({
    summary: dataset(id, name),
    object_key: `datasets/${name}`,
    sha256: id,
    quality: null,
    created_at: "2026-11-13T00:00:00Z",
  });
  let releaseAlpha!: () => void;
  const alphaGate = new Promise<void>((resolve) => {
    releaseAlpha = resolve;
  });

  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const path = decodeURIComponent(new URL(request.url()).pathname).replace("/api/v1", "");
    if (path === "/catalog/datasets" && request.method() === "GET") {
      return route.fulfill({ json: [dataset(ALPHA, "alpha.csv"), dataset(BETA, "beta.csv")] });
    }
    if (path === `/catalog/datasets/${ALPHA}` && request.method() === "GET") {
      await alphaGate;
      return route.fulfill({ json: record(ALPHA, "alpha.csv") });
    }
    if (path === `/catalog/datasets/${BETA}` && request.method() === "GET") {
      return route.fulfill({ json: record(BETA, "beta.csv") });
    }
    return route.fulfill({ status: 500, json: {} });
  });

  await page.goto("/");
  await openScreen(page, "Datasets");
  await expect(page.getByTestId("dataset-table")).toContainText("alpha.csv");

  const alphaRequest = page.waitForRequest((request) =>
    decodeURIComponent(request.url()).includes(`/catalog/datasets/${ALPHA}`),
  );
  await page.evaluate((id) => {
    window.location.hash = `#/datasets/${encodeURIComponent(id)}`;
  }, ALPHA);
  await alphaRequest;
  await page.evaluate((id) => {
    window.location.hash = `#/datasets/${encodeURIComponent(id)}`;
  }, BETA);

  await expect(page.getByTestId("dataset-detail")).toContainText("beta.csv");
  releaseAlpha();
  await page.waitForTimeout(100);
  await expect(page.getByTestId("dataset-detail")).toContainText("beta.csv");
  await expect(page.getByTestId("dataset-detail")).not.toContainText("alpha.csv");
});
