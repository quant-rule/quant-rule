import type { Page, Route } from "@playwright/test";
import { CONTRACT_HASH } from "../src/lib/generated/contract";

/** The API contract the client expects; keep in step with connection.ts. */
export const API = "quantrule.api/v1";
export const DIGEST = "sha256:" + "a".repeat(64);

export interface VersionFixture {
  product: string;
  api: string;
  image_digest: string | null;
  contracts: [string, string][];
  client_contract: string;
}

export interface ServiceFixture {
  name: string;
  state: string;
  detail: string | null;
}

export interface HealthFixture {
  v: string;
  state: "healthy" | "degraded" | "down";
  services: ServiceFixture[];
  queue_depth: number;
  workers: number;
  image_digest: string | null;
}

export interface Fixture {
  version?: Partial<VersionFixture>;
  health?: Partial<HealthFixture>;
  profiles?: unknown[];
  /**
   * Require this bearer token on every API route except the public auth/health
   * routes, mirroring the gateway's token seam.
   */
  token?: string;
  /** The account mode the fixture reports; open by default, token with a token. */
  auth?: {
    mode: "open" | "token" | "accounts";
    registration?: "open" | "closed";
    signedIn?: boolean;
  };
  /** Override fields on the fixture's auth session user. */
  sessionUser?: {
    user_id?: string;
    email?: string;
    email_verified_at?: string | null;
  };
  /** Abort every API call, so the client sees an unreachable gateway. */
  unreachable?: boolean;
  /** Handle any endpoint the fixture does not know; return true when handled. */
  routes?: (path: string, route: Route) => Promise<boolean> | boolean;
}

/**
 * Install the HTTP fixture router.
 *
 * One place owns the shell endpoints (`/version`, `/health`, `/profiles`,
 * `/auth/status`, and `/auth/session`) so a Playwright test declares only the
 * endpoint it exercises. Accounts mode refuses every gated route until the
 * session is signed in; an unknown endpoint is a 404 with a stable test code
 * rather than a silent empty body.
 */
export async function installFixture(page: Page, fixture: Fixture = {}): Promise<void> {
  let signedIn = fixture.auth?.signedIn ?? false;
  const preferences = {
    run_succeeded: false,
    run_failed: false,
    research_decided: false,
  };
  const mode = fixture.auth?.mode ?? (fixture.token !== undefined ? "token" : "open");
  const profiles = fixture.profiles ?? [
    { profile_id: "default", name: "Default", datasets: 0, runs: 0, simulations: 0 },
  ];
  const sessionBody = {
    user: {
      user_id: "user-alice",
      email: "alice@quantrule.test",
      email_verified_at: "2026-12-04T00:00:00Z",
      ...fixture.sessionUser,
    },
    profiles,
    default_profile: "default",
    session_token: null,
  };
  await page.route("**/api/v1/**", async (route) => {
    const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
    if (fixture.unreachable === true) {
      await route.abort();
      return;
    }
    const open =
      path === "/version" ||
      path === "/health" ||
      path === "/ready" ||
      path === "/auth/status" ||
      path === "/auth/request" ||
      path === "/auth/verify";
    if (mode === "accounts" && !open && !signedIn) {
      await route.fulfill({
        status: 401,
        headers: { "www-authenticate": "Bearer" },
        json: {
          v: API,
          error: { code: "auth.required", message: "sign in is required" },
        },
      });
      return;
    }
    const gated = mode === "token" && fixture.token !== undefined && !open;
    if (gated && route.request().headers()["authorization"] !== `Bearer ${fixture.token}`) {
      await route.fulfill({
        status: 401,
        headers: { "www-authenticate": "Bearer" },
        json: {
          v: API,
          error: { code: "auth.unauthorized", message: "a bearer token is required" },
        },
      });
      return;
    }
    if (path === "/auth/status") {
      await route.fulfill({
        json: {
          mode,
          registration: fixture.auth?.registration ?? "open",
          mail_configured: mode === "accounts",
        },
      });
      return;
    }
    if (mode === "accounts") {
      if (path === "/auth/request") {
        await route.fulfill({ status: 202, json: { requested: true } });
        return;
      }
      if (path === "/auth/verify") {
        signedIn = true;
        await route.fulfill({ json: sessionBody });
        return;
      }
      if (path === "/auth/logout") {
        signedIn = false;
        await route.fulfill({ status: 204 });
        return;
      }
      if (path === "/auth/session") {
        await route.fulfill({ json: sessionBody });
        return;
      }
      if (path === "/account") {
        if (route.request().method() === "PATCH") {
          const body = JSON.parse(route.request().postData() ?? "{}") as Record<
            string,
            unknown
          >;
          for (const key of [
            "run_succeeded",
            "run_failed",
            "research_decided",
          ] as const) {
            if (typeof body[key] === "boolean") {
              preferences[key] = body[key];
            }
          }
        }
        await route.fulfill({
          json: {
            user: sessionBody.user,
            preferences,
            profiles,
          },
        });
        return;
      }
      if (path === "/auth/sessions" && route.request().method() === "GET") {
        await route.fulfill({
          json: {
            sessions: [
              {
                session_id: "session-browser",
                kind: "browser",
                label: null,
                created_at: "2026-12-04T00:00:00Z",
                last_used_at: null,
                expires_at: "2027-01-03T00:00:00Z",
                revoked_at: null,
              },
            ],
          },
        });
        return;
      }
      if (path === "/auth/tokens" && route.request().method() === "GET") {
        await route.fulfill({ json: { sessions: [] } });
        return;
      }
      if (path === "/auth/tokens" && route.request().method() === "POST") {
        const body = JSON.parse(route.request().postData() ?? "{}") as {
          name?: string;
          expires_in_days?: number;
        };
        await route.fulfill({
          status: 201,
          json: {
            token: "qra_fixture_agent_0123456789abcdef",
            session: {
              session_id: "session-created",
              kind: "api",
              label: body.name ?? "agent",
              created_at: "2026-12-04T00:00:00Z",
              last_used_at: null,
              expires_at: `2027-01-${String(body.expires_in_days ?? 90).padStart(2, "0")}T00:00:00Z`,
              revoked_at: null,
            },
          },
        });
        return;
      }
      if (path.startsWith("/auth/sessions/") || path.startsWith("/auth/tokens/")) {
        await route.fulfill({ status: 204 });
        return;
      }
    }
    if (path === "/version") {
      await route.fulfill({
        json: {
          product: "1.0.0",
          api: API,
          image_digest: DIGEST,
          contracts: [],
          client_contract: CONTRACT_HASH,
          ...fixture.version,
        },
      });
      return;
    }
    if (path === "/health" || path === "/ready") {
      const health = {
        v: API,
        service: "gateway",
        state: "healthy" as const,
        services: [],
        queue_depth: 0,
        workers: 1,
        image_digest: DIGEST,
        ...fixture.health,
      };
      await route.fulfill({
        status: path === "/ready" && health.state === "down" ? 503 : 200,
        json: health,
      });
      return;
    }
    if (path === "/profiles") {
      await route.fulfill({ json: profiles });
      return;
    }
    if (fixture.routes !== undefined && (await fixture.routes(path, route))) {
      return;
    }
    await route.fulfill({
      status: 404,
      json: {
        v: API,
        error: { code: "test.unhandled", message: `${path} is not fixtured` },
      },
    });
  });
}
