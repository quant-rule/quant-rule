import { expect, test } from "@playwright/test";
import { CONTRACT_HASH } from "../src/lib/generated/contract";
import { API, DIGEST, installFixture, type Fixture } from "./fixtures";

test("shows the gateway identity when connected", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/connection");

  await expect(page.getByText("connected", { exact: true })).toBeVisible();
  await expect(page.getByText("1.0.0", { exact: true })).toBeVisible();
  await expect(page.getByText(API, { exact: true })).toBeVisible();
  await expect(page.getByText(DIGEST, { exact: true })).toBeVisible();
  await expect(page.getByTestId("version-report")).toBeVisible();
});

test("renders every contract version as a table row", async ({ page }) => {
  await installFixture(page, {
    version: {
      contracts: [
        ["quantrule.api/v1", "1.6.3"],
        ["quantrule.persistence/v1", "1.6.3"],
      ],
    },
  });
  await page.goto("/#/connection");

  const table = page.getByTestId("contract-table");
  await expect(table).toBeVisible();
  await expect(table.locator("tbody tr")).toHaveCount(2);
  await expect(table).toContainText("quantrule.api/v1");
  await expect(table).toContainText("quantrule.persistence/v1");
  await expect(table.locator('[data-field="contracts.name"]').first()).toHaveAttribute(
    "data-value",
    JSON.stringify("quantrule.api/v1"),
  );
});

test("renders the client contract the gateway reports", async ({ page }) => {
  await installFixture(page);
  await page.goto("/#/connection");

  const report = page.getByTestId("version-report");
  await expect(report.locator('[data-field="client_contract"]')).toHaveText(
    CONTRACT_HASH,
  );
  await expect(report.locator('[data-field="client_contract"]')).toHaveAttribute(
    "data-value",
    JSON.stringify(CONTRACT_HASH),
  );
});

test("blocks a stale client contract instead of showing connected", async ({ page }) => {
  const stale = "sha256:" + "f".repeat(64);
  await installFixture(page, { version: { client_contract: stale } });
  await page.goto("/#/connection");

  await expect(page.getByText("contract mismatch", { exact: true })).toBeVisible();
  await expect(page.locator(".notice.error")).toContainText("client.contract_mismatch");
  await expect(page.locator(".notice.error")).toContainText(stale);
  await expect(page.getByText("connected", { exact: true })).toHaveCount(0);
});

test("a stale client contract gates app content and data calls", async ({ page }) => {
  const stale = "sha256:" + "f".repeat(64);
  await installFixture(page, { version: { client_contract: stale } });
  const dataCalls: string[] = [];
  page.on("request", (request) => {
    const path = new URL(request.url()).pathname;
    if (!path.startsWith("/api/v1/")) return;
    const route = path.slice("/api/v1".length);
    if (route !== "/version" && route !== "/health" && route !== "/ready") {
      dataCalls.push(route);
    }
  });
  await page.goto("/#/runs");

  await expect(page.getByTestId("contract-gate")).toBeVisible();
  await expect(page.getByTestId("connection-state")).toContainText("contract mismatch");
  await expect(page.getByTestId("nav-primary")).toHaveCount(0);
  await expect(page.getByTestId("run-table")).toHaveCount(0);
  expect(dataCalls).toEqual([]);
});

test("sends the generated client contract header on data calls", async ({ page }) => {
  await installFixture(page);
  const seen: (string | undefined)[] = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/v1/")) {
      seen.push(request.headers()["x-quantrule-client-contract"]);
    }
  });
  await page.goto("/#/overview");
  await expect(page.getByTestId("overview")).toBeVisible();
  expect(seen.length).toBeGreaterThan(0);
  expect(seen.every((value) => value === CONTRACT_HASH)).toBe(true);
});

test("shows a version mismatch instead of connected", async ({ page }) => {
  await installFixture(page, { version: { api: "quantrule.api/v2" } });
  await page.goto("/#/connection");

  await expect(page.getByText("version mismatch", { exact: true })).toBeVisible();
  await expect(page.locator(".notice.error")).toContainText("quantrule.api/v2");
  await expect(page.locator(".notice.error")).toContainText(API);
  await expect(page.getByText("connected", { exact: true })).toHaveCount(0);
});

test("shows unreachable when the gateway does not answer", async ({ page }) => {
  await installFixture(page, { unreachable: true });
  await page.goto("/#/connection");

  await expect(page.getByText("unreachable", { exact: true })).toBeVisible();
  await expect(page.locator(".notice.error")).toBeVisible();
  await expect(page.getByText("connected", { exact: true })).toHaveCount(0);
});

test("recovering from unreachable reloads the profile list", async ({ page }) => {
  const fixture: Fixture = {
    unreachable: true,
    profiles: [
      { profile_id: "default", name: "Default", datasets: 0, runs: 0, simulations: 0 },
      { profile_id: "alpha", name: "Alpha", datasets: 0, runs: 0, simulations: 0 },
    ],
  };
  await installFixture(page, fixture);
  await page.goto("/#/connection");
  await expect(page.getByText("unreachable", { exact: true })).toBeVisible();

  fixture.unreachable = false;
  await page.getByRole("button", { name: "Refresh" }).click();
  await expect(page.getByText("connected", { exact: true })).toBeVisible();
  await expect(page.getByTestId("profile-use")).toContainText("Alpha (alpha)");
  await expect(page.getByTestId("profile-use")).toHaveValue("default");
});

test("shows the reconnect banner across the bounded retry budget", async ({ page }) => {
  await installFixture(page, { unreachable: true });
  await page.goto("/#/connection");

  const banner = page.getByTestId("reconnect-banner");
  await expect(banner).toBeVisible();
  await expect(banner).toContainText(/Reconnecting to the gateway|Gateway unavailable/);
  await expect(banner).toContainText("after 3 attempts");
  await expect(page.getByText("unreachable", { exact: true })).toBeVisible();
});

test("shows degraded and names the down dependency", async ({ page }) => {
  await installFixture(page, {
    health: {
      state: "degraded",
      services: [{ name: "postgres", state: "down", detail: "connection refused" }],
    },
  });
  await page.goto("/#/connection");

  await expect(page.getByText("degraded", { exact: true })).toBeVisible();
  await expect(page.getByText("postgres", { exact: true })).toBeVisible();
  await expect(page.getByText("connection refused", { exact: true })).toBeVisible();
});

test("parses a 503 readiness report as degraded and names the down service", async ({ page }) => {
  await installFixture(page, {
    health: {
      state: "down",
      services: [{ name: "data", state: "down", detail: "connection refused" }],
    },
  });
  await page.goto("/#/connection");

  await expect(page.getByText("degraded", { exact: true })).toBeVisible();
  await expect(page.getByText("data", { exact: true })).toBeVisible();
  await expect(page.getByText("connection refused", { exact: true })).toBeVisible();
  await expect(
    page.locator('[data-testid="health-report"] [data-field="services.name"]').filter({ hasText: "data" }),
  ).toBeVisible();
});
