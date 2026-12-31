import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import { installFixture } from "./fixtures";

test("a signed-out accounts gateway reports signed out, not a missing bearer token", async ({
  page,
}) => {
  const requested: string[] = [];
  page.on("request", (request) => {
    const path = new URL(request.url()).pathname;
    if (path.startsWith("/api/v1/")) {
      requested.push(path.slice("/api/v1".length));
    }
  });
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
  });

  await page.goto("/");
  await expect(page.getByTestId("auth-login")).toBeVisible();
  await expect(page.getByTestId("auth-status")).toHaveAttribute(
    "data-value",
    "accounts",
  );
  await expect(page.getByText(/bearer token/i)).toHaveCount(0);
  await expect(page.getByText("token required")).toHaveCount(0);
  expect(requested).toContain("/auth/session");
  expect(requested).not.toContain("/profiles");
});

test("a signed-in accounts gateway reports connected on the Connection screen", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open", signedIn: true },
  });

  await page.goto("/#/connection");
  await expect(page.getByTestId("connection-state")).toHaveAttribute(
    "data-value",
    JSON.stringify("connected"),
  );
  await expect(page.getByText("token required")).toHaveCount(0);
  await expect(page.getByText("signed out", { exact: true })).toHaveCount(0);
});

test("an email code signs in and a sign-out returns to the login screen", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
    profiles: [
      {
        profile_id: "alice-research",
        name: "Alice research",
        datasets: 0,
        runs: 0,
        simulations: 0,
      },
    ],
  });

  await page.goto("/");
  await expect(page.getByTestId("auth-login")).toBeVisible();
  await expect(page.getByTestId("auth-status")).toHaveAttribute(
    "data-value",
    "accounts",
  );

  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await expect(
    page.getByTestId("auth-login").getByTestId("command-preview"),
  ).toContainText("quantrule auth login alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in email" }).click();
  await expect(page.getByTestId("auth-verify")).toBeVisible();
  await page.getByLabel("Verification code").fill("ABCD-EFGH");
  await expect(
    page.getByTestId("auth-verify-area").getByTestId("command-preview"),
  ).toContainText("quantrule auth verify ABCD-EFGH");
  await page.getByRole("button", { name: "Verify and sign in" }).click();

  await expect(
    page.getByTestId("nav-primary"),
  ).toBeVisible();
  await expect(page.getByText("alice@quantrule.test")).toBeVisible();

  await page.getByTestId("user-chip").click();
  await expect(page.getByTestId("account-show")).toBeVisible();
  await expect(page.getByTestId("auth-whoami")).toContainText(
    "alice@quantrule.test",
  );

  await page.getByTestId("auth-logout").click();
  await expect(page.getByTestId("auth-login")).toBeVisible();
});

test("a failed sign-out keeps the session and shows a retryable error", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
    profiles: [
      {
        profile_id: "alice-research",
        name: "Alice research",
        datasets: 0,
        runs: 0,
        simulations: 0,
      },
    ],
  });

  await page.goto("/");
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in email" }).click();
  await page.getByLabel("Verification code").fill("ABCD-EFGH");
  await page.getByRole("button", { name: "Verify and sign in" }).click();
  await page.getByTestId("user-chip").click();
  await expect(page.getByTestId("account-show")).toBeVisible();

  await page.route("**/api/v1/auth/logout", (route) => route.abort());
  await page.getByTestId("auth-logout").click();

  await expect(page.getByTestId("account-show")).toBeVisible();
  await expect(page.getByText(/sign-out was not confirmed/)).toBeVisible();
});

test("a failed masthead sign-out keeps the session and shows a retryable error", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open", signedIn: true },
    profiles: [
      {
        profile_id: "alice-research",
        name: "Alice research",
        datasets: 0,
        runs: 0,
        simulations: 0,
      },
    ],
  });
  await page.goto("/");
  await expect(page.getByTestId("nav-primary")).toBeVisible();
  await page.getByTestId("user-menu-open").click();
  await expect(page.getByTestId("user-menu")).toBeVisible();

  await page.route("**/api/v1/auth/logout", (route) => route.abort());
  await page.getByTestId("user-signout").click();
  await expect(page.getByText(/sign-out was not confirmed/i).first()).toBeVisible();
  await expect(page.getByTestId("nav-primary")).toBeVisible();
  await expect(page.getByTestId("auth-login")).toHaveCount(0);
  await expect(page.getByTestId("user-menu")).toBeVisible();

  await page.unroute("**/api/v1/auth/logout");
  await page.route("**/api/v1/auth/logout", (route) =>
    route.fulfill({
      status: 500,
      json: {
        v: "quantrule.api/v1",
        error: { code: "internal", message: "sign-out failed" },
      },
    }),
  );
  await page.getByTestId("user-signout").click();
  await expect(page.getByTestId("nav-primary")).toBeVisible();
  await expect(page.getByTestId("auth-login")).toHaveCount(0);

  await page.reload();
  await expect(page.getByTestId("nav-primary")).toBeVisible();
  await expect(page.getByTestId("auth-login")).toHaveCount(0);
});

test("masthead sign-out clears the remembered active profile", async ({ page }) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open", signedIn: true },
    profiles: [
      {
        profile_id: "alice-research",
        name: "Alice research",
        datasets: 0,
        runs: 0,
        simulations: 0,
      },
    ],
  });
  await page.addInitScript(() => localStorage.setItem("quantrule.profile", "alice-research"));
  await page.goto("/");
  await expect(page.getByTestId("nav-primary")).toBeVisible();
  await page.getByTestId("user-menu-open").click();
  await page.getByTestId("user-signout").click();
  await expect(page.getByTestId("auth-login")).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem("quantrule.profile"))).toBeNull();
});

test("a link fragment completes the sign-in without a code", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
  });

  await page.goto("/#token=fixture-link-token");
  await expect(page.getByTestId("auth-link-confirm")).toBeVisible();
  await expect(page.getByTestId("nav-primary")).toHaveCount(
    0,
  );

  await page.getByRole("button", { name: "Continue with link" }).click();
  await expect(
    page.getByTestId("nav-primary"),
  ).toBeVisible();
  await expect(page.getByText("alice@quantrule.test")).toBeVisible();
});

test("sessions are listed and revoked, and a token carries an explicit expiry", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed" },
    profiles: [
      {
        profile_id: "alice-research",
        name: "Alice research",
        datasets: 0,
        runs: 0,
        simulations: 0,
      },
    ],
  });

  await page.goto("/");
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in email" }).click();
  await page.getByLabel("Verification code").fill("ABCD-EFGH");
  await page.getByRole("button", { name: "Verify and sign in" }).click();
  await page.getByTestId("user-chip").click();

  await expect(page.getByTestId("auth-status-registration")).toHaveAttribute(
    "data-value",
    "closed",
  );
  await expect(page.getByTestId("auth-status-mail")).toHaveAttribute(
    "data-value",
    "configured",
  );
  await page.getByRole("tab", { name: "Sessions" }).click();
  await expect(page.getByTestId("auth-session-list")).toContainText(
    "session-browser",
  );
  await expect(page.getByTestId("auth-session-list")).toContainText(
    "Browser session",
  );
  await expect(page.getByTestId("auth-session-list")).not.toContainText(
    "Current",
  );

  await page.getByRole("tab", { name: "Agent access" }).click();
  const tokenRequest = page.waitForRequest(
    (request) =>
      request.url().endsWith("/api/v1/auth/tokens") &&
      request.method() === "POST",
  );
  await page.getByLabel("Agent token name").fill("parity-agent");
  await page.getByLabel("Expiry days").fill("30");
  await expect(
    page.getByTestId("account-show").getByTestId("command-preview"),
  ).toContainText("quantrule auth token create");
  await page.getByRole("button", { name: "Create agent token" }).click();
  const request = await tokenRequest;
  expect(request.postDataJSON().expires_in_days).toBe(30);
  await expect(
    page.getByText("qra_fixture_agent_0123456789abcdef"),
  ).toBeVisible();
  await expect(
    page.getByTestId("auth-created-token"),
  ).toContainText("This is the only time the token is shown");

  await page.getByRole("tab", { name: "Sessions" }).click();
  const revokeRequest = page.waitForRequest(
    (request) =>
      request.url().includes("/api/v1/auth/sessions/session-browser") &&
      request.method() === "DELETE",
  );
  await page.getByTestId("auth-session-revoke").click();
  await page.getByTestId("account-revoke-confirm").getByRole("button", { name: "Revoke session" }).click();
  await revokeRequest;
});

test("a failed preference update reverts the checkbox", async ({ page }) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
  });
  await page.goto("/");
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in email" }).click();
  await page.getByLabel("Verification code").fill("ABCD-EFGH");
  await page.getByRole("button", { name: "Verify and sign in" }).click();
  await page.getByTestId("user-chip").click();
  await expect(page.getByTestId("account-show")).toBeVisible();
  await page.getByRole("tab", { name: "Notifications" }).click();
  await expect(
    page.getByTestId("account-notify").getByTestId("command-preview"),
  ).toContainText("quantrule account notify");

  await page.route("**/api/v1/account", async (route) => {
    if (route.request().method() === "PATCH") {
      await route.fulfill({
        status: 500,
        json: {
          error: { code: "internal", message: "the preference was not saved" },
        },
      });
      return;
    }
    await route.fallback();
  });

  const checkbox = page.getByLabel("Run succeeded");
  // The toggle is optimistic and reverts when the PATCH fails, so the click is
  // not asserted to stick; the revert and the error are the observable result.
  await checkbox.click();
  await expect(page.getByText("the preference was not saved")).toBeVisible();
  await expect(checkbox).not.toBeChecked();
});

test("a late account read cannot overwrite a newer preference update", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
  });
  await page.goto("/");
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in email" }).click();
  await page.getByLabel("Verification code").fill("ABCD-EFGH");
  await page.getByRole("button", { name: "Verify and sign in" }).click();
  await page.getByTestId("user-chip").click();
  await expect(page.getByTestId("account-show")).toBeVisible();
  await page.getByRole("tab", { name: "Notifications" }).click();

  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  let hold = false;
  await page.route("**/api/v1/account", async (route) => {
    if (route.request().method() === "GET" && hold) {
      await gate;
      await route.fulfill({
        json: {
          user: {
            user_id: "user-alice",
            email: "alice@quantrule.test",
            email_verified_at: "2026-12-04T00:00:00Z",
          },
          preferences: {
            run_succeeded: false,
            run_failed: false,
            research_decided: false,
          },
          profiles: [
            {
              profile_id: "default",
              name: "Default",
              datasets: 0,
              runs: 0,
              simulations: 0,
            },
          ],
        },
      });
      return;
    }
    await route.fallback();
  });

  hold = true;
  const refresh = page.waitForRequest(
    (request) =>
      request.url().endsWith("/api/v1/account") && request.method() === "GET",
  );
  await page
    .getByTestId("account-show")
    .getByRole("button", { name: "Refresh" })
    .click();
  await refresh;

  const checkbox = page.getByLabel("Run succeeded");
  await checkbox.check();
  await expect(checkbox).toBeChecked();

  release();
  await page.waitForTimeout(150);
  await expect(checkbox).toBeChecked();
});

test("a later 401 clears the session and returns to the login screen", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "open" },
  });
  await page.goto("/");
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in email" }).click();
  await page.getByLabel("Verification code").fill("ABCD-EFGH");
  await page.getByRole("button", { name: "Verify and sign in" }).click();
  await openScreen(page, "Backtests");
  await expect(page.getByRole("heading", { name: "Backtests" }).first()).toBeVisible();

  await page.route("**/api/v1/overview", (route) =>
    route.fulfill({
      status: 401,
      json: {
        v: "quantrule.api/v1",
        error: { code: "auth.required", message: "sign in is required" },
      },
    }),
  );
  await openScreen(page, "Overview");
  await expect(page.getByTestId("auth-login")).toBeVisible();
  await expect(page.getByTestId("account-show")).toHaveCount(0);
  await expect(page.getByTestId("run-table")).toHaveCount(0);
  await expect(page.getByText(/bearer token/i)).toHaveCount(0);
  await expect(page.getByText("token required")).toHaveCount(0);
});
