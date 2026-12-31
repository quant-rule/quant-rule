import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Page, Route } from "@playwright/test";

/**
 * Profile scope and disconnection.
 *
 * A profile switch must drop every profile-scoped row before the next read
 * completes, and a disconnected gateway must clear the open run detail rather
 * than leave it beside an error. Both are asserted at the screen boundary.
 */

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "b".repeat(64);
const DEFAULT_RUN = "sha256:" + "c".repeat(64);
const DEFAULT_RUN_2 = "sha256:" + "f".repeat(64);
const ALPHA_RUN = "sha256:" + "d".repeat(64);
const DEFAULT_STAGE = "sha256:" + "1".repeat(64);
const ALPHA_STAGE = "sha256:" + "2".repeat(64);
const DEFAULT_DATA = "sha256:" + "3".repeat(64);
const ALPHA_DATA = "sha256:" + "4".repeat(64);
const IMAGE = "sha256:" + "e".repeat(64);

interface Profile {
  profile_id: string;
  name: string;
  datasets: number;
  runs: number;
  simulations: number;
}

interface Hold {
  path: string;
  profile: string;
  gate: Promise<void>;
}

interface Server {
  online: boolean;
  /** Held open until the test releases the alpha simulation response. */
  gate: Promise<void> | null;
  /** Per-path responses held open to force a late read. */
  holds?: Hold[];
  /** Per-profile profile-list responses, for a stale-list test. */
  profiles?: { default?: Profile[]; alpha?: Profile[] };
  /** Every archive POST the test observed, with the profile header it carried. */
  archives?: { id: string; profile: string }[];
}

const PROFILES: Profile[] = [
  {
    profile_id: "default",
    name: "Default",
    datasets: 0,
    runs: 1,
    simulations: 1,
  },
  { profile_id: "alpha", name: "Alpha", datasets: 0, runs: 1, simulations: 1 },
];

function run(runId: string, configId: string) {
  return {
    run_id: runId,
    status: "succeeded",
    config_id: configId,
    data_version: DATA,
    submitted_at: "2026-11-13T12:00:00Z",
    elapsed_ms: 1_200,
  };
}

function detail(runId: string, configId: string) {
  return {
    ...run(runId, configId),
    owner: configId === "cfg_default" ? "default" : "alpha",
    stages: [{ name: "data", state: "done", elapsed_ms: 1_200 }],
    provenance: {
      data_version: DATA,
      config_hash: DATA,
      model_version: "M1.0",
      image_digest: IMAGE,
    },
    artifacts: [],
    digest: DIGEST,
    error: null,
  };
}

function researchSummary(profile: string) {
  return {
    improvement_id: profile === "alpha" ? "MODEL-ALPHA-01" : "MODEL-DEFAULT-01",
    tier: "model",
    state: "created",
    decision: null,
    created_at: "2026-11-17T00:00:00Z",
    submitted_at: null,
    decided_at: null,
  };
}

function researchBaseline(profile: string) {
  return {
    baseline_id: profile === "alpha" ? "BASE-ALPHA" : "BASE-DEFAULT",
    tier: "model",
    run_id: profile === "alpha" ? "MODEL-ALPHA-01" : "MODEL-DEFAULT-01",
    improvement_id: null,
    accepted_by: "Human",
    accepted_on: "2026-11-04",
    scope: "the profile fixture",
    supersedes: null,
    created_at: "2026-11-04T00:00:00Z",
  };
}

function researchInvalidation(profile: string) {
  return {
    invalidation_id: profile === "alpha" ? "INV-ALPHA" : "INV-DEFAULT",
    date: "2026-11-10",
    commit: "worktree",
    removed: profile === "alpha" ? "MODEL-ALPHA-01" : "MODEL-DEFAULT-01",
    reason: "the profile fixture",
    superseded_by: null,
    created_at: "2026-11-10T00:00:00Z",
  };
}

function stage(stageRunId: string) {
  return {
    stage_run_id: stageRunId,
    kind: "model",
    state: "succeeded",
    config_id: "cfg_default",
    submitted_at: "2026-11-17T00:00:00Z",
    artifact_id: DIGEST,
    evidence: false,
  };
}

function config(profile: string) {
  return {
    config_id: profile === "alpha" ? "cfg_alpha" : "cfg_default",
    name: profile === "alpha" ? "alpha/run.json" : "default/run.json",
    origin: "repository",
    valid: true,
    message: null,
    config_hash: DIGEST,
  };
}

function summary(simId: string, premise: string) {
  return {
    sim_id: simId,
    premise,
    status: "draft",
    windows: 2,
    marks: 0,
    bundle: DIGEST,
    marked_windows: 0,
  };
}

function dataset(profile: string) {
  return {
    data_version: profile === "alpha" ? ALPHA_DATA : DEFAULT_DATA,
    name: profile === "alpha" ? "alpha.csv" : "default.csv",
    candles: 2,
    first_bar: 1_704_067_200,
    last_bar: 1_704_067_260,
    bytes: 64,
  };
}

function overview(profile: string) {
  return {
    counts: {
      active_runs: 1,
      recent_results: 0,
      pending_decisions: 0,
      baselines: 0,
      datasets: 1,
    },
    active_runs: [
      run(
        profile === "alpha" ? ALPHA_RUN : DEFAULT_RUN,
        profile === "alpha" ? "cfg_alpha" : "cfg_default",
      ),
    ],
    recent_results: [],
    pending_decisions: [],
    baselines: [],
    latest_datasets: [dataset(profile)],
  };
}

function programme(profile: string) {
  return {
    schema: "quantrule.programme/v1",
    programme_id: `PROGRAM-${profile}`,
    title: `${profile} programme`,
    status: "open",
    premise: `${profile} premise`,
    economic_rationale: "cost is per trade",
    tier: "model",
    frozen: [],
    partitions: [],
    budget: { max_parallel_cells: 1, iteration_cap: 1, holdout: "closed" },
    cells: [],
    charter: "charter",
    adr: "adr",
    links: { runs: [], baselines: [] },
  };
}

function configDetail(profile: string) {
  return {
    summary: config(profile),
    created_at: "2026-11-20T00:00:00Z",
    run: { profile },
    data: null,
    model: null,
    execution: null,
    portfolio: null,
    strategy: null,
    references: [],
  };
}

function researchValidation(body: { tier: string; partition: string }) {
  return {
    valid: true,
    tier: body.tier,
    partition: body.partition,
    holdout_access: "none",
    config_from: "2018-01-01",
    config_to: "2020-12-31",
    dataset_first_bar: 1_704_067_200,
    dataset_last_bar: 1_704_067_320,
    fee_rate: 0,
    slippage_bps: 0,
    checks: [
      { id: "config", passed: true, message: null },
      { id: "coupled", passed: true, message: null },
      { id: "partition", passed: true, message: null },
      { id: "manifest", passed: true, message: null },
    ],
  };
}

const COVERAGE = {
  data_version: DEFAULT_DATA,
  first_bar: 1_704_067_200,
  last_bar: 1_704_067_320,
  timeframes: [],
  partitions: [],
  holdout_covered: false,
  excluded_2023: false,
};

const OPERATIONS = {
  stage_retention_days: 14,
  stage_store: "the fixture store",
  last_cleanup: null,
};

function runDigest(runId: string) {
  return { run_id: runId, digest: DIGEST };
}

async function install(page: Page, server: Server): Promise<void> {
  await page.route("**/api/v1/**", async (route: Route) => {
    if (!server.online) {
      await route.abort();
      return;
    }
    const request = route.request();
    const path = new URL(request.url()).pathname.replace("/api/v1", "");
    const decoded = decodeURIComponent(path);
    const profile = request.headers()["x-quantrule-profile"] ?? "default";

    for (const hold of server.holds ?? []) {
      if (hold.profile === profile && decoded.startsWith(hold.path)) {
        await hold.gate;
      }
    }

    if (path === "/version") {
      return route.fulfill({
        json: {
          product: "1.0.0",
          api: "quantrule.api/v1",
          image_digest: IMAGE,
          contracts: [],
        },
      });
    }
    if (path === "/health" || path === "/ready") {
      return route.fulfill({
        json: {
          v: "quantrule.api/v1",
          state: "healthy",
          services: [],
          queue_depth: 0,
          workers: 1,
          image_digest: IMAGE,
        },
      });
    }
    if (path === "/profiles") {
      return route.fulfill({
        json: server.profiles?.[profile as "default" | "alpha"] ?? PROFILES,
      });
    }
    if (path === "/overview") {
      return route.fulfill({ json: overview(profile) });
    }
    if (path === "/programme") {
      return route.fulfill({ json: programme(profile) });
    }
    if (decoded === "/inspect/candles") {
      return route.fulfill({ json: dataset(profile) });
    }
    if (path === "/catalog/datasets") {
      return route.fulfill({ json: [dataset(profile)] });
    }
    if (path === "/catalog/configs") {
      return route.fulfill({ json: [config(profile)] });
    }
    if (decoded.startsWith("/catalog/configs/")) {
      const configId = decoded.slice("/catalog/configs/".length);
      const owner =
        configId === "cfg_alpha"
          ? "alpha"
          : configId === "cfg_default"
            ? "default"
            : null;
      if (owner !== null) {
        return route.fulfill({ json: configDetail(owner) });
      }
    }
    if (path === "/catalog/packs") {
      return route.fulfill({ json: [] });
    }
    if (path === "/signals") {
      return route.fulfill({ json: [] });
    }
    if (path === "/runs") {
      return route.fulfill({
        json:
          profile === "alpha"
            ? [run(ALPHA_RUN, "cfg_alpha")]
            : [
                run(DEFAULT_RUN, "cfg_default"),
                run(DEFAULT_RUN_2, "cfg_default"),
              ],
      });
    }
    const archive = decoded.match(/^\/runs\/([^/]+)\/archive$/);
    if (archive !== null && request.method() === "POST") {
      const runId = archive[1]!;
      server.archives?.push({ id: runId, profile });
      return route.fulfill({
        json: run(runId, profile === "alpha" ? "cfg_alpha" : "cfg_default"),
      });
    }
    if (path === `/runs/${DEFAULT_RUN}`) {
      return route.fulfill({ json: detail(DEFAULT_RUN, "cfg_default") });
    }
    if (path === `/runs/${ALPHA_RUN}`) {
      return route.fulfill({ json: detail(ALPHA_RUN, "cfg_alpha") });
    }
    if (path === "/stages/runs") {
      return route.fulfill({
        json: [profile === "alpha" ? stage(ALPHA_STAGE) : stage(DEFAULT_STAGE)],
      });
    }
    if (path === "/research/runs") {
      return route.fulfill({ json: [researchSummary(profile)] });
    }
    if (path === "/research/baselines") {
      return route.fulfill({ json: [researchBaseline(profile)] });
    }
    if (path === "/research/invalidations") {
      return route.fulfill({ json: [researchInvalidation(profile)] });
    }
    if (path === "/research/validate" && request.method() === "POST") {
      return route.fulfill({
        json: researchValidation(request.postDataJSON() as { tier: string; partition: string }),
      });
    }
    if (path === "/inspect/coverage") {
      return route.fulfill({ json: COVERAGE });
    }
    if (path === "/operations") {
      return route.fulfill({ json: OPERATIONS });
    }
    const digest = decoded.match(/^\/runs\/([^/]+)\/digest$/);
    if (digest !== null && request.method() === "GET") {
      return route.fulfill({ json: runDigest(digest[1]!) });
    }
    if (path === "/simulation/runs") {
      if (profile === "alpha" && server.gate !== null) {
        await server.gate;
      }
      return route.fulfill({
        json: [
          profile === "alpha"
            ? summary("sim_alpha", "alpha premise")
            : summary("sim_default", "default premise"),
        ],
      });
    }
    return route.fulfill({
      status: 404,
      json: { error: { code: "test.unhandled", message: `unmocked ${path}` } },
    });
  });
}

test("a profile switch clears runs and simulations before the new read", async ({
  page,
}) => {
  let openGate!: () => void;
  const gate = new Promise<void>((resolve) => {
    openGate = resolve;
  });
  const server: Server = { online: true, gate };
  await install(page, server);
  await page.goto("/");

  await openScreen(page, "Simulation");
  await expect(page.getByText("default premise")).toBeVisible();

  await page.getByLabel("Active profile").selectOption("alpha");
  // The alpha response is held open, so a row still on screen would be stale.
  await expect(page.getByText("default premise")).toHaveCount(0);
  await expect(page.getByText("Loading simulation runs…")).toBeVisible();

  openGate();
  await expect(page.getByText("alpha premise")).toBeVisible();

  await openScreen(page, "Backtests");
  await expect(page.getByRole("row", { name: /dddddddd/ })).toBeVisible();
  await expect(page.getByText(/cccccccc/)).toHaveCount(0);
});

test("a profile switch clears the open config detail", async ({ page }) => {
  const server: Server = { online: true, gate: null };
  await install(page, server);
  await page.goto("/");

  await openScreen(page, "Configs");
  await expect(page.getByTestId("config-table")).toContainText(
    "default/run.json",
  );
  await page.getByTestId("config-detail-open").first().click();
  await expect(page.getByTestId("config-detail")).toContainText("cfg_default");

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByTestId("config-detail")).toHaveCount(0);
  await expect(page.getByTestId("config-table")).toContainText(
    "alpha/run.json",
  );
});

test("a profile switch clears and reloads stage rows", async ({ page }) => {
  const server: Server = { online: true, gate: null };
  await install(page, server);
  await page.goto("/");

  await openScreen(page, "Diagnostics");
  await page.getByRole("tab", { name: "Model" }).click();
  await expect(page.getByTestId("stage-table")).toContainText("111111");

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByTestId("stage-table")).toContainText("222222");
  await expect(page.getByTestId("stage-table")).not.toContainText("111111");
});

test("a profile switch clears and reloads research rows and registries", async ({
  page,
}) => {
  const server: Server = { online: true, gate: null };
  await install(page, server);
  await page.goto("/");

  await openScreen(page, "Research");
  await expect(page.getByTestId("research-table")).toContainText(
    "MODEL-DEFAULT-01",
  );
  await expect(page.getByTestId("baseline-table")).toContainText(
    "BASE-DEFAULT",
  );
  await expect(page.getByTestId("invalidation-list")).toContainText(
    "INV-DEFAULT",
  );

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByTestId("research-table")).toContainText(
    "MODEL-ALPHA-01",
  );
  await expect(page.getByTestId("research-table")).not.toContainText(
    "MODEL-DEFAULT-01",
  );
  await expect(page.getByTestId("baseline-table")).toContainText("BASE-ALPHA");
  await expect(page.getByTestId("baseline-table")).not.toContainText(
    "BASE-DEFAULT",
  );
  await expect(page.getByTestId("invalidation-list")).toContainText(
    "INV-ALPHA",
  );
  await expect(page.getByTestId("invalidation-list")).not.toContainText(
    "INV-DEFAULT",
  );
});

test("disconnection clears the open run detail", async ({ page }) => {
  const server: Server = { online: true, gate: null };
  await install(page, server);
  await page.goto("/");

  await openScreen(page, "Backtests");
  await page.getByRole("button", { name: `Open ${DEFAULT_RUN}` }).click();
  await expect(page.getByRole("heading", { name: "Run detail" })).toBeVisible();

  server.online = false;
  await openScreen(page, "Connection");
  await page.getByRole("button", { name: "Refresh" }).click();

  await openScreen(page, "Backtests");
  await expect(
    page.getByText("Disconnected. The run list is not shown."),
  ).toBeVisible();
  await expect(page.getByRole("heading", { name: "Run detail" })).toHaveCount(
    0,
  );
  await expect(page.getByRole("row", { name: /cccccccc/ })).toHaveCount(0);
});

test("a late overview response from the previous profile is dropped", async ({
  page,
}) => {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  const server: Server = {
    online: true,
    gate: null,
    holds: [{ path: "/overview", profile: "default", gate }],
  };
  await install(page, server);
  await page.goto("/");
  await expect(page.getByText("Loading the overview…")).toBeVisible();

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByTestId("overview-active")).toContainText("cfg_alpha");

  const stale = page.waitForResponse(
    (response) =>
      response.url().includes("/overview") &&
      response.request().headers()["x-quantrule-profile"] === "default",
  );
  release();
  await stale;
  await page.waitForTimeout(100);

  await expect(page.getByTestId("overview-active")).toContainText("cfg_alpha");
  await expect(page.getByTestId("overview-active")).not.toContainText(
    "cfg_default",
  );
  await expect(page.getByTestId("overview-data")).toContainText("alpha.csv");
  await expect(page.getByTestId("overview-data")).not.toContainText(
    "default.csv",
  );
});

test("a late programme response from the previous profile is dropped", async ({
  page,
}) => {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  const server: Server = {
    online: true,
    gate: null,
    holds: [{ path: "/programme", profile: "default", gate }],
  };
  await install(page, server);
  await page.goto("/");
  await openScreen(page, "Programme");
  await expect(page.getByText("Loading the programme…")).toBeVisible();

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByTestId("programme")).toContainText("alpha programme");

  const stale = page.waitForResponse(
    (response) =>
      response.url().includes("/programme") &&
      response.request().headers()["x-quantrule-profile"] === "default",
  );
  release();
  await stale;
  await page.waitForTimeout(100);

  await expect(page.getByTestId("programme")).toContainText("alpha programme");
  await expect(page.getByTestId("programme")).not.toContainText(
    "default programme",
  );
});

test("a late inspection from the previous profile is dropped", async ({
  page,
}) => {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  const server: Server = {
    online: true,
    gate: null,
    holds: [{ path: "/inspect/candles", profile: "default", gate }],
  };
  await install(page, server);
  await page.goto("/");
  await openScreen(page, "Inspect");
  await expect(page.getByLabel("Data version")).toHaveValue(DEFAULT_DATA);

  await page
    .locator("form.controls")
    .getByRole("button", { name: "Inspect" })
    .click();
  await expect(page.getByText("Inspecting…")).toBeVisible();

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByLabel("Data version")).toHaveValue(ALPHA_DATA);

  const stale = page.waitForResponse(
    (response) =>
      response.url().includes("/inspect/candles") &&
      response.request().headers()["x-quantrule-profile"] === "default",
  );
  release();
  await stale;
  await page.waitForTimeout(100);

  await expect(page.getByTestId("inspect-candles")).toHaveCount(0);
  await expect(page.getByText("default.csv")).toHaveCount(0);

  await page
    .locator("form.controls")
    .getByRole("button", { name: "Inspect" })
    .click();
  await expect(page.getByTestId("inspect-candles")).toContainText("alpha.csv");
});

test("a late config inspection from the previous profile is dropped", async ({
  page,
}) => {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  const server: Server = {
    online: true,
    gate: null,
    holds: [{ path: "/catalog/configs/cfg_default", profile: "default", gate }],
  };
  await install(page, server);
  await page.goto("/");
  await openScreen(page, "Configs");
  await expect(page.getByTestId("config-table")).toContainText(
    "default/run.json",
  );

  await page.getByTestId("config-inspect-open").first().click();
  await expect(
    page.getByText("Loading the configuration sections…"),
  ).toBeVisible();

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByTestId("config-table")).toContainText(
    "alpha/run.json",
  );
  await expect(page.getByTestId("config-inspect")).toHaveCount(0);

  const stale = page.waitForResponse(
    (response) =>
      response.url().includes("/catalog/configs/cfg_default") &&
      response.request().headers()["x-quantrule-profile"] === "default",
  );
  release();
  await stale;
  await page.waitForTimeout(100);

  await expect(page.getByTestId("config-inspect")).toHaveCount(0);
  await page.getByTestId("config-inspect-open").first().click();
  await expect(page.getByTestId("config-inspect")).toContainText("cfg_alpha");
});

test("a bulk archive stops when the profile changes", async ({ page }) => {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  const server: Server = {
    online: true,
    gate: null,
    archives: [],
    holds: [{ path: `/runs/${DEFAULT_RUN}/archive`, profile: "default", gate }],
  };
  await install(page, server);
  await page.goto("/");
  await openScreen(page, "Backtests");
  await expect(page.getByTestId("run-table")).toContainText("cccccccc");

  const firstArchive = page.waitForRequest(
    (request) =>
      request.url().includes("/archive") &&
      request.method() === "POST" &&
      request.headers()["x-quantrule-profile"] === "default",
  );
  await page.getByLabel("Select all rows").check();
  await page.getByRole("button", { name: "Archive selected" }).click();
  await firstArchive;

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByTestId("run-table")).toContainText("dddddddd");

  const stale = page.waitForResponse(
    (response) =>
      response.url().includes("/archive") &&
      response.request().headers()["x-quantrule-profile"] === "default",
  );
  release();
  await stale;
  await page.waitForTimeout(100);

  expect(server.archives).toHaveLength(1);
  expect(server.archives?.[0]?.profile).toBe("default");
  await expect(page.getByTestId("run-bulk")).toContainText("0 selected");
  await expect(page.getByTestId("run-table")).not.toContainText("cccccccc");
});

test("a late profile list from the previous scope is dropped", async ({
  page,
}) => {
  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  const server: Server = {
    online: true,
    gate: null,
    profiles: { default: PROFILES, alpha: [PROFILES[1]!] },
  };
  await install(page, server);
  await page.goto("/");
  await page.getByTestId("user-chip").click();
  await page.getByRole("tab", { name: "Research profiles" }).click();
  await expect(page.getByTestId("profile-table")).toContainText("Default");

  server.holds = [{ path: "/profiles", profile: "default", gate }];
  const refresh = page.waitForRequest(
    (request) =>
      request.url().endsWith("/api/v1/profiles") &&
      request.headers()["x-quantrule-profile"] === "default",
  );
  await page.getByTestId("profiles-refresh").click();
  await refresh;

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByTestId("profile-table")).toContainText("Alpha");
  await expect(page.getByTestId("profile-table")).not.toContainText("Default");

  release();
  await page.waitForTimeout(150);
  await expect(page.getByTestId("profile-table")).toContainText("Alpha");
  await expect(page.getByTestId("profile-table")).not.toContainText("Default");
});

test("a profile switch clears the research pre-registration form", async ({ page }) => {
  const server: Server = { online: true, gate: null };
  await install(page, server);
  await page.goto("/");

  await openScreen(page, "Research");
  await page.getByLabel("Hypothesis").fill("the default profile hypothesis");
  await page.getByLabel("Data version").fill(DATA);
  await page.getByLabel("Config id").fill("cfg_default");
  await page.getByLabel("Code commit").fill("c236539f");
  await page.getByLabel("Criterion 1 metric").selectOption("profit_factor");
  await page.getByLabel("Criterion 1 target").fill("0.9");
  await page.getByLabel("Criterion 1 unit").fill("ratio");
  await page.getByRole("button", { name: "Validate preflight" }).click();
  await expect(page.getByTestId("research-preflight")).toContainText("ready");

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByLabel("Hypothesis")).toHaveValue("");
  await expect(page.getByTestId("research-preflight")).not.toContainText("ready");
  await expect(page.getByTestId("research-preflight")).toContainText("Run the preflight");
});

test("a delayed research preflight is dropped after a profile switch", async ({
  page,
}) => {
  const server: Server = { online: true, gate: null };
  await install(page, server);
  await page.goto("/");

  await openScreen(page, "Research");
  await page.getByLabel("Hypothesis").fill("the default profile hypothesis");
  await page.getByLabel("Data version").fill(DATA);
  await page.getByLabel("Config id").fill("cfg_default");
  await page.getByLabel("Code commit").fill("c236539f");
  await page.getByLabel("Criterion 1 metric").selectOption("profit_factor");
  await page.getByLabel("Criterion 1 target").fill("0.9");
  await page.getByLabel("Criterion 1 unit").fill("ratio");

  let release!: () => void;
  const gate = new Promise<void>((resolve) => {
    release = resolve;
  });
  server.holds = [
    { path: "/research/validate", profile: "default", gate },
  ];
  const validateRequest = page.waitForRequest(
    (request) =>
      request.url().endsWith("/api/v1/research/validate") &&
      request.method() === "POST",
  );
  await page.getByRole("button", { name: "Validate preflight" }).click();
  await validateRequest;
  await expect(page.getByRole("button", { name: "Validating…" })).toBeVisible();

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByLabel("Hypothesis")).toHaveValue("");
  release();
  await page.waitForTimeout(100);
  await expect(page.getByTestId("research-preflight")).toContainText(
    "Run the preflight",
  );
  await expect(page.getByTestId("research-preflight")).not.toContainText("ready");
  await expect(page.getByTestId("research-coverage")).toHaveCount(0);
});

test("a profile switch returns the research artifacts screen to Packs", async ({ page }) => {
  const server: Server = { online: true, gate: null };
  await install(page, server);
  await page.goto("/");

  await openScreen(page, "Packs");
  await page.getByRole("tab", { name: "Signals" }).click();
  await expect(page.getByRole("tab", { name: "Signals" })).toHaveAttribute("aria-selected", "true");

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByRole("tab", { name: "Packs" })).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("tab", { name: "Signals" })).toHaveAttribute("aria-selected", "false");
});

test("a profile switch clears the operations verification state", async ({ page }) => {
  const server: Server = { online: true, gate: null };
  await install(page, server);
  await page.goto("/");

  await openScreen(page, "Operations");
  await page.getByLabel("Run id to verify").fill(DEFAULT_RUN);
  await page.getByRole("button", { name: "Verify digest" }).click();
  await expect(page.getByTestId("operations-verify-digest")).toBeVisible();

  await page.getByLabel("Active profile").selectOption("alpha");
  await expect(page.getByLabel("Run id to verify")).toHaveValue("");
  await expect(page.getByTestId("operations-verify-result")).toHaveCount(0);
});
