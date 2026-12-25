import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Page, Route } from "@playwright/test";
import { installFixture } from "./fixtures";

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const RUN = "sha256:" + "b".repeat(64);
const ID = "MODEL-2026-11-17-01";

const MANIFEST = {
  schema: "quantrule.improvement-run/v3",
  improvement_id: ID,
  tier: "model",
  hypothesis: "the fixture hypothesis",
  created_utc: "2026-11-17T00:00:00Z",
  changed: "model",
  frozen: ["strategy", "portfolio"],
  partition: "model_dev",
  data_version: DATA,
  config_id: "cfg_abc",
  criteria_id: null,
  green_criteria: { return_target: 0.1 },
  holdout_access: "none",
  baseline: null,
  code_commit: "c236539f",
  seed: 0,
  command: "run submit",
  analytics: true,
};

function detail(state: "created" | "submitted" | "decided", decision: string | null = null) {
  return {
    improvement_id: ID,
    tier: "model",
    state,
    decision,
    decision_note: decision === null ? null : "the fixture decision",
    manifest: MANIFEST,
    pipeline_run_id: state === "created" ? null : RUN,
    canonical_digest: state === "decided" ? DIGEST : null,
    created_at: "2026-11-17T00:00:00Z",
    submitted_at: state === "created" ? null : "2026-11-17T00:05:00Z",
    decided_at: state === "decided" ? "2026-11-17T00:10:00Z" : null,
    allowed_actions:
      state === "created"
        ? ["submit", "compare"]
        : state === "submitted"
          ? ["decide", "compare"]
          : ["compare"],
  };
}

const BASELINE = {
  baseline_id: "MODEL-2026-11-04-04..05",
  tier: "model",
  model_version: "model:price-core@2026-12-25",
  run_id: "MODEL-2026-11-04-04..05",
  improvement_id: null,
  accepted_by: "Human",
  accepted_on: "2026-11-04",
  scope: "1m, 4 ATR over 20 bars",
  supersedes: null,
  created_at: "2026-11-04T00:00:00Z",
};

const INVALIDATION = {
  invalidation_id: "INVALIDATION-2026-11-10-01",
  date: "2026-11-10",
  commit: "worktree",
  removed: "MODEL-2026-11-10-01",
  reason: "the fixture tombstone",
  superseded_by: null,
  created_at: "2026-11-10T00:00:00Z",
};

function validation(body: { tier: string; partition: string; green_criteria: unknown }) {
  const valid = body.partition.startsWith(body.tier);
  return {
    valid,
    tier: body.tier,
    partition: body.partition,
    holdout_access: body.partition === "portfolio_holdout" ? "final" : "none",
    config_from: "2018-01-01",
    config_to: "2020-12-31",
    dataset_first_bar: 1_704_067_200,
    dataset_last_bar: 1_704_067_320,
    fee_rate: 0,
    slippage_bps: 1.5,
    checks: [
      { id: "config", passed: true, message: null },
      { id: "coupled", passed: true, message: null },
      {
        id: "partition",
        passed: valid,
        message: valid ? null : `partition ${body.partition} belongs to another tier`,
      },
      {
        id: "manifest",
        passed: valid,
        message: valid ? null : `partition ${body.partition} belongs to another tier`,
      },
    ],
  };
}

const COVERAGE = {
  data_version: DATA,
  first_bar: 1_704_067_200,
  last_bar: 1_704_067_320,
  timeframes: [
    { timeframe: "1m", bars: 3, partial_buckets: 0, gaps: 0, missing: 0, coverage_share: 1, first_bar: 1_704_067_200, last_bar: 1_704_067_320 },
  ],
  partitions: [],
  holdout_covered: false,
  excluded_2023: false,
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

async function mockResearch(page: Page): Promise<void> {
  let state: "created" | "submitted" | "decided" = "created";
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const path = decodeURIComponent(new URL(request.url()).pathname).replace("/api/v1", "");
    if (path === "/research/runs" && request.method() === "GET") {
      return route.fulfill({
        json: [
          {
            improvement_id: ID,
            tier: "model",
            state,
            decision: state === "decided" ? "accepted" : null,
            created_at: "2026-11-17T00:00:00Z",
            submitted_at: state === "created" ? null : "2026-11-17T00:05:00Z",
            decided_at: state === "decided" ? "2026-11-17T00:10:00Z" : null,
            archived_at: null,
            allowed_actions: ["submit", "compare", "archive"],
          },
        ],
      });
    }
    if (path === "/research/runs" && request.method() === "POST") {
      return route.fulfill({ status: 201, json: detail("created") });
    }
    if (path === "/research/validate" && request.method() === "POST") {
      return route.fulfill({ json: validation(request.postDataJSON()) });
    }
    if (path === "/inspect/coverage" && request.method() === "GET") {
      return route.fulfill({ json: COVERAGE });
    }
    if (path === `/research/runs/${ID}` && request.method() === "GET") {
      return route.fulfill({ json: detail(state, state === "decided" ? "accepted" : null) });
    }
    if (path === `/research/runs/${ID}/submit` && request.method() === "POST") {
      state = "submitted";
      return route.fulfill({ status: 202, json: detail("submitted") });
    }
    if (path === `/research/runs/${ID}/compare` && request.method() === "GET") {
      return route.fulfill({
        json: {
          improvement_id: ID,
          tier: "model",
          candidate_run_id: RUN,
          baseline_id: BASELINE.baseline_id,
          candidate_digest: DIGEST,
          baseline_digest: null,
          rows: [{ metric: "1m.coverage_share", candidate: 1, baseline: null, delta: null }],
          criteria_note: null,
          criteria: [
            { metric: "1m.coverage_share", operator: "gte", target: 0.9, observed: 1, passed: true, reason: null, unit: "ratio" },
          ],
          note: "the baseline has no pipeline run; baseline metrics are unavailable",
        },
      });
    }
    if (path === `/runs/${RUN}/email` && request.method() === "POST") {
      return route.fulfill({
        json: {
          sent: true,
          recipient: "operator@quantrule.test",
          email_id: "email-1",
          sent_at: "2026-12-06T12:00:00Z",
          reason: null,
          message_bytes: 4096,
          attachments: [{
            name: "run-report.pdf",
            kind: "run_report_pdf",
            content_type: "application/pdf",
            bytes: 2048,
            sha256: DIGEST,
            included: true,
            reason: null,
          }],
        },
      });
    }
    if (path === `/research/runs/${ID}/decision` && request.method() === "POST") {
      state = "decided";
      return route.fulfill({ json: detail("decided", "accepted") });
    }
    if (path === "/research/baselines" && request.method() === "GET") {
      return route.fulfill({ json: [BASELINE] });
    }
    if (path === "/research/baselines/model" && request.method() === "GET") {
      return route.fulfill({ json: BASELINE });
    }
    if (path === "/research/invalidations" && request.method() === "GET") {
      return route.fulfill({ json: [INVALIDATION] });
    }
    return route.fulfill({ status: 404, json: {} });
  });
}

test("pre-registers, submits, compares, and decides explicitly", async ({ page }) => {
  await mockResearch(page);
  await page.goto("/");
  await openScreen(page, "Research");

  await expect(page.getByText(/An improvement run is a coupled pipeline run/)).toBeVisible();
  await expect(page.getByText(/An accepted decision needs a succeeded pipeline run/)).toBeVisible();
  await expect(page.getByText(/Seeded historical baselines have no pipeline run/)).toBeVisible();

  await page.getByLabel("Hypothesis").fill("the fixture hypothesis");
  await page.getByLabel("Data version").fill(DATA);
  await page.getByLabel("Config id").fill("cfg_abc");
  await page.getByLabel("Code commit").fill("c236539f");
  await page.getByLabel("Criterion 1 metric").selectOption("profit_factor");
  await page.getByLabel("Criterion 1 target").fill("0.9");
  await page.getByLabel("Criterion 1 unit").fill("ratio");
  await expect(page.getByTestId("research-create")).toContainText("Advanced options");
  await expect(
    page.getByTestId("research-create").getByTestId("command-preview"),
  ).toContainText("quantrule research create");
  await page.getByRole("button", { name: "Validate preflight" }).click();
  await expect(page.getByTestId("research-preflight-checks")).toContainText("config");
  await expect(page.getByTestId("research-preflight-checks")).toContainText("pass");
  await expect(page.getByTestId("research-preflight")).toContainText("ready");
  await expect(page.getByTestId("research-coverage")).toContainText("1m");
  await page.getByRole("button", { name: "Create pre-registration" }).click();

  await expect(page.getByTestId("research-table")).toContainText(ID);
  await expect(page.getByTestId("research-detail")).toContainText("created");
  await page.getByRole("button", { name: "Submit pipeline run" }).click();
  await expect(page.getByTestId("research-detail")).toContainText("submitted");

  await page.getByRole("button", { name: "Compare with baseline" }).click();
  await expect(page.getByTestId("research-compare")).toContainText("1m.coverage_share");
  await expect(page.getByTestId("research-criteria")).toContainText("1m.coverage_share");
  await expect(page.getByTestId("research-criteria")).toContainText("pass");
  const compareMeta = page.getByTestId("research-compare-meta");
  await expect(compareMeta).toContainText(RUN);
  await expect(compareMeta).toContainText(BASELINE.baseline_id);
  await expect(compareMeta).toContainText(DIGEST);
  await expect(
    compareMeta.locator('[data-field="baseline_digest"]'),
  ).toHaveAttribute("data-value", "null");

  const email = page.getByTestId("report-email");
  await expect(email).toBeVisible();
  await email.getByRole("button", { name: "Email report to me" }).click();
  await expect(page.getByTestId("report-email-status")).toContainText(
    "Accepted by the mail transport for operator@quantrule.test",
  );

  const decide = page.getByTestId("research-decide");
  await expect(decide.getByLabel("Decision")).toHaveValue("");
  await expect(page.getByRole("button", { name: "Record decision" })).toBeDisabled();
  await decide.getByLabel("Decision").selectOption("accepted");
  await decide.getByLabel("Note").fill("the fixture passed");
  await expect(decide.getByText(/Accepting this result appends a baseline/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Record decision" })).toBeDisabled();
  await decide.getByLabel("Confirm consequence (accepted only)").check();
  await page.getByRole("button", { name: "Record decision" }).click();
  await expect(page.getByTestId("research-detail")).toContainText("decided");
  await expect(page.getByTestId("research-detail")).toContainText("accepted");
});

test("the research form offers and selects model_confirmation", async ({ page }) => {
  await mockResearch(page);
  await page.goto("/");
  await openScreen(page, "Research");

  const partition = page.getByLabel("Partition");
  await expect(partition).toContainText("model_confirmation");
  await partition.selectOption("model_confirmation");
  await expect(partition).toHaveValue("model_confirmation");
  await expect(
    page.getByTestId("research-create").getByTestId("command-preview"),
  ).toContainText("--partition model_confirmation");
});

test("defaults the research list to the shell limit", async ({ page }) => {
  const queries: URLSearchParams[] = [];
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/research/runs" && route.request().method() === "GET") {
        queries.push(new URL(route.request().url()).searchParams);
        await route.fulfill({ json: [] });
        return true;
      }
      if (path === "/research/baselines" || path === "/research/invalidations") {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Research");

  await expect(page.getByLabel("Research limit")).toHaveValue("50");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("50");
  await page.getByLabel("Research limit").fill("20");
  await page.getByLabel("Research limit").press("Tab");
  await expect(page.getByLabel("Research limit")).toHaveValue("20");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("20");
});

test("reads the seeded baseline limitation and the invalidation tombstone", async ({ page }) => {
  await mockResearch(page);
  await page.goto("/");
  await openScreen(page, "Research");

  await expect(page.getByTestId("baseline-table")).toContainText("MODEL-2026-11-04-04..05");
  await expect(page.getByTestId("baseline-table")).toContainText("model:price-core@2026-12-25");
  await page.getByRole("button", { name: "Show model" }).first().click();
  await expect(page.getByTestId("baseline-detail")).toContainText("1m, 4 ATR");
  await expect(page.getByTestId("baseline-detail")).toContainText("model:price-core@2026-12-25");
  await expect(page.getByTestId("invalidation-list")).toContainText("INVALIDATION-2026-11-10-01");
});

test("archives and erases from the server-owned action list", async ({ page }) => {
  let archived = false;
  let erased = false;
  const mutations: string[] = [];
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      const method = route.request().method();
      if (path === "/research/runs" && method === "GET") {
        await route.fulfill({
          json: erased
            ? []
            : [
                {
                  improvement_id: ID,
                  tier: "model",
                  state: "submitted",
                  decision: null,
                  created_at: "2026-11-17T00:00:00Z",
                  submitted_at: "2026-11-17T00:05:00Z",
                  decided_at: null,
                  archived_at: archived ? "2026-11-17T00:20:00Z" : null,
                  allowed_actions: archived ? ["erase"] : ["archive", "compare"],
                },
              ],
        });
        return true;
      }
      if (path === "/research/baselines" || path === "/research/invalidations") {
        await route.fulfill({ json: [] });
        return true;
      }
      if (path === `/research/runs/${ID}` && method === "GET") {
        await route.fulfill({ json: detail("submitted") });
        return true;
      }
      if (path === `/research/runs/${ID}/archive` && method === "POST") {
        mutations.push("archive");
        archived = true;
        await route.fulfill({ json: { improvement_id: ID } });
        return true;
      }
      if (path === `/research/runs/${ID}` && method === "DELETE") {
        mutations.push("erase");
        erased = true;
        await route.fulfill({ json: { improvement_id: ID } });
        return true;
      }
      return false;
    },
  });
  await page.goto("/");
  await openScreen(page, "Research");
  await page.getByTestId("research-table").getByRole("button", { name: "Open" }).click();

  await expect(page.getByTestId("research-detail")).toBeVisible();
  await page.getByTestId("research-archive").click();
  const archiveConfirm = page.getByTestId("research-archive-confirm");
  await expect(archiveConfirm.getByTestId("command-preview")).toContainText(
    `quantrule history archive --kind research --id ${ID}`,
  );
  await archiveConfirm.getByRole("button", { name: "Archive" }).click();
  await expect.poll(() => archived).toBe(true);
  await expect(page.getByTestId("research-erase")).toBeVisible();
  await page.getByTestId("research-erase").click();
  await expect(page.getByTestId("research-erase-dialog")).toBeVisible();
  await page.getByTestId("research-erase-dialog").getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByTestId("research-erase-dialog")).not.toBeVisible();
  expect(mutations).toEqual(["archive"]);
  await page.getByTestId("research-erase").click();
  await expect(page.getByTestId("research-erase-dialog")).toBeVisible();
  await expect(page.getByTestId("research-confirm-erase")).toBeDisabled();
  await page.getByTestId("research-confirm-input").fill(ID);
  await expect(
    page.getByTestId("research-erase-dialog").getByTestId("command-preview"),
  ).toContainText(`quantrule history erase --kind research --id ${ID} --confirm ${ID}`);
  await page.getByTestId("research-confirm-erase").click();
  await expect.poll(() => erased).toBe(true);
  expect(mutations).toEqual(["archive", "erase"]);
});

test("blocks a wrong partition and requires the holdout confirmation", async ({ page }) => {
  await mockResearch(page);
  await page.goto("/");
  await openScreen(page, "Research");

  await page.getByLabel("Hypothesis").fill("the fixture hypothesis");
  await page.getByLabel("Data version").fill(DATA);
  await page.getByLabel("Config id").fill("cfg_abc");
  await page.getByLabel("Code commit").fill("c236539f");
  await page.getByLabel("Criterion 1 metric").selectOption("profit_factor");
  await page.getByLabel("Criterion 1 target").fill("0.9");
  const form = page.getByTestId("research-create");
  await form.getByLabel("Partition").selectOption("strategy_dev");
  await page.getByRole("button", { name: "Validate preflight" }).click();
  await expect(page.getByTestId("research-preflight")).toContainText("blocked");
  await expect(page.getByTestId("research-preflight-checks")).toContainText(
    "belongs to another tier",
  );
  await expect(page.getByRole("button", { name: "Create pre-registration" })).toBeDisabled();

  await form.getByLabel("Tier").selectOption("portfolio");
  await form.getByLabel("Criteria id").fill("criteria_abc");
  await form.getByLabel("Partition").selectOption("portfolio_holdout");
  await page.getByRole("button", { name: "Validate preflight" }).click();
  await expect(page.getByTestId("research-preflight")).toContainText(
    "Confirm the one-shot portfolio holdout",
  );
  await expect(page.getByRole("button", { name: "Create pre-registration" })).toBeDisabled();
  await form.getByLabel("Confirm one-shot holdout").check();
  await page.getByRole("button", { name: "Validate preflight" }).click();
  await expect(page.getByTestId("research-preflight")).toContainText("ready");
  await expect(page.getByRole("button", { name: "Create pre-registration" })).toBeEnabled();
});

test("a cold-linked improvement run fetches its detail once", async ({ page }) => {
  let detailGets = 0;
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      const method = route.request().method();
      if (path === "/research/runs" && method === "GET") {
        await route.fulfill({ json: [] });
        return true;
      }
      if (path === `/research/runs/${ID}` && method === "GET") {
        detailGets += 1;
        await route.fulfill({ json: detail("submitted") });
        return true;
      }
      if (path === "/research/baselines" || path === "/research/invalidations") {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto(`/#/research/${encodeURIComponent(ID)}`);
  await expect(page.getByTestId("research-detail")).toContainText("submitted");
  await expect.poll(() => detailGets).toBe(1);
  await page.waitForTimeout(100);
  expect(detailGets).toBe(1);
});

test("a route query change updates the research filters and queries", async ({ page }) => {
  const queries: URLSearchParams[] = [];
  await installFixture(page, {
    routes: async (rawPath, route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/research/runs" && route.request().method() === "GET") {
        queries.push(new URL(route.request().url()).searchParams);
        await route.fulfill({ json: [] });
        return true;
      }
      if (path === "/research/baselines" || path === "/research/invalidations") {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto("/#/research?tier=model&state=submitted&limit=20");
  await expect(page.getByLabel("Research tier filter")).toHaveValue("model");
  await expect(page.getByLabel("Research state filter")).toHaveValue("submitted");
  await expect(page.getByLabel("Research limit")).toHaveValue("20");
  await expect.poll(() => queries.at(-1)?.get("tier")).toBe("model");
  await expect.poll(() => queries.at(-1)?.get("state")).toBe("submitted");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("20");

  await page.evaluate(() => {
    window.location.hash = "#/research?tier=strategy&state=created&limit=10";
  });
  await expect(page.getByLabel("Research tier filter")).toHaveValue("strategy");
  await expect(page.getByLabel("Research state filter")).toHaveValue("created");
  await expect(page.getByLabel("Research limit")).toHaveValue("10");
  await expect.poll(() => queries.at(-1)?.get("tier")).toBe("strategy");
  await expect.poll(() => queries.at(-1)?.get("limit")).toBe("10");
});
