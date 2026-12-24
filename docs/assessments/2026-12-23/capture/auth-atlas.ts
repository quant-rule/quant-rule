#!/usr/bin/env bun
/**
 * ASSESS-2026-12-23-02 — login and authentication CLI/GUI screenshot atlas.
 *
 * Captures the real built browser client (VITE_FIXTURE_HOST=1, deterministic
 * route fixtures) and the real built `quantrule` shell against a deterministic
 * loopback fixture gateway. Every CLI value is exact stdout/stderr from the
 * built binary; every GUI figure is a real Chromium screenshot of the built SPA.
 * No product source, live gateway, database, queue, or external network is used.
 *
 * Run from the repository root after `cargo build -p quantrule-shell`:
 *   bun docs/assessments/2026-12-23/capture/auth-atlas.ts
 */
// @ts-nocheck
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { installFixture } from "../../../../apps/web/e2e/fixtures";

const ROOT = new URL("../../../../", import.meta.url).pathname.replace(/\/$/, "");
const OUT = join(ROOT, "docs/assessments/2026-12-23/dossier/screenshots-auth-01");
const DOSSIER = join(ROOT, "docs/assessments/2026-12-23/dossier");
const BIN = join(ROOT, "target/debug/quantrule");
const BASE = "http://127.0.0.1:4173";
const TEMP = join(tmpdir(), `qr-auth-atlas-${process.pid}`);
mkdirSync(OUT, { recursive: true });
rmSync(TEMP, { recursive: true, force: true });
mkdirSync(TEMP, { recursive: true });

const { chromium } = await import(
  new URL("../../../../apps/web/node_modules/playwright/index.mjs", import.meta.url).href
);

const PROFILES = [
  {
    profile_id: "default",
    name: "Alice research",
    datasets: 12,
    runs: 4,
    simulations: 2,
  },
  {
    profile_id: "alice-lab",
    name: "Alice lab",
    datasets: 3,
    runs: 1,
    simulations: 0,
  },
];

const SESSION = {
  user: {
    user_id: "user-alice",
    email: "alice@quantrule.test",
    email_verified_at: "2026-12-04T00:00:00Z",
  },
  profiles: PROFILES,
  default_profile: "default",
  session_token: null,
};

// ---------------------------------------------------------------------------
// Deterministic CLI fixture gateway
// ---------------------------------------------------------------------------

const preferences = {
  run_succeeded: false,
  run_failed: false,
  research_decided: false,
};
const validTokens = new Set([
  "qrs_fixture_cli_session_0123456789abcdef",
  "qra_fixture_agent_0123456789abcdef",
]);
let createdToken = null;
let sessions = [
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
    last_used_at: "2026-12-04T02:05:00Z",
    expires_at: "2027-01-03T00:00:00Z",
    revoked_at: null,
  },
  {
    session_id: "session-agent",
    kind: "api",
    label: "agent-seed",
    created_at: "2026-12-04T00:20:00Z",
    last_used_at: "2026-12-04T01:00:00Z",
    expires_at: "2027-01-03T00:00:00Z",
    revoked_at: null,
  },
];

function json(status, value) {
  return new Response(JSON.stringify(value), {
    status,
    headers: { "content-type": "application/json" },
  });
}

function apiError(status, code, message) {
  return json(status, {
    v: "quantrule.api/v1",
    error: { code, message },
  });
}

function authorized(request) {
  const header = request.headers.get("authorization") ?? "";
  const token = header.startsWith("Bearer ") ? header.slice("Bearer ".length) : "";
  return validTokens.has(token);
}

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(request) {
    const url = new URL(request.url);
    const path = url.pathname.replace(/^\/api\/v1/, "");
    const method = request.method;
    if (method === "GET" && path === "/auth/status") {
      return json(200, {
        mode: "accounts",
        registration: "closed",
        mail_configured: true,
      });
    }
    if (method === "POST" && path === "/auth/request") {
      return json(202, { requested: true });
    }
    if (method === "POST" && path === "/auth/verify") {
      const body = await request.json().catch(() => ({}));
      const code = typeof body.code === "string" ? body.code : "";
      const token = typeof body.token === "string" ? body.token : "";
      if (code === "BAD-CODE" || (code === "" && token === "")) {
        return apiError(
          401,
          "auth.invalid",
          "the link or code is invalid, expired, or already used",
        );
      }
      const response = {
        ...SESSION,
        session_token:
          body.client === "cli"
            ? "qrs_fixture_cli_session_0123456789abcdef"
            : null,
      };
      return json(200, response);
    }
    if (method === "POST" && path === "/auth/logout") {
      if (!authorized(request)) {
        return apiError(401, "auth.required", "sign in is required");
      }
      return new Response(null, { status: 204 });
    }
    if (method === "GET" && path === "/profiles") {
      if (!authorized(request)) {
        return apiError(401, "auth.required", "sign in is required");
      }
      return json(200, PROFILES);
    }
    if (method === "GET" && path === "/auth/session") {
      if (!authorized(request)) {
        return apiError(401, "auth.required", "sign in is required");
      }
      return json(200, SESSION);
    }
    if (method === "GET" && path === "/account") {
      if (!authorized(request)) {
        return apiError(401, "auth.required", "sign in is required");
      }
      return json(200, {
        user: SESSION.user,
        preferences: { ...preferences },
        profiles: PROFILES,
      });
    }
    if (method === "PATCH" && path === "/account") {
      if (!authorized(request)) {
        return apiError(401, "auth.required", "sign in is required");
      }
      const body = await request.json().catch(() => ({}));
      for (const key of ["run_succeeded", "run_failed", "research_decided"]) {
        if (typeof body[key] === "boolean") {
          preferences[key] = body[key];
        }
      }
      return json(200, {
        user: SESSION.user,
        preferences: { ...preferences },
        profiles: PROFILES,
      });
    }
    if (method === "GET" && path === "/auth/sessions") {
      if (!authorized(request)) {
        return apiError(401, "auth.required", "sign in is required");
      }
      return json(200, { sessions });
    }
    if (method === "GET" && path === "/auth/tokens") {
      if (!authorized(request)) {
        return apiError(401, "auth.required", "sign in is required");
      }
      const tokens = sessions.filter((session) => session.kind === "api");
      return json(200, { sessions: tokens });
    }
    if (method === "POST" && path === "/auth/tokens") {
      if (!authorized(request)) {
        return apiError(401, "auth.required", "sign in is required");
      }
      const body = await request.json().catch(() => ({}));
      const name =
        typeof body.name === "string" && body.name.trim() !== ""
          ? body.name.trim()
          : "agent";
      const days =
        typeof body.expires_in_days === "number" ? body.expires_in_days : 90;
      const expires = new Date(
        Date.UTC(2026, 11, 23) + days * 24 * 60 * 60 * 1000,
      )
        .toISOString()
        .replace(".000Z", "Z");
      createdToken = {
        session_id: "session-parity-agent",
        kind: "api",
        label: name,
        created_at: "2026-12-23T00:00:00Z",
        last_used_at: null,
        expires_at: expires,
        revoked_at: null,
      };
      sessions = [createdToken, ...sessions];
      validTokens.add("qra_fixture_agent_0123456789abcdef");
      return json(201, {
        token: "qra_fixture_agent_0123456789abcdef",
        session: createdToken,
      });
    }
    if (
      method === "DELETE" &&
      (path.startsWith("/auth/sessions/") || path.startsWith("/auth/tokens/"))
    ) {
      if (!authorized(request)) {
        return apiError(401, "auth.required", "sign in is required");
      }
      const id = decodeURIComponent(path.split("/").pop() ?? "");
      sessions = sessions.map((session) =>
        session.session_id === id
          ? { ...session, revoked_at: "2026-12-23T00:00:00Z" }
          : session,
      );
      return new Response(null, { status: 204 });
    }
    return apiError(404, "test.unhandled", `${method} ${path} is not fixtured`);
  },
});

// ---------------------------------------------------------------------------
// CLI capture
// ---------------------------------------------------------------------------

const cliCaptures = [];
const assertions = [];

async function runCli(home, args) {
  const env = { ...process.env };
  delete env.QUANTRULE_TOKEN;
  delete env.QUANTRULE_TOKEN_FILE;
  delete env.QUANTRULE_PROFILE;
  delete env.QUANTRULE_CA_CERT;
  env.QUANTRULE_API_URL = `http://127.0.0.1:${server.port}/api/v1`;
  env.QUANTRULE_HOME = home;
  const proc = Bun.spawn([BIN, ...args], {
    cwd: ROOT,
    env,
    stdout: "pipe",
    stderr: "pipe",
  });
  const [stdout, stderr, exit_code] = await Promise.all([
    new Response(proc.stdout).text(),
    new Response(proc.stderr).text(),
    proc.exited,
  ]);
  const capture = {
    command: `quantrule ${args.join(" ")}`,
    args,
    exit_code,
    stdout,
    stderr,
  };
  cliCaptures.push(capture);
  return capture;
}

const mainHome = join(TEMP, "home-alice");
const errorHome = join(TEMP, "home-error");

const cliDefinitions = [
  {
    file: "cli-01-auth-status-login.png",
    title: "CLI — auth status and passwordless sign-in request",
    view: "Account — auth status / auth login",
    state: "Signed out · accounts mode",
    pair: 1,
    commands: [
      ["auth", "status"],
      ["auth", "login", "alice@quantrule.test"],
    ],
  },
  {
    file: "cli-02-auth-verify-whoami.png",
    title: "CLI — auth verify and signed-in identity",
    view: "Account — auth verify / auth whoami",
    state: "Signed in · CLI session stored",
    pair: 2,
    commands: [
      ["auth", "verify", "ABCD-EFGH"],
      ["auth", "whoami"],
    ],
  },
  {
    file: "cli-03-profile-list.png",
    title: "CLI — owned research profiles",
    view: "Profiles — profile list",
    state: "Signed in · user-owned profiles",
    pair: 3,
    commands: [["profile", "list"]],
  },
  {
    file: "cli-04-account-show.png",
    title: "CLI — account, preferences, and owned profiles",
    view: "Account — account show",
    state: "Signed in · default preferences",
    pair: 4,
    commands: [["account", "show"]],
  },
  {
    file: "cli-05-account-notify.png",
    title: "CLI — result-email notification preferences",
    view: "Account — account notify",
    state: "Preferences updated",
    pair: 5,
    commands: [
      [
        "account",
        "notify",
        "--run-succeeded",
        "on",
        "--run-failed",
        "off",
        "--research-decided",
        "on",
      ],
    ],
  },
  {
    file: "cli-06-sessions-revoke.png",
    title: "CLI — browser, CLI, and agent sessions; revoke one session",
    view: "Account — auth session list / revoke",
    state: "Three sessions · browser session revoked",
    pair: 6,
    commands: [
      ["auth", "session", "list"],
      ["auth", "session", "revoke", "session-browser"],
    ],
  },
  {
    file: "cli-07-agent-token.png",
    title: "CLI — create, list, and revoke a named agent token",
    view: "Account — auth token create / list / revoke",
    state: "One-time token printed once; then revoked",
    pair: 7,
    commands: [
      ["auth", "token", "create", "claude-desktop", "--expires-days", "30"],
      ["auth", "token", "list"],
      ["auth", "token", "revoke", "session-parity-agent"],
    ],
  },
  {
    file: "cli-08-auth-logout.png",
    title: "CLI — sign out and revoke the stored session",
    view: "Account — auth logout",
    state: "Signed out · session file removed",
    pair: 8,
    commands: [["auth", "logout"]],
  },
  {
    file: "cli-09-auth-error.png",
    title: "CLI — invalid one-time code error",
    view: "Account — auth verify error",
    state: "Error auth.invalid",
    pair: 9,
    commands: [
      ["auth", "login", "alice@quantrule.test"],
      ["auth", "verify", "BAD-CODE"],
    ],
    home: errorHome,
  },
];

const cliScreens = [];
for (const definition of cliDefinitions) {
  const home = definition.home ?? mainHome;
  const steps = [];
  for (const args of definition.commands) {
    const capture = await runCli(home, args);
    steps.push(capture);
  }
  cliScreens.push({ ...definition, steps });
}

function escapeHtml(value) {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

function terminalHtml(screen) {
  const parts = [];
  for (const step of screen.steps) {
    parts.push(
      `<div class="line"><span class="prompt">$</span> <span class="cmd">${escapeHtml(step.command)}</span></div>`,
    );
    if (step.stdout !== "") {
      parts.push(
        `<pre class="out">${escapeHtml(step.stdout.replace(/\n$/, ""))}</pre>`,
      );
    }
    if (step.stderr !== "") {
      parts.push(
        `<pre class="err">${escapeHtml(step.stderr.replace(/\n$/, ""))}</pre>`,
      );
    }
    parts.push(`<div class="gap"></div>`);
  }
  return `<!doctype html><html><head><meta charset="utf-8"><style>
    html, body { margin: 0; padding: 0; background: #0f1115; color: #e6e6e6; }
    body { font-family: "Noto Sans Mono", "DejaVu Sans Mono", monospace; font-size: 14px; line-height: 1.38; }
    .term { padding: 22px 26px 24px 26px; }
    .line { white-space: pre; }
    .prompt { color: #7ee787; font-weight: 700; }
    .cmd { color: #f0f6fc; font-weight: 700; }
    .out { margin: 2px 0 0 0; white-space: pre; font: inherit; color: #d6d9df; }
    .err { margin: 2px 0 0 0; white-space: pre; font: inherit; color: #ff8a8a; }
    .gap { height: 12px; }
  </style></head><body><div class="term">${parts.join("")}</div></body></html>`;
}

// ---------------------------------------------------------------------------
// Browser capture
// ---------------------------------------------------------------------------

async function launchBrowser() {
  const browser = await chromium.launch({ headless: true });
  return browser;
}

async function waitText(locator, needle, label) {
  await locator.waitFor({ state: "visible", timeout: 15000 });
  const text = await locator.innerText();
  if (!text.includes(needle)) {
    throw new Error(`${label}: expected ${JSON.stringify(needle)} in ${JSON.stringify(text.slice(0, 500))}`);
  }
  assertions.push({ check: label, expected: needle, observed: "present" });
}

async function waitAttr(locator, attribute, needle, label) {
  await locator.waitFor({ state: "visible", timeout: 15000 });
  const value = await locator.getAttribute(attribute);
  if (value !== needle) {
    throw new Error(`${label}: expected ${attribute}=${JSON.stringify(needle)} got ${JSON.stringify(value)}`);
  }
  assertions.push({ check: label, expected: `${attribute}=${needle}`, observed: String(value) });
}

async function shot(page, file, title, view, state, client, extra = {}) {
  await page.waitForTimeout(220);
  const bodyText = await page.locator("body").innerText();
  if (bodyText.includes("test.unhandled")) {
    throw new Error(`${title}: fixture error test.unhandled in ${file}`);
  }
  await page.screenshot({ path: join(OUT, file) });
  const figure = {
    file,
    title,
    view,
    state,
    client,
    ...extra,
  };
  return figure;
}

const guiCaptured = new Map();
const guiOrder = [
  "gui-01-login-email.png",
  "gui-02-login-code.png",
  "gui-03-profile-profiles.png",
  "gui-04-profile-identity.png",
  "gui-05-profile-notifications.png",
  "gui-06-profile-sessions.png",
  "gui-07-profile-token-created.png",
  "gui-08-account-menu.png",
  "gui-09-login-error.png",
  "gui-10-login-link-confirm.png",
  "gui-11-login-mail-disabled.png",
  "gui-12-connection-token-required.png",
];

async function captureGui(browser) {
  const contextFor = async () => {
    const context = await browser.newContext({
      viewport: { width: 1440, height: 960 },
      deviceScaleFactor: 1,
    });
    return { context, page: await context.newPage() };
  };

  // 1-2: passwordless sign-in email then code step.
  {
    const { context, page } = await contextFor();
    await installFixture(page, {
      auth: { mode: "accounts", registration: "closed" },
      profiles: PROFILES,
    });
    await page.goto(`${BASE}/`);
    await page.getByTestId("auth-login").waitFor();
    await waitAttr(page.getByTestId("auth-status"), "data-value", "accounts", "gui-01 mode");
    await page.getByLabel("Email address").fill("alice@quantrule.test");
    await waitText(
      page.getByTestId("auth-login").getByTestId("command-preview"),
      "quantrule auth login alice@quantrule.test",
      "gui-01 command preview",
    );
    guiCaptured.set(
      "gui-01-login-email.png",
      await shot(
        page,
        "gui-01-login-email.png",
        "GUI — Sign in: email request (no password)",
        "Sign in — email request",
        "Accounts mode · signed out · registration closed",
        "gui",
        { pair: 1 },
      ),
    );
    await page.getByRole("button", { name: "Send sign-in link" }).click();
    await page.getByTestId("auth-verify").waitFor();
    await waitText(
      page.getByTestId("auth-status"),
      "If alice@quantrule.test can be used, a sign-in link and a code were sent.",
      "gui-02 enumeration-safe notice",
    );
    await page.getByLabel("Sign-in code").fill("ABCD-EFGH");
    await waitText(
      page.getByTestId("auth-verify-area").getByTestId("command-preview"),
      "quantrule auth verify ABCD-EFGH",
      "gui-02 command preview",
    );
    guiCaptured.set(
      "gui-02-login-code.png",
      await shot(
        page,
        "gui-02-login-code.png",
        "GUI — Sign in: one-time code entry",
        "Sign in — code verification",
        "Accounts mode · link and code requested",
        "gui",
        { pair: 2 },
      ),
    );
    await context.close();
  }

  // 3-8: signed-in Profile hub, account menu.
  {
    const { context, page } = await contextFor();
    await installFixture(page, {
      auth: { mode: "accounts", registration: "closed", signedIn: true },
      profiles: PROFILES,
    });
    await page.route("**/api/v1/auth/sessions", async (route) => {
      if (route.request().method() !== "GET") {
        await route.fallback();
        return;
      }
      await route.fulfill({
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
              last_used_at: "2026-12-04T02:05:00Z",
              expires_at: "2027-01-03T00:00:00Z",
              revoked_at: null,
            },
            {
              session_id: "session-agent",
              kind: "api",
              label: "agent-seed",
              created_at: "2026-12-04T00:20:00Z",
              last_used_at: "2026-12-04T01:00:00Z",
              expires_at: "2027-01-03T00:00:00Z",
              revoked_at: null,
            },
          ],
        },
      });
    });
    await page.route("**/api/v1/auth/tokens", async (route) => {
      if (route.request().method() !== "GET") {
        await route.fallback();
        return;
      }
      await route.fulfill({
        json: {
          sessions: [
            {
              session_id: "session-agent",
              kind: "api",
              label: "agent-seed",
              created_at: "2026-12-04T00:20:00Z",
              last_used_at: "2026-12-04T01:00:00Z",
              expires_at: "2027-01-03T00:00:00Z",
              revoked_at: null,
            },
          ],
        },
      });
    });
    await page.goto(`${BASE}/#/profile`);
    await page.getByTestId("profile-hub").waitFor();

    await waitText(page.getByTestId("account-show"), "alice@quantrule.test", "gui-04 identity email");
    await waitText(page.getByTestId("auth-whoami"), "alice@quantrule.test", "gui-04 whoami badge");
    await waitAttr(page.getByTestId("auth-status"), "data-value", "accounts", "gui-04 mode badge");
    await waitAttr(page.getByTestId("auth-status-registration"), "data-value", "closed", "gui-04 registration badge");
    await waitAttr(page.getByTestId("auth-status-mail"), "data-value", "configured", "gui-04 mail badge");
    guiCaptured.set(
      "gui-04-profile-identity.png",
      await shot(
        page,
        "gui-04-profile-identity.png",
        "GUI — Profile: Identity, account mode, and sign out",
        "Profile — Identity tab",
        "Signed in · HttpOnly cookie · no browser token",
        "gui",
        { pair: 4 },
      ),
    );

    await page.getByRole("tab", { name: "Research profiles" }).click();
    await page.getByTestId("profile-table").waitFor();
    await waitText(page.getByTestId("profile-table"), "alice-lab", "gui-03 research profiles");
    await waitText(page.getByTestId("profile-table"), "Alice research", "gui-03 default profile");
    guiCaptured.set(
      "gui-03-profile-profiles.png",
      await shot(
        page,
        "gui-03-profile-profiles.png",
        "GUI — Profile: user-owned research profiles",
        "Profile — Research profiles tab",
        "Signed in · two owned profiles",
        "gui",
        { pair: 3 },
      ),
    );

    await page.getByRole("tab", { name: "Notifications" }).click();
    await page.getByTestId("account-notify").waitFor();
    await waitText(
      page.getByTestId("account-notify").getByTestId("command-preview"),
      "quantrule account notify",
      "gui-05 notify preview",
    );
    await page.getByLabel("Run succeeded").click();
    await page.getByLabel("Research decision recorded").click();
    await waitText(
      page.getByTestId("account-notify").getByTestId("command-preview"),
      "--run-succeeded on",
      "gui-05 notify preview updated",
    );
    guiCaptured.set(
      "gui-05-profile-notifications.png",
      await shot(
        page,
        "gui-05-profile-notifications.png",
        "GUI — Profile: result-email notification preferences",
        "Profile — Notifications tab",
        "Signed in · preferences toggled with command preview",
        "gui",
        { pair: 5 },
      ),
    );

    await page.getByRole("tab", { name: "Sessions" }).click();
    await page.getByTestId("auth-session-list").waitFor();
    await waitText(page.getByTestId("auth-session-list"), "session-browser", "gui-06 browser session");
    await waitText(page.getByTestId("auth-session-list"), "session-cli", "gui-06 cli session");
    await waitText(page.getByTestId("auth-session-list"), "agent-seed", "gui-06 agent token");
    guiCaptured.set(
      "gui-06-profile-sessions.png",
      await shot(
        page,
        "gui-06-profile-sessions.png",
        "GUI — Profile: sessions, agent tokens, revoke and create",
        "Profile — Sessions tab",
        "Signed in · browser, CLI, and agent sessions",
        "gui",
        { pair: 6 },
      ),
    );

    await page.getByLabel("Agent token name").fill("claude-desktop");
    await page.getByLabel("Expiry days").fill("30");
    await waitText(
      page.getByTestId("account-show").getByTestId("command-preview"),
      "quantrule auth token create claude-desktop --expires-days 30",
      "gui-07 token create preview",
    );
    await page.getByRole("button", { name: "Create agent token" }).click();
    await page.getByTestId("auth-created-token").waitFor();
    await waitText(
      page.getByTestId("auth-created-token"),
      "qra_fixture_agent_0123456789abcdef",
      "gui-07 one-time token",
    );
    await page.getByTestId("auth-created-token").scrollIntoViewIfNeeded();
    await page.waitForTimeout(200);
    guiCaptured.set(
      "gui-07-profile-token-created.png",
      await shot(
        page,
        "gui-07-profile-token-created.png",
        "GUI — Profile: one-time agent token shown once",
        "Profile — Sessions tab, token created (scrolled into view)",
        "Signed in · token stored hashed; shown once",
        "gui",
        { pair: 7 },
      ),
    );

    await page.getByTestId("user-menu-open").click();
    await page.getByTestId("user-menu").waitFor();
    await waitText(page.getByTestId("user-menu"), "Sign out", "gui-08 sign out menu item");
    await waitText(page.getByTestId("user-menu"), "Sessions", "gui-08 sessions menu item");
    guiCaptured.set(
      "gui-08-account-menu.png",
      await shot(
        page,
        "gui-08-account-menu.png",
        "GUI — Account menu with explicit Sign out",
        "Global masthead — account menu",
        "Accounts mode · signed in",
        "gui",
        { pair: 8 },
      ),
    );
    await context.close();
  }

  // 9: invalid code error.
  {
    const { context, page } = await contextFor();
    await installFixture(page, {
      auth: { mode: "accounts", registration: "closed" },
      profiles: PROFILES,
    });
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
    await page.goto(`${BASE}/`);
    await page.getByLabel("Email address").fill("alice@quantrule.test");
    await page.getByRole("button", { name: "Send sign-in link" }).click();
    await page.getByLabel("Sign-in code").fill("BAD-CODE");
    await page.getByRole("button", { name: "Sign in" }).click();
    await waitText(page.getByTestId("auth-error"), "auth.invalid", "gui-09 invalid code error");
    guiCaptured.set(
      "gui-09-login-error.png",
      await shot(
        page,
        "gui-09-login-error.png",
        "GUI — Sign in error: invalid, expired, or used code",
        "Sign in — error state",
        "Error auth.invalid kept on the sign-in screen",
        "gui",
        { pair: 9 },
      ),
    );
    await context.close();
  }

  // 10: magic-link confirmation (no token consumption on page load).
  {
    const { context, page } = await contextFor();
    await installFixture(page, {
      auth: { mode: "accounts", registration: "closed" },
      profiles: PROFILES,
    });
    await page.goto(`${BASE}/#token=fixture-link-token`);
    await page.getByTestId("auth-link-confirm").waitFor();
    await waitText(
      page.getByTestId("auth-link-confirm"),
      "Continue only if you requested it in this browser.",
      "gui-10 link confirmation",
    );
    const nav = await page.getByTestId("nav-primary").count();
    if (nav !== 0) throw new Error("gui-10: link confirmed before explicit continue");
    assertions.push({
      check: "gui-10 link not consumed on page load",
      expected: "nav-primary count 0",
      observed: "0",
    });
    guiCaptured.set(
      "gui-10-login-link-confirm.png",
      await shot(
        page,
        "gui-10-login-link-confirm.png",
        "GUI — Sign-in link confirmation before token use",
        "Sign in — link confirmation",
        "Fragment token not consumed by page load",
        "gui",
      ),
    );
    await context.close();
  }

  // 11: mail transport not configured.
  {
    const { context, page } = await contextFor();
    await installFixture(page, {
      auth: { mode: "accounts", registration: "closed" },
      profiles: PROFILES,
    });
    await page.route("**/api/v1/auth/status", (route) =>
      route.fulfill({
        json: {
          mode: "accounts",
          registration: "closed",
          mail_configured: false,
        },
      }),
    );
    await page.goto(`${BASE}/`);
    await waitText(
      page.getByRole("alert"),
      "no mail transport",
      "gui-11 mail unavailable notice",
    );
    guiCaptured.set(
      "gui-11-login-mail-disabled.png",
      await shot(
        page,
        "gui-11-login-mail-disabled.png",
        "GUI — Sign in blocked when no mail transport is configured",
        "Sign in — mail unavailable",
        "Accounts mode · mail_configured false",
        "gui",
      ),
    );
    await context.close();
  }

  // 12: legacy token mode — bearer token, not an account password.
  {
    const { context, page } = await contextFor();
    await installFixture(page, {
      token: "qr_browser_token_0123456789abcdef",
      profiles: PROFILES,
    });
    await page.goto(`${BASE}/#/connection`);
    await waitText(
      page.getByText("token required", { exact: true }),
      "token required",
      "gui-12 token required",
    );
    await page.getByLabel("Gateway bearer token").waitFor();
    assertions.push({
      check: "gui-12 bearer token field present",
      expected: "Gateway bearer token input",
      observed: "present",
    });
    guiCaptured.set(
      "gui-12-connection-token-required.png",
      await shot(
        page,
        "gui-12-connection-token-required.png",
        "GUI — Legacy token mode: bearer token required (not an account password)",
        "Connection — token required",
        "Token mode · shared bearer gate, no user isolation",
        "gui",
      ),
    );
    await context.close();
  }
}

// ---------------------------------------------------------------------------
// Render CLI, parity plates, atlas markdown, and atlas PDF
// ---------------------------------------------------------------------------

const browser = await launchBrowser();
try {
  // CLI screenshots.
  const cliFigures = [];
  const cliPageContext = await browser.newContext({
    viewport: { width: 1400, height: 800 },
    deviceScaleFactor: 1,
  });
  const cliPage = await cliPageContext.newPage();
  for (const screen of cliScreens) {
    await cliPage.setViewportSize({ width: 1400, height: 800 });
    await cliPage.setContent(terminalHtml(screen), { waitUntil: "load" });
    const height = await cliPage.evaluate(() => document.documentElement.scrollHeight);
    const viewportHeight = Math.max(420, Math.min(1400, Math.ceil(height)));
    await cliPage.setViewportSize({ width: 1400, height: viewportHeight });
    await cliPage.waitForTimeout(120);
    await cliPage.screenshot({ path: join(OUT, screen.file) });
    cliFigures.push({
      file: screen.file,
      title: screen.title,
      view: screen.view,
      state: screen.state,
      client: "cli",
      pair: screen.pair,
      commands: screen.commands.map((args) => `quantrule ${args.join(" ")}`),
    });
    assertions.push({
      check: `${screen.file} exit codes`,
      expected: screen.commands.length
        ? screen.file === "cli-09-auth-error.png"
          ? "last command exit 1"
          : "all commands exit 0"
        : "n/a",
      observed: screen.steps.map((step) => String(step.exit_code)).join(", "),
    });
  }
  await cliPageContext.close();

  // GUI screenshots.
  await captureGui(browser);
  const guiFigures = guiOrder.map((file) => guiCaptured.get(file)).filter(Boolean);
  if (guiFigures.length !== guiOrder.length) {
    throw new Error(`GUI capture count ${guiFigures.length} != ${guiOrder.length}`);
  }

  // Parity plates: CLI left, GUI right.
  const byFile = new Map(
    [...cliFigures, ...guiFigures].map((figure) => [figure.file, figure]),
  );
  const pairs = [
    {
      pair: 1,
      file: "parity-01-signin-request.png",
      title: "Parity plate 1 — Passwordless sign-in request",
      cli: "cli-01-auth-status-login.png",
      gui: "gui-01-login-email.png",
      note: "CLI auth status + auth login ↔ GUI sign-in email form with generated auth login command preview",
    },
    {
      pair: 2,
      file: "parity-02-verify-identity.png",
      title: "Parity plate 2 — One-time code verification and signed-in identity",
      cli: "cli-02-auth-verify-whoami.png",
      gui: "gui-02-login-code.png",
      note: "CLI auth verify + auth whoami ↔ GUI one-time code entry with generated auth verify command preview",
    },
    {
      pair: 3,
      file: "parity-03-owned-profiles.png",
      title: "Parity plate 3 — User-owned research profiles",
      cli: "cli-03-profile-list.png",
      gui: "gui-03-profile-profiles.png",
      note: "CLI profile list ↔ GUI Profile → Research profiles tab",
    },
    {
      pair: 4,
      file: "parity-04-account-identity.png",
      title: "Parity plate 4 — Account identity and sign out",
      cli: "cli-04-account-show.png",
      gui: "gui-04-profile-identity.png",
      note: "CLI account show ↔ GUI Profile → Identity tab (mode, registration, mail, signed-in email)",
    },
    {
      pair: 5,
      file: "parity-05-notification-preferences.png",
      title: "Parity plate 5 — Result-email notification preferences",
      cli: "cli-05-account-notify.png",
      gui: "gui-05-profile-notifications.png",
      note: "CLI account notify ↔ GUI Profile → Notifications tab with generated account notify preview",
    },
    {
      pair: 6,
      file: "parity-06-sessions.png",
      title: "Parity plate 6 — Browser, CLI, and agent sessions",
      cli: "cli-06-sessions-revoke.png",
      gui: "gui-06-profile-sessions.png",
      note: "CLI auth session list / revoke ↔ GUI Profile → Sessions table and revoke confirmation",
    },
    {
      pair: 7,
      file: "parity-07-agent-token.png",
      title: "Parity plate 7 — One-time agent token for agents without a mailbox",
      cli: "cli-07-agent-token.png",
      gui: "gui-07-profile-token-created.png",
      note: "CLI auth token create / list / revoke ↔ GUI Sessions token form and one-time token warning",
    },
    {
      pair: 8,
      file: "parity-08-logout.png",
      title: "Parity plate 8 — Sign out",
      cli: "cli-08-auth-logout.png",
      gui: "gui-08-account-menu.png",
      note: "CLI auth logout ↔ GUI account menu Sign out (and Profile → Sign out)",
    },
    {
      pair: 9,
      file: "parity-09-auth-error.png",
      title: "Parity plate 9 — Invalid or expired one-time code",
      cli: "cli-09-auth-error.png",
      gui: "gui-09-login-error.png",
      note: "CLI auth verify error auth.invalid ↔ GUI sign-in error kept on the sign-in screen",
    },
  ];

  const plateContext = await browser.newContext({
    viewport: { width: 1920, height: 1080 },
    deviceScaleFactor: 1,
  });
  const platePage = await plateContext.newPage();
  const plateFigures = [];
  for (const plate of pairs) {
    const cliPath = join(OUT, plate.cli);
    const guiPath = join(OUT, plate.gui);
    const cliData = readFileSync(cliPath).toString("base64");
    const guiData = readFileSync(guiPath).toString("base64");
    const html = `<!doctype html><html><head><meta charset="utf-8"><style>
      html, body { margin: 0; padding: 0; background: #f4f2ec; color: #151515; }
      body { font-family: "Noto Sans", sans-serif; width: 1920px; height: 1080px; box-sizing: border-box; padding: 28px 32px; }
      h1 { margin: 0 0 4px 0; font-size: 30px; letter-spacing: -0.01em; }
      .note { margin: 0 0 16px 0; font-size: 16px; color: #444; }
      .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 22px; height: 930px; }
      figure { margin: 0; display: flex; flex-direction: column; border: 2px solid #151515; background: #fff; min-width: 0; }
      figcaption { padding: 8px 12px; font-weight: 700; font-size: 15px; border-bottom: 2px solid #151515; background: #e8e4d8; }
      .frame { flex: 1; min-height: 0; display: flex; align-items: center; justify-content: center; background: #0f1115; overflow: hidden; }
      .frame.light { background: #fff; }
      img { max-width: 100%; max-height: 100%; object-fit: contain; display: block; }
    </style></head><body>
      <h1>${escapeHtml(plate.title)}</h1>
      <p class="note">${escapeHtml(plate.note)} · snapshot f0c62d4d · deterministic fixture data</p>
      <div class="pair">
        <figure><figcaption>CLI — built quantrule shell output (exact stdout/stderr)</figcaption><div class="frame"><img src="data:image/png;base64,${cliData}"></div></figure>
        <figure><figcaption>GUI — Chromium capture of the built browser client</figcaption><div class="frame"><img src="data:image/png;base64,${guiData}"></div></figure>
      </div>
    </body></html>`;
    await platePage.setContent(html, { waitUntil: "load" });
    await platePage.waitForTimeout(200);
    await platePage.screenshot({ path: join(OUT, plate.file) });
    plateFigures.push({
      file: plate.file,
      title: plate.title,
      view: "CLI/GUI parity plate",
      state: `CLI ${plate.cli} ↔ GUI ${plate.gui}`,
      client: "parity",
      pair: plate.pair,
      caption: plate.note,
      cli: plate.cli,
      gui: plate.gui,
    });
  }
  await plateContext.close();

  // Final ordered figure list: plates, CLI, GUI.
  const figures = [...plateFigures, ...cliFigures, ...guiFigures];
  const figureNumber = new Map(figures.map((figure, index) => [figure.file, index + 1]));
  const manifest = {
    assessment: "ASSESS-2026-12-23-02",
    snapshot: "f0c62d4d5c0e5591dd5825c769f48e65e3299af7",
    generated_at_utc: "2026-12-23",
    method:
      "CLI figures are exact stdout/stderr from the built target/debug/quantrule binary against a deterministic loopback fixture gateway; GUI figures are Chromium captures of the built VITE_FIXTURE_HOST=1 SPA with deterministic API route fixtures; parity plates compose the matching CLI and GUI captures. No live gateway, database, queue, or external network was used.",
    figures,
    cli_captures: cliCaptures,
    assertions,
  };
  writeFileSync(
    join(OUT, "capture-manifest.json"),
    JSON.stringify(manifest, null, 2) + "\n",
  );

  // Atlas Markdown — this is appended to the dossier Markdown as Appendix A.
  const atlas = [];
  atlas.push("# Appendix A — Login and Authentication CLI/GUI Screenshot Atlas\n");
  atlas.push(
    `The atlas records ${figures.length} captures of the QuantRule login and authentication surface at snapshot \`f0c62d4d5c0e5591dd5825c769f48e65e3299af7\`: ${plateFigures.length} side-by-side CLI/GUI parity plates, ${cliFigures.length} individual CLI captures, and ${guiFigures.length} individual GUI captures. CLI values are exact stdout/stderr from the built \`quantrule\` shell against a deterministic loopback fixture gateway; GUI values are Chromium screenshots of the built \`VITE_FIXTURE_HOST=1\` browser client with deterministic route fixtures. Fixture data is illustrative only and is not production evidence, a baseline, or a claim. No password field exists in accounts mode; the legacy token-mode bearer field is a shared deployment token, not an account password.\n`,
  );
  atlas.push("## A. CLI/GUI parity plates\n");
  for (const figure of plateFigures) {
    atlas.push(`### Figure ${figureNumber.get(figure.file)} — ${figure.title}\n`);
    atlas.push(`![Figure ${figureNumber.get(figure.file)} — ${figure.title}](screenshots-auth-01/${figure.file})\n`);
    atlas.push(
      `_File: \`screenshots-auth-01/${figure.file}\` — ${figure.caption} (CLI: \`${figure.cli}\`; GUI: \`${figure.gui}\`)._\n`,
    );
  }
  atlas.push("## B. CLI captures\n");
  for (const figure of cliFigures) {
    atlas.push(`### Figure ${figureNumber.get(figure.file)} — ${figure.title}\n`);
    atlas.push(`![Figure ${figureNumber.get(figure.file)} — ${figure.title}](screenshots-auth-01/${figure.file})\n`);
    atlas.push(
      `_File: \`screenshots-auth-01/${figure.file}\` — ${figure.view}; ${figure.state}. Commands: ${figure.commands.map((command) => `\`${command}\``).join(", ")}._\n`,
    );
  }
  atlas.push("## C. GUI captures\n");
  for (const figure of guiFigures) {
    atlas.push(`### Figure ${figureNumber.get(figure.file)} — ${figure.title}\n`);
    atlas.push(`![Figure ${figureNumber.get(figure.file)} — ${figure.title}](screenshots-auth-01/${figure.file})\n`);
    atlas.push(
      `_File: \`screenshots-auth-01/${figure.file}\` — ${figure.view}; ${figure.state}._\n`,
    );
  }
  atlas.push("## D. Figure index\n");
  atlas.push("| Figure | File | Client | Pair | View / state |");
  atlas.push("|---:|---|---|---:|---|");
  for (const figure of figures) {
    atlas.push(
      `| ${figureNumber.get(figure.file)} | \`${figure.file}\` | ${figure.client} | ${figure.pair ?? "—"} | ${figure.view} — ${figure.state} |`,
    );
  }
  const atlasText = atlas.join("\n") + "\n";
  writeFileSync(
    join(DOSSIER, "ASSESS-2026-12-23-02.atlas.md"),
    atlasText,
  );

  // Landscape atlas PDF (one figure per page), rendered from the same figures.
  const atlasContext = await browser.newContext({
    viewport: { width: 1400, height: 900 },
    deviceScaleFactor: 1,
  });
  const atlasPage = await atlasContext.newPage();
  const pages = figures
    .map((figure) => {
      const imagePath = join(OUT, figure.file);
      const data = readFileSync(imagePath).toString("base64");
      const number = figureNumber.get(figure.file);
      return `<section class="page"><header><span class="num">Figure ${number}</span><strong>${escapeHtml(figure.title)}</strong></header><div class="body"><img src="data:image/png;base64,${data}"></div><footer>${escapeHtml(figure.view)} — ${escapeHtml(figure.state)}</footer></section>`;
    })
    .join("\n");
  const atlasHtml = `<!doctype html><html><head><meta charset="utf-8"><title>Appendix A — Login and Authentication CLI/GUI Screenshot Atlas</title><style>
    @page { size: A4 landscape; margin: 10mm; }
    html, body { margin: 0; padding: 0; }
    body { font-family: "Noto Sans", sans-serif; color: #111; }
    .page { height: 190mm; box-sizing: border-box; display: flex; flex-direction: column; page-break-after: always; break-after: page; border: 0.8pt solid #999; padding: 6mm 7mm 5mm 7mm; }
    .page:last-child { page-break-after: auto; break-after: auto; }
    header { display: flex; gap: 10px; align-items: baseline; border-bottom: 1pt solid #333; padding-bottom: 3mm; margin-bottom: 3mm; }
    .num { font-weight: 700; color: #12304d; }
    header strong { font-size: 13pt; }
    .body { flex: 1; min-height: 0; display: flex; align-items: center; justify-content: center; background: #fafafa; }
    img { max-width: 100%; max-height: 100%; object-fit: contain; }
    footer { margin-top: 2.5mm; font-size: 8.5pt; color: #444; }
  </style></head><body>${pages}</body></html>`;
  await atlasPage.setContent(atlasHtml, { waitUntil: "load" });
  await atlasPage.pdf({
    path: join(TEMP, "atlas.pdf"),
    format: "A4",
    landscape: true,
    printBackground: true,
    margin: { top: "10mm", bottom: "10mm", left: "10mm", right: "10mm" },
    preferCSSPageSize: true,
  });
  await atlasContext.close();
  console.log(
    `ok auth atlas: ${figures.length} figures (${plateFigures.length} plates, ${cliFigures.length} CLI, ${guiFigures.length} GUI); atlas pdf ${join(TEMP, "atlas.pdf")}`,
  );
} finally {
  await browser.close();
  server.stop(true);
}
