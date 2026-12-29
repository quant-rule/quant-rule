import { expect, test, type Page } from "@playwright/test";
import { installFixture } from "./fixtures";
import { openScreen } from "./navigation";

const TOKEN = "qr_browser_token_0123456789abcdef";

/** The Authorization header on every API request the page made, in order. */
function watchAuthorization(page: Page): string[] {
  const seen: string[] = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/v1/")) {
      seen.push(request.headers()["authorization"] ?? "");
    }
  });
  return seen;
}

async function enterToken(page: Page, token: string): Promise<void> {
  await page.getByLabel("Gateway bearer token").fill(token);
  await page.getByRole("button", { name: "Use token" }).click();
}

test("a gated API shows token required, not a stale connected state", async ({
  page,
}) => {
  await installFixture(page, { token: TOKEN });
  await page.goto("/#/connection");

  await expect(page.getByText("token required", { exact: true })).toBeVisible();
  await expect(page.locator(".notice.error")).toContainText("bearer token");
  await expect(page.getByText("connected", { exact: true })).toHaveCount(0);
});

test("entering the token connects and sends the header", async ({ page }) => {
  const authorization = watchAuthorization(page);
  await installFixture(page, { token: TOKEN });
  await page.goto("/#/connection");
  await expect(page.getByText("token required", { exact: true })).toBeVisible();

  await enterToken(page, TOKEN);
  await expect(page.getByText("connected", { exact: true })).toBeVisible();
  expect(authorization).toContain(`Bearer ${TOKEN}`);
});

test("entering a valid token reloads and populates profiles", async ({ page }) => {
  await installFixture(page, {
    token: TOKEN,
    profiles: [
      { profile_id: "default", name: "Default", datasets: 0, runs: 0, simulations: 0 },
      { profile_id: "alpha", name: "Alpha", datasets: 0, runs: 0, simulations: 0 },
    ],
  });
  await page.goto("/#/connection");
  await expect(page.getByText("token required", { exact: true })).toBeVisible();
  await expect(page.getByTestId("profile-use")).toContainText("default (unknown)");

  await enterToken(page, TOKEN);
  await expect(page.getByText("connected", { exact: true })).toBeVisible();
  await expect(page.getByTestId("profile-use")).toContainText("Alpha (alpha)");
  await expect(page.getByTestId("profile-use")).toHaveValue("default");
});

test("the stored token survives a reload", async ({ page }) => {
  await installFixture(page, { token: TOKEN });
  await page.goto("/#/connection");
  await enterToken(page, TOKEN);
  await expect(page.getByText("connected", { exact: true })).toBeVisible();

  await page.reload();
  await expect(page.getByText("connected", { exact: true })).toBeVisible();
  await expect(page.getByText("token required", { exact: true })).toHaveCount(0);
});

test("forgetting the token returns to token required", async ({ page }) => {
  await page.addInitScript(
    ([key, value]) => localStorage.setItem(key, value),
    ["quantrule.token", TOKEN],
  );
  await installFixture(page, { token: TOKEN });
  await page.goto("/#/connection");
  await expect(page.getByText("connected", { exact: true })).toBeVisible();

  await page.getByRole("button", { name: "Forget token" }).click();
  await expect(page.getByText("token required", { exact: true })).toBeVisible();
  const saved = await page.evaluate(() => localStorage.getItem("quantrule.token"));
  expect(saved).toBeNull();
});

test("the token never enters the URL, the page text, or a cookie", async ({
  page,
}) => {
  const urls: string[] = [];
  page.on("request", (request) => urls.push(request.url()));
  await installFixture(page, { token: TOKEN });
  await page.goto("/#/connection");
  await enterToken(page, TOKEN);
  await expect(page.getByText("connected", { exact: true })).toBeVisible();

  expect(page.url()).not.toContain(TOKEN);
  expect(urls.join(" ")).not.toContain(TOKEN);
  expect(await page.locator("body").innerText()).not.toContain(TOKEN);
  expect(await page.getByLabel("Gateway bearer token").inputValue()).toBe("");
  const cookies = await page.context().cookies();
  expect(JSON.stringify(cookies)).not.toContain(TOKEN);
  const saved = await page.evaluate(() => localStorage.getItem("quantrule.token"));
  expect(saved).toBe(TOKEN);
});

test("a wrong token stays token required without echoing the value", async ({
  page,
}) => {
  await installFixture(page, { token: TOKEN });
  await page.goto("/#/connection");
  await enterToken(page, "wrong-token");

  await expect(page.getByText("token required", { exact: true })).toBeVisible();
  await expect(page.locator(".notice.error")).toContainText("auth.unauthorized");
  await expect(page.locator(".notice.error")).not.toContainText("wrong-token");
  expect(await page.locator("body").innerText()).not.toContain("wrong-token");
});

test("a later 401 clears the rejected token and shows token required", async ({
  page,
}) => {
  await installFixture(page, { token: TOKEN });
  await page.goto("/#/connection");
  await enterToken(page, TOKEN);
  await expect(page.getByText("connected", { exact: true })).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem("quantrule.token"))).toBe(
    TOKEN,
  );

  // Rotate the gateway credential: every gated call now answers 401.
  await page.route("**/api/v1/catalog/datasets", (route) =>
    route.fulfill({
      status: 401,
      headers: { "www-authenticate": "Bearer" },
      json: {
        v: "quantrule.api/v1",
        error: {
          code: "auth.unauthorized",
          message: "the bearer token is absent or does not match",
        },
      },
    }),
  );
  await openScreen(page, "Datasets");

  const masthead = page.getByTestId("masthead-gateway");
  await expect(masthead).toContainText("token required");
  await expect(masthead).toHaveAttribute(
    "data-value",
    JSON.stringify("token required"),
  );
  expect(await page.evaluate(() => localStorage.getItem("quantrule.token"))).toBeNull();

  await page.getByTestId("gateway-status").click();
  const badge = page.getByTestId("connection-state");
  await expect(badge).toContainText("token required");
  await expect(badge).toHaveAttribute(
    "data-value",
    JSON.stringify("unauthorized"),
  );
  await expect(page.getByLabel("Gateway bearer token")).toHaveAttribute(
    "placeholder",
    "Bearer token",
  );
});
