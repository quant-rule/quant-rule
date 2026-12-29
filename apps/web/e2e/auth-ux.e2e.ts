import { expect, test } from "@playwright/test";
import type { Page } from "@playwright/test";
import { installFixture } from "./fixtures";

const PROFILES = [
  { profile_id: "default", name: "Alice research", datasets: 2, runs: 1, simulations: 0 },
  { profile_id: "alice-lab", name: "Alice lab", datasets: 0, runs: 0, simulations: 0 },
];

async function signedIn(
  page: Page,
  beforeLoad?: (page: Page) => Promise<void>,
): Promise<void> {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed", signedIn: true },
    profiles: PROFILES,
  });
  if (beforeLoad !== undefined) await beforeLoad(page);
  await page.goto("/#/profile");
  await expect(page.getByTestId("profile-hub")).toBeVisible();
}

test("login email step uses the exact passwordless copy and a collapsed CLI equivalent", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed" },
    profiles: PROFILES,
  });
  await page.goto("/");
  const form = page.getByTestId("auth-login");
  await expect(form).toBeVisible();
  await expect(page.getByText("Research workspace", { exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();
  await expect(page.getByText("Access your research workspace using your email.")).toBeVisible();
  await expect(form.getByText("STEP 1 OF 2")).toBeVisible();
  await expect(page.getByLabel("Your email address")).toBeFocused();
  await expect(
    page.getByText(
      "We'll send a one-time sign-in link and an 8-character verification code. No password required.",
    ),
  ).toBeVisible();
  await expect(page.getByRole("button", { name: "Send sign-in email" })).toBeVisible();
  await expect(page.locator('input[type="password"]')).toHaveCount(0);

  const summary = form.locator("summary", { hasText: "CLI equivalent · Show command" });
  await expect(summary).toBeVisible();
  await expect(form.getByTestId("command-preview")).not.toBeVisible();
  await summary.click();
  await expect(form.getByTestId("command-preview")).toBeVisible();
  await expect(form.getByTestId("command-preview")).toContainText("quantrule auth login <email>");
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await expect(form.getByTestId("command-preview")).toContainText(
    "quantrule auth login alice@quantrule.test",
  );
});

test("login verification step is a distinct second step with an enumeration-safe notice", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed" },
    profiles: PROFILES,
  });
  await page.goto("/");
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in email" }).click();

  await expect(page.getByTestId("auth-login")).toHaveCount(0);
  const area = page.getByTestId("auth-verify-area");
  await expect(area).toBeVisible();
  await expect(area.getByRole("heading", { name: "Check your email" })).toBeVisible();
  await expect(page.getByTestId("auth-generic-notice")).toHaveText(
    "If this address can be used, you'll receive a sign-in link and verification code.",
  );
  await expect(page.getByTestId("auth-generic-notice")).not.toContainText("alice@quantrule.test");
  await expect(area.getByText("STEP 2 OF 2")).toBeVisible();
  await expect(page.getByLabel("Verification code")).toBeFocused();
  await expect(page.getByLabel("Verification code")).toHaveAttribute("placeholder", "ABCD-EFGH");
  await expect(
    page.getByText("Enter the 8-character code from the email. The dash is optional."),
  ).toBeVisible();
  await expect(page.getByRole("button", { name: "Verify and sign in" })).toBeVisible();
  await expect(page.getByText("You can also use the sign-in link received by email.")).toBeVisible();
  await expect(page.getByTestId("auth-verify-area").locator("details summary")).toHaveText(
    "CLI equivalent",
  );

  await page.getByLabel("Verification code").fill("abcd efgh");
  await expect(area.getByTestId("command-preview")).toContainText(
    "quantrule auth verify 'abcd efgh'",
  );
  await page.getByRole("button", { name: "Change email" }).click();
  await expect(page.getByTestId("auth-login")).toBeVisible();
  await expect(page.getByLabel("Your email address")).toBeFocused();
  await expect(page.getByLabel("Your email address")).toHaveValue("alice@quantrule.test");
});

test("magic link requires explicit confirmation and offers a code alternative", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed" },
    profiles: PROFILES,
  });
  let verifyCalls = 0;
  await page.route("**/api/v1/auth/verify", (route) => {
    verifyCalls += 1;
    return route.fallback();
  });
  await page.goto("/#token=fixture-link-token");
  const confirm = page.getByTestId("auth-link-confirm");
  await expect(confirm).toBeVisible();
  await expect(confirm.getByRole("heading", { name: "Sign-in link ready" })).toBeVisible();
  await expect(confirm).toContainText("Use this link only if you requested sign-in in this browser.");
  await expect(page.getByTestId("nav-primary")).toHaveCount(0);
  expect(verifyCalls).toBe(0);
  await expect(page.getByRole("button", { name: "Continue with link" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Use verification code instead" })).toBeVisible();

  await page.getByRole("button", { name: "Use verification code instead" }).click();
  await expect(page.getByTestId("auth-login")).toBeVisible();
  expect(new URL(page.url()).hash).toBe("");
  expect(verifyCalls).toBe(0);

  await page.goto("/#token=fixture-link-token");
  await page.reload();
  await page.getByRole("button", { name: "Continue with link" }).click();
  await expect(page.getByTestId("nav-primary")).toBeVisible();
  expect(verifyCalls).toBe(1);
});

test("mail unavailable and invalid-code states stay clear and preserve stable errors", async ({
  page,
}) => {
  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed" },
    profiles: PROFILES,
  });
  await page.route("**/api/v1/auth/status", (route) =>
    route.fulfill({
      json: { mode: "accounts", registration: "closed", mail_configured: false },
    }),
  );
  await page.goto("/");
  await expect(page.getByRole("alert")).toContainText("no mail transport");
  await expect(page.getByTestId("auth-login")).toHaveCount(0);

  await page.unroute("**/api/v1/auth/status");
  await page.route("**/api/v1/auth/verify", (route) =>
    route.fulfill({
      status: 401,
      json: {
        v: "quantrule.api/v1",
        error: {
          code: "auth.invalid",
          message: "the link or code is invalid, expired, or already used",
        },
      },
    }),
  );
  await page.goto("/");
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in email" }).click();
  await page.getByLabel("Verification code").fill("BAD-CODE");
  await page.getByRole("button", { name: "Verify and sign in" }).click();
  const error = page.getByTestId("auth-error");
  await expect(error).toContainText("auth.invalid");
  await expect(error).toContainText("the link or code is invalid, expired, or already used");
  await expect(page.getByTestId("auth-verify")).toBeVisible();
  await expect(page.locator('input[type="password"]')).toHaveCount(0);
});

test("single-user mode hides the dormant sign-out action", async ({ page }) => {
  let logoutRequests = 0;
  page.on("request", (request) => {
    if (new URL(request.url()).pathname === "/api/v1/auth/logout") {
      logoutRequests += 1;
    }
  });
  await installFixture(page);
  await page.goto("/#/profile");
  await expect(page.getByTestId("profile-hub")).toBeVisible();
  await expect(page.getByTestId("auth-logout")).toHaveCount(0);
  await expect(
    page.getByText("This gateway is single-user; accounts are disabled."),
  ).toBeVisible();
  expect(logoutRequests).toBe(0);
});

test("account hub organizes identity, sessions, agent access, notifications, and research profiles", async ({
  page,
}) => {
  await signedIn(page, async (local) => {
    await local.route("**/api/v1/auth/sessions", (route) =>
      route.fulfill({
        json: {
          sessions: [
            {
              session_id: "session-browser",
              kind: "browser",
              label: null,
              created_at: "2026-12-04T00:00:00Z",
              last_used_at: "2026-12-04T02:00:00Z",
              expires_at: "2027-01-03T00:00:00Z",
              revoked_at: null,
            },
            {
              session_id: "session-cli",
              kind: "cli",
              label: null,
              created_at: "2026-12-04T00:10:00Z",
              last_used_at: null,
              expires_at: "2027-01-03T00:00:00Z",
              revoked_at: null,
            },
          ],
        },
      }),
    );
  });

  await expect(page.getByRole("heading", { name: "Account" }).first()).toBeVisible();
  await expect(
    page.getByText("Manage your identity, sessions, agent access, notifications, and research profiles."),
  ).toBeVisible();
  const tabs = page.getByRole("tab");
  await expect(tabs).toHaveText(["Account", "Sessions", "Agent access", "Notifications", "Research profiles"]);

  await expect(page.getByText("SIGNED-IN ACCOUNT")).toBeVisible();
  await expect(page.getByText("Verified", { exact: true })).toBeVisible();
  await expect(page.getByTestId("auth-status")).toContainText("Accounts mode");
  await expect(page.getByTestId("auth-status-registration")).toContainText("Registration closed");
  await expect(page.getByTestId("auth-status-mail")).toContainText("Mail configured");
  await expect(page.getByText("This browser keeps your session in an HttpOnly cookie. No token is stored in localStorage.")).toBeVisible();

  await page.getByRole("tab", { name: "Sessions" }).click();
  const sessions = page.getByTestId("auth-session-list");
  await expect(sessions).toContainText("Browser session");
  await expect(sessions).toContainText("Command-line session");
  await expect(sessions).toContainText("session-browser");
  await expect(sessions).toContainText("session-cli");
  await expect(sessions).toContainText("Expires (UTC)");
  await expect(sessions).toContainText("Active");
  await expect(sessions).not.toContainText("Current");
  await expect(page.getByTestId("auth-token-create")).toHaveCount(0);

  await page.getByRole("tab", { name: "Agent access" }).click();
  await expect(page.getByRole("heading", { name: "Agent access" })).toBeVisible();
  await expect(page.getByText("Agent tokens let automation act as your account.")).toBeVisible();
  await expect(page.getByLabel("Agent token name")).toBeVisible();
  await expect(page.getByLabel("Expiry days")).toHaveValue("90");
  await expect(page.getByText("Default 90 days; allowed range 1–365 days.")).toBeVisible();
  await expect(page.getByTestId("auth-session-list")).toHaveCount(0);

  await page.getByRole("tab", { name: "Notifications" }).click();
  await expect(page.getByRole("heading", { name: "Notifications" })).toBeVisible();
  await expect(page.getByText("Result emails")).toBeVisible();
  await expect(page.getByTestId("account-notify")).toBeVisible();

  await page.getByRole("tab", { name: "Research profiles" }).click();
  await expect(page.getByRole("heading", { name: "Research profiles" })).toBeVisible();
  await expect(page.getByText("Research profiles are organisational scopes within your account, not separate sign-in identities.")).toBeVisible();
  await expect(page.getByTestId("profile-table")).toBeVisible();
});

test("account hub tabs are URL-backed across reload, back, deep links, and menu navigation", async ({
  page,
}) => {
  await signedIn(page);
  const account = page.getByRole("tab", { name: "Account" });
  const sessions = page.getByRole("tab", { name: "Sessions" });
  await expect(account).toHaveAttribute("aria-selected", "true");

  await sessions.click();
  await expect(page).toHaveURL(/#\/profile\?tab=sessions$/);
  await expect(sessions).toHaveAttribute("aria-selected", "true");
  await expect(page.getByTestId("auth-session-list")).toBeVisible();

  await page.reload();
  await expect(sessions).toHaveAttribute("aria-selected", "true");
  await expect(page.getByTestId("auth-session-list")).toBeVisible();

  await page.goBack();
  await expect(page).toHaveURL(/#\/profile$/);
  await expect(account).toHaveAttribute("aria-selected", "true");

  await page.goForward();
  await expect(page).toHaveURL(/#\/profile\?tab=sessions$/);
  await expect(sessions).toHaveAttribute("aria-selected", "true");

  await page.goto("/#/profile?tab=agent-access");
  const agentAccess = page.getByRole("tab", { name: "Agent access" });
  await expect(agentAccess).toHaveAttribute("aria-selected", "true");
  await expect(page.getByTestId("auth-token-list")).toBeAttached();

  await page.getByTestId("user-chip").click();
  await expect(page).toHaveURL(/#\/profile$/);
  await expect(account).toHaveAttribute("aria-selected", "true");
});

test("agent token creation explains one-time display and remains revocable", async ({ page }) => {
  await signedIn(page);
  await page.getByRole("tab", { name: "Agent access" }).click();
  await page.getByLabel("Agent token name").fill("claude-desktop");
  await page.getByLabel("Expiry days").fill("30");
  await page.getByRole("button", { name: "Create agent token" }).click();
  const warning = page.getByTestId("auth-created-token");
  await expect(warning).toContainText("Copy this token now");
  await expect(warning).toContainText("This is the only time the token is shown.");
  await expect(warning).toContainText("It is stored hashed and cannot be recovered.");
  await expect(warning).toContainText("qra_fixture_agent_0123456789abcdef");
  await expect(
    warning.getByRole("button", { name: "Copy value: one-time agent token" }),
  ).toBeVisible();
  await expect(page.getByTestId("auth-token-list")).toBeAttached();
});

test("authentication states keep visual baselines", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "auth visual baselines are captured in Chromium");
  test.setTimeout(120_000);
  const shot = async (name: string) => {
    await expect(page).toHaveScreenshot(name, {
      fullPage: true,
      stylePath: "e2e/visual.css",
      maxDiffPixelRatio: 0.02,
    });
  };

  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed" },
    profiles: PROFILES,
  });
  await page.setViewportSize({ width: 1440, height: 960 });
  await page.goto("/");
  await expect(page.getByTestId("auth-login")).toBeVisible();
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await shot("auth-login-email.png");

  await page.getByRole("button", { name: "Send sign-in email" }).click();
  await expect(page.getByTestId("auth-verify")).toBeVisible();
  await shot("auth-login-verify.png");

  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  await expect(page.getByTestId("auth-login")).toBeVisible();
  await shot("auth-login-email-narrow.png");

  await page.setViewportSize({ width: 1440, height: 960 });
  await page.goto("/#token=fixture-link-token");
  await page.reload();
  await expect(page.getByTestId("auth-link-confirm")).toBeVisible();
  await shot("auth-link-confirm.png");

  await page.unroute("**/api/v1/auth/status").catch(() => {});
  await page.route("**/api/v1/auth/status", (route) =>
    route.fulfill({
      json: { mode: "accounts", registration: "closed", mail_configured: false },
    }),
  );
  await page.goto("/");
  await expect(page.getByRole("alert")).toContainText("no mail transport");
  await shot("auth-mail-disabled.png");
  await page.unroute("**/api/v1/auth/status");

  await page.route("**/api/v1/auth/verify", (route) =>
    route.fulfill({
      status: 401,
      json: {
        v: "quantrule.api/v1",
        error: {
          code: "auth.invalid",
          message: "the link or code is invalid, expired, or already used",
        },
      },
    }),
  );
  await page.goto("/");
  await page.getByLabel("Your email address").fill("alice@quantrule.test");
  await page.getByRole("button", { name: "Send sign-in email" }).click();
  await page.getByLabel("Verification code").fill("BAD-CODE");
  await page.getByRole("button", { name: "Verify and sign in" }).click();
  await expect(page.getByTestId("auth-error")).toBeVisible();
  await shot("auth-login-error.png");

  await page.unroute("**/api/v1/auth/verify");
  await page.unroute("**/api/v1/**");
  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed", signedIn: true },
    profiles: PROFILES,
  });
  await page.goto("/#/profile");
  await page.reload();
  await expect(page.getByTestId("profile-hub")).toBeVisible();
  await shot("auth-account.png");
  await page.getByRole("tab", { name: "Sessions" }).click();
  await expect(page.getByTestId("auth-session-list")).toBeVisible();
  await shot("auth-sessions.png");
  await page.getByRole("tab", { name: "Agent access" }).click();
  await page.getByLabel("Agent token name").fill("claude-desktop");
  await page.getByLabel("Expiry days").fill("30");
  await page.getByRole("button", { name: "Create agent token" }).click();
  await expect(page.getByTestId("auth-created-token")).toBeVisible();
  await shot("auth-agent-access-created.png");
  await page.getByRole("tab", { name: "Notifications" }).click();
  await expect(page.getByTestId("account-notify")).toBeVisible();
  await shot("auth-notifications.png");
  await page.getByRole("tab", { name: "Research profiles" }).click();
  await expect(page.getByTestId("profile-table")).toBeVisible();
  await shot("auth-research-profiles.png");
});

test("login and account states stay within the target widths", async ({ page, browserName }) => {
  test.skip(browserName !== "chromium", "width sweep runs in Chromium");
  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed", signedIn: true },
    profiles: PROFILES,
  });
  for (const width of [390, 768, 1024, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    await page.goto("/#/profile");
    await expect(page.getByTestId("profile-hub")).toBeVisible();
    for (const tab of ["Account", "Sessions", "Agent access", "Notifications", "Research profiles"]) {
      await page.getByRole("tab", { name: tab }).click();
      await page.waitForTimeout(50);
      const overflow = await page.evaluate(
        () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
      );
      expect(overflow, `${tab} overflows at ${width}px`).toBeLessThanOrEqual(0);
    }
  }
  await installFixture(page, {
    auth: { mode: "accounts", registration: "closed" },
    profiles: PROFILES,
  });
  await page.goto("/");
  for (const width of [390, 768, 1024, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    await page.reload();
    await expect(page.getByTestId("auth-login")).toBeVisible();
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `login overflows at ${width}px`).toBeLessThanOrEqual(0);
  }
});
