import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Page, Route } from "@playwright/test";
import { installFixture } from "./fixtures";

type Status = "draft" | "marking" | "reviewed" | "checked" | "decided";
type Origin = "human" | "oracle";
type Action = "entry" | "exit";
type Quality = "good" | "bad" | "neutral";
type Side = "long" | "short";
type DecisionKind = "test" | "refine" | "stop";

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "b".repeat(64);
const RUN_ID = "sim_682";
const CREATED_ID = "sim_created";
const STAMP = "2026-11-14T10:00:00Z";

const WINDOWS = [
  { index: 0, start: 0, end: 8, timeframe_secs: 900 },
  { index: 1, start: 100, end: 108, timeframe_secs: 900 },
];

interface WindowRow {
  index: number;
  start: number;
  end: number;
}

interface MarkRow {
  mark_id: string;
  chart: number;
  bar: number;
  marked_time_utc: string;
  action: Action;
  quality: Quality;
  side: Side;
  origin: Origin;
  note: string;
}

interface DecisionRow {
  decision: DecisionKind;
  note: string;
  decided_at_utc: string;
}

interface RunRow {
  sim_id: string;
  premise: string;
  bundle: string;
  inputs: string;
  seed: number;
  criteria: string;
  status: Status;
  windows: WindowRow[];
  marks: MarkRow[];
  decision: DecisionRow | null;
}

interface CreateBody {
  premise: string;
  bundle: string;
  inputs?: string;
  seed: number;
  criteria: string;
}

interface Server {
  run: RunRow | null;
  online: boolean;
  lockMarks: boolean;
  created: CreateBody | null;
  markPosts: number;
  oracleCalls: number;
  checkCalls: number;
  check: typeof CHECK | null;
  decisionCalls: number;
  exitLabBodies: Record<string, number>[];
  exitLabError: string | null;
  listQueries: URLSearchParams[];
  metaRows: boolean;
}

const CHECK = {
  inputs_digest: DATA,
  event: "signal.ema_pair_cross",
  event_code: 149,
  from: "2018-01-01",
  to: "2022-12-31",
  cost_bps: 6,
  control_mode: "event",
  events: 42,
  mean_net: 0.12,
  hit_rate: 0.57,
  control: 80,
  control_mean_net: 0.05,
  control_hit_rate: 0.51,
  positive_half_years: 4,
  passed: true,
  failures: [] as Array<{ code: string; side?: "long" | "short" | null }>,
  verdict: "survives",
  thresholds: { min_events: 30, min_positive_half_years: 3 },
  sides: [
    {
      side: "long",
      verdict: "survives",
      underpowered: false,
      filter: { atr_bucket: "ge1" },
      filtered: {
        n: 42,
        mean_net: 0.12,
        hit_rate: 0.57,
        half_years: [],
        positive_half_years: 4,
      },
      control: {
        n: 80,
        mean_net: 0.05,
        hit_rate: 0.51,
        half_years: [],
        positive_half_years: 2,
      },
    },
  ],
};

function seededRun(status: Status): RunRow {
  return {
    sim_id: RUN_ID,
    premise: "Higher lows into a confirmed level",
    bundle: DIGEST,
    inputs: "EMA stack and RSI zone",
    seed: 7,
    criteria: "min_events=30; mean net > 0; hit rate > 0.5; 3 of 5 half-years",
    status,
    windows: WINDOWS.map((window) => ({ ...window })),
    marks: [],
    decision: null,
  };
}

function summary(run: RunRow): Record<string, unknown> {
  return {
    sim_id: run.sim_id,
    premise: run.premise,
    status: run.status,
    windows: run.windows.length,
    marks: run.marks.filter((mark) => mark.origin === "human").length,
    bundle: run.bundle,
    marked_windows: new Set(run.marks.map((mark) => mark.chart)).size,
    archived_at: null,
    allowed_actions: actions(run),
  };
}

function actions(run: RunRow): string[] {
  return run.status === "decided"
    ? ["check"]
    : ["mark", "unmark", "oracle", "check", "decide"];
}

function detail(run: RunRow): Record<string, unknown> {
  return {
    sim_id: run.sim_id,
    premise: run.premise,
    status: run.status,
    bundle: run.bundle,
    inputs: run.inputs,
    inputs_digest: DATA,
    seed: run.seed,
    criteria: run.criteria,
    timeframe_secs: 900,
    counts: {
      windows: run.windows.length,
      marked_windows: new Set(run.marks.map((mark) => mark.chart)).size,
      human_marks: run.marks.filter((mark) => mark.origin === "human").length,
      oracle_marks: run.marks.filter((mark) => mark.origin === "oracle").length,
    },
    decision: run.decision,
    created_at: STAMP,
    allowed_actions: actions(run),
  };
}

function series(run: RunRow, chart: number): Record<string, unknown> {
  const base = 100 + chart * 10;
  const candles = Array.from({ length: 8 }, (_, bar) => ({
    bar,
    absolute_bar: chart * 100 + bar,
    time: `2026-11-14T10:0${bar}:00Z`,
    window_bar: bar,
    context: false,
    markable: true,
    open: base + bar,
    high: base + bar + 2,
    low: base + bar - 1,
    close: base + bar + 1,
    volume: (bar + 1) * 10,
  }));
  const closes = candles.map((candle) => candle.close);
  return {
    sim_id: run.sim_id,
    chart,
    timeframe_secs: 900,
    window_bars: 8,
    context_bars: 0,
    marking_start: chart * 100,
    marking_end: chart * 100 + 7,
    context_start: null,
    context_end: null,
    marking_offset: 0,
    window_bar_offset: 0,
    candles,
    ema_fast: closes,
    ema_mid: closes,
    ema_slow: closes,
    panel: { indicator_code: 2, values: [48, 52, 45, 60, 63, 58, 66, 70] },
    events: [],
    levels: [],
  };
}

function oracleMarks(run: RunRow): MarkRow[] {
  return [
    {
      mark_id: `${run.sim_id}-oracle-1`,
      chart: 0,
      bar: 2,
      marked_time_utc: STAMP,
      action: "entry",
      quality: "good",
      side: "long",
      origin: "oracle",
      note: "oracle: higher low into the level",
    },
    {
      mark_id: `${run.sim_id}-oracle-2`,
      chart: 0,
      bar: 5,
      marked_time_utc: STAMP,
      action: "exit",
      quality: "bad",
      side: "long",
      origin: "oracle",
      note: "oracle: exit before the level",
    },
  ];
}

async function shell(route: Route): Promise<boolean> {
  const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
  if (path === "/version") {
    await route.fulfill({
      json: { product: "1.0.0", api: "quantrule.api/v1", image_digest: DIGEST, contracts: [] },
    });
    return true;
  }
  if (path === "/health") {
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
      json: [
        { profile_id: "default", name: "Default", datasets: 1, runs: 0, simulations: 1 },
      ],
    });
    return true;
  }
  return false;
}

async function installServer(
  page: Page,
  initial: RunRow | null,
): Promise<Server> {
  const server: Server = {
    run: initial,
    online: true,
    lockMarks: false,
    created: null,
    markPosts: 0,
    oracleCalls: 0,
    checkCalls: 0,
    check: null,
    decisionCalls: 0,
    exitLabBodies: [],
    exitLabError: null,
    listQueries: [],
    metaRows: false,
  };

  await page.route("**/api/v1/**", async (route: Route) => {
    if (!server.online) {
      await route.fulfill({
        status: 503,
        json: { error: { code: "internal", message: "gateway is offline" } },
      });
      return;
    }
    if (await shell(route)) {
      return;
    }

    const request = route.request();
    const path = new URL(request.url()).pathname.replace("/api/v1", "");
    const run = server.run;

    if (path === "/simulation/runs" && request.method() === "GET") {
      server.listQueries.push(new URL(request.url()).searchParams);
      await route.fulfill({ json: run === null ? [] : [summary(run)] });
      return;
    }
    if (path === "/simulation/runs" && request.method() === "POST") {
      const body = request.postDataJSON() as CreateBody;
      server.created = body;
      server.run = {
        sim_id: CREATED_ID,
        ...body,
        inputs: body.inputs ?? "unspecified",
        status: "draft",
        windows: WINDOWS.map((window) => ({ ...window })),
        marks: [],
        decision: null,
      };
      await route.fulfill({ status: 201, json: { sim_id: CREATED_ID } });
      return;
    }

    if (run === null) {
      await route.fulfill({
        status: 404,
        json: { error: { code: "simulation.not_found", message: "unknown simulation" } },
      });
      return;
    }

    const base = `/simulation/runs/${encodeURIComponent(run.sim_id)}`;
    if (path === base && request.method() === "GET") {
      await route.fulfill({ json: detail(run) });
      return;
    }
    if (path === `${base}/windows` && request.method() === "POST") {
      await route.fulfill({ json: { windows: run.windows } });
      return;
    }
    if (path.startsWith(`${base}/windows/`) && path.endsWith("/series")) {
      const chart = Number(path.split("/").at(-2));
      await route.fulfill({ json: series(run, chart) });
      return;
    }
    if (path === `${base}/meta` && request.method() === "GET") {
      const origin = new URL(request.url()).searchParams.get("origin") ?? "human";
      await route.fulfill({
        json: {
          sim_id: run.sim_id,
          timeframe_secs: 900,
          horizon_bars: 20,
          min_cell: 30,
          origin,
          label_window: { from: "2018-01-01T00:00:00Z", to: "2019-12-31T23:59:59Z" },
          check_window: { from: "2020-01-01T00:00:00Z", to: "2022-12-31T23:59:59Z" },
          rows: server.metaRows
            ? [{
                chart: "w001",
                chart_index: 0,
                window_bar: 2,
                marked_time_utc: STAMP,
                bar: 2,
                side: "long",
                quality: "good",
                return_50: 0.0125,
                mfe_50: 1.5,
                mae_50: 0.5,
                ema_stack: 1,
                rsi_zone: 0,
                rsi: 55,
                atr_ratio: 1,
                adx: 22,
                close_position: 0.7,
                upper_wick: 0.2,
                lower_wick: 0.1,
                body_ratio: 0.7,
                atr_bucket: 1,
              }]
            : [],
          unmatched: 0,
          cells: [],
          candidate: null,
          check: null,
          claim: "descriptive context screen; no edge claim; the evaluation never feeds the signal path",
        },
      });
      return;
    }
    if (path === `${base}/review` && request.method() === "GET") {
      await route.fulfill({
        json: {
          sim_id: run.sim_id,
          cells: [
            { human: "good", oracle: "good", pairs: [] },
            { human: "good", oracle: "bad", pairs: [] },
            { human: "good", oracle: "neutral", pairs: [] },
            { human: "bad", oracle: "good", pairs: [] },
            { human: "bad", oracle: "bad", pairs: [] },
            { human: "bad", oracle: "neutral", pairs: [] },
            { human: "neutral", oracle: "good", pairs: [] },
            { human: "neutral", oracle: "bad", pairs: [] },
            { human: "neutral", oracle: "neutral", pairs: [] },
          ],
          matched: [],
          agreed: [],
          disagreed: [],
          human_only: [],
          oracle_only: [],
          windows: [],
        },
      });
      return;
    }
    if (path === `${base}/marks` && request.method() === "GET") {
      await route.fulfill({ json: { marks: run.marks } });
      return;
    }
    if (path === `${base}/marks` && request.method() === "POST") {
      server.markPosts += 1;
      if (run.status === "decided" || server.lockMarks) {
        await route.fulfill({
          status: 409,
          json: {
            error: { code: "simulation.locked", message: "marking is closed" },
          },
        });
        return;
      }
      const body = request.postDataJSON() as Omit<MarkRow, "mark_id" | "origin" | "marked_time_utc">;
      const mark: MarkRow = {
        ...body,
        mark_id: `m${server.markPosts}`,
        origin: "human",
        marked_time_utc: STAMP,
      };
      run.marks.push(mark);
      if (run.status === "draft") {
        run.status = "marking";
      }
      await route.fulfill({ status: 201, json: { mark_id: mark.mark_id } });
      return;
    }
    if (path.startsWith(`${base}/marks/`) && request.method() === "DELETE") {
      const markId = decodeURIComponent(path.split("/").at(-1) ?? "");
      run.marks = run.marks.filter((mark) => mark.mark_id !== markId);
      await route.fulfill({ status: 204 });
      return;
    }
    if (path === `${base}/oracle` && request.method() === "POST") {
      server.oracleCalls += 1;
      run.marks = [
        ...run.marks.filter((mark) => mark.origin === "human"),
        ...oracleMarks(run),
      ];
      if (run.status === "draft" || run.status === "marking") {
        run.status = "reviewed";
      }
      await route.fulfill({ json: { marks: run.marks } });
      return;
    }
    if (path === `${base}/check` && request.method() === "GET") {
      if (server.check === null) {
        await route.fulfill({
          status: 404,
          json: {
            error: { code: "simulation.check_absent", message: "the run has no stored check" },
          },
        });
        return;
      }
      await route.fulfill({ json: server.check });
      return;
    }
    if (path === `${base}/check` && request.method() === "POST") {
      server.checkCalls += 1;
      server.check = CHECK;
      if (run.status === "reviewed") {
        run.status = "checked";
      }
      await route.fulfill({ json: CHECK });
      return;
    }
    if (path === `${base}/exit-lab` && request.method() === "POST") {
      const body = request.postDataJSON() as Record<string, number>;
      server.exitLabBodies.push(body);
      if (server.exitLabError !== null) {
        await route.fulfill({
          status: 400,
          json: { error: { code: "simulation.mark_invalid", message: server.exitLabError } },
        });
        return;
      }
      await route.fulfill({
        json: {
          sim_id: run.sim_id,
          horizon_bars: body.horizon_bars,
          cost_bps: body.cost_bps,
          label_window: { from: "2024-01-01T00:00:00Z", to: "2024-01-02T00:00:00Z" },
          check_window: { from: "2024-01-03T00:00:00Z", to: "2024-01-04T00:00:00Z" },
          label_entries: 1,
          check_entries: 1,
          label_table: [
            { set: "label", side: "long", rule: "fixed_2r", n: 1, mean_return: 0.0123, hit_rate: 1, mean_captured: 0.4 },
          ],
          check_table: [
            { set: "check", side: "short", rule: "time", n: 1, mean_return: -0.004, hit_rate: 0, mean_captured: null },
          ],
          claim: "descriptive exit comparison; no edge claim",
        },
      });
      return;
    }
    if (path === `${base}/decision` && request.method() === "POST") {
      server.decisionCalls += 1;
      const body = request.postDataJSON() as { decision: DecisionKind; note: string };
      run.decision = {
        decision: body.decision,
        note: body.note,
        decided_at_utc: STAMP,
      };
      run.status = "decided";
      await route.fulfill({ status: 201, json: run.decision });
      return;
    }

    await route.fulfill({
      status: 404,
      json: { error: { code: "test.unhandled", message: `${path} is not fixtured` } },
    });
  });

  return server;
}

async function openSimulation(page: Page): Promise<void> {
  await page.goto("/");
  await openScreen(page, "Simulation");
  await expect(page.getByTestId("simulation-runs")).toBeVisible();
}

async function openRun(page: Page, run: RunRow): Promise<void> {
  await openSimulation(page);
  await page.getByRole("button", { name: `Open ${run.sim_id}` }).click();
  await expect(page.getByTestId("simulation-run")).toBeVisible();
}

async function markBarOne(page: Page, note: string): Promise<void> {
  await expect(page.getByTestId("simulation-chart")).toBeVisible();
  await page.getByTestId("chart-application").focus();
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowLeft");
  await page.getByTestId("mark-note").fill(note);
  await page.getByTestId("mark-class-1").click();
}

test("shows the meta panel and jumps from a meta row to its bar", async ({ page }) => {
  const run = seededRun("marking");
  const server = await installServer(page, run);
  server.metaRows = true;
  await openRun(page, run);
  await expect(page.getByTestId("simulation-meta")).toBeVisible();
  await expect(page.getByTestId("meta-timeframe")).toHaveText("TF 900s");
  await expect(page.getByTestId("meta-row-0")).toContainText("long");
  await expect(page.getByTestId("meta-row-0")).toContainText("bull");
  await expect(page.getByTestId("meta-row-0")).toContainText("middle");
  await expect(page.getByTestId("meta-row-0")).toContainText("ge1");
  await expect(page.getByTestId("meta-candidate")).toContainText("none");
  await page.getByTestId("meta-jump-0").click();
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 2");
});

test("creates a run and walks premise, mark, oracle, review, check, decision", async ({ page }) => {
  const server = await installServer(page, null);
  await openSimulation(page);
  await expect(page.getByTestId("simulation-empty")).toHaveText("No simulation runs.");
  await expect.poll(() => server.listQueries.at(-1)?.get("limit")).toBe("50");
  await page.getByLabel("Simulation limit").fill("20");
  await page.getByLabel("Simulation limit").press("Tab");
  await expect.poll(() => server.listQueries.at(-1)?.get("limit")).toBe("20");

  const premise = "Higher lows into a confirmed level";
  await page.getByTestId("sim-create-premise").fill(premise);
  await page.getByTestId("sim-create-bundle").fill(DIGEST);
  await page.getByTestId("sim-create-inputs").fill("EMA stack and RSI zone");
  await page.getByTestId("sim-create-seed").fill("7");
  await page.getByLabel("Minimum windows").fill("2");
  await page.getByLabel("Horizon bars").fill("60");
  const criteria = JSON.parse(
    (await page.getByTestId("sim-create-criteria").getAttribute("data-value")) ?? '""',
  ) as string;
  await expect(
    page.getByTestId("simulation-create").getByTestId("command-preview"),
  ).toContainText("quantrule simulation create");
  await page.getByTestId("sim-create-submit").click();

  await expect(page.getByTestId("sim-status")).toHaveText("draft");
  await expect(page.getByTestId("sim-run-meta")).toContainText(premise);
  await expect(page.getByTestId("simulation-chart")).toBeVisible();
  const download = page.waitForEvent("download");
  await page.getByTestId("chart-export").click();
  expect((await download).suggestedFilename()).toContain("window-");
  expect(server.created).toEqual({
    premise,
    bundle: DIGEST,
    inputs: "EMA stack and RSI zone",
    seed: 7,
    criteria,
  });

  await expect(page.getByTestId("sim-marks-empty")).toBeVisible();
  await expect(page.getByTestId("sim-check-empty")).toBeVisible();
  await expect(page.getByTestId("sim-review-empty")).toBeVisible();

  await markBarOne(page, "higher low into the level");
  await expect(page.getByTestId("sim-marks").locator("tbody tr")).toHaveCount(1);
  await expect(page.getByTestId("sim-marks")).toContainText("human");
  await expect(page.getByTestId("sim-review-human-total")).toHaveText("1");
  await expect(page.getByTestId("sim-review-oracle-total")).toHaveText("0");
  await expect(page.getByTestId("sim-review-waiting")).toBeVisible();

  await page.getByTestId("sim-oracle").click();
  await expect(page.getByTestId("sim-status")).toHaveText("reviewed");
  await expect(page.getByTestId("sim-marks").locator("tbody tr")).toHaveCount(3);
  await expect(page.getByTestId("sim-marks").locator('[data-origin="oracle"]')).toHaveCount(2);
  await expect(page.getByTestId("sim-review-oracle-total")).toHaveText("2");
  expect(server.oracleCalls).toBe(1);

  await page.getByTestId("sim-check-run").click();
  await expect(page.getByTestId("sim-status")).toHaveText("checked");
  await expect(page.getByTestId("sim-check-verdict")).toHaveText("survives");
  await expect(page.getByTestId("sim-check-passed")).toHaveText("All pre-registered thresholds met.");
  await expect(page.getByTestId("sim-check-table")).toContainText("42");
  await expect(page.getByTestId("sim-check-table")).toContainText("Minimum events");
  await expect(page.getByTestId("sim-check-side-long")).toContainText("survives");
  await expect(page.getByTestId("sim-check-side-verdict-long")).toHaveText("survives");
  expect(server.checkCalls).toBe(1);

  await page.getByTestId("sim-decision-test").check();
  await page
    .getByTestId("sim-decision")
    .getByLabel("Note")
    .fill("The boundary holds; send it to Strategy Research.");
  await page.getByTestId("sim-decision-submit").click();
  await page.getByTestId("sim-decision-confirm").getByRole("button", { name: "Confirm" }).click();

  await expect(page.getByTestId("sim-status")).toHaveText("decided");
  await expect(page.getByTestId("sim-decision-record")).toContainText("test");
  await expect(page.getByTestId("sim-decision-record")).toContainText(
    "The boundary holds",
  );
  await expect(page.getByTestId("sim-lock")).toBeVisible();
  await expect(page.getByTestId("mark-class-1")).toBeDisabled();
  await expect(page.getByTestId("mark-note")).toBeDisabled();
  expect(server.decisionCalls).toBe(1);

  const posts = server.markPosts;
  await page.getByTestId("chart-application").focus();
  await page.keyboard.press("1");
  await expect(page.getByTestId("sim-marks").locator("tbody tr")).toHaveCount(3);
  expect(server.markPosts).toBe(posts);
});

test("creates a run without optional inputs and sends the shell body", async ({ page }) => {
  const server = await installServer(page, null);
  await openSimulation(page);
  const bundle = "sha256:" + "d".repeat(64);
  await page.getByTestId("sim-create-premise").fill("a premise without inputs");
  await page.getByTestId("sim-create-bundle").fill(bundle);
  await page.getByTestId("sim-create-seed").fill("7");
  await page.getByLabel("Minimum windows").fill("2");
  const criteria = JSON.parse(
    (await page.getByTestId("sim-create-criteria").getAttribute("data-value")) ?? '""',
  ) as string;
  await expect(
    page.getByTestId("simulation-create").getByTestId("command-preview"),
  ).toContainText("quantrule simulation create");
  await page.getByTestId("sim-create-submit").click();

  await expect(page.getByTestId("sim-status")).toHaveText("draft");
  expect(server.created).toEqual({
    premise: "a premise without inputs",
    bundle,
    seed: 7,
    criteria,
  });
  expect(server.created).not.toHaveProperty("inputs");
  await expect(page.getByTestId("sim-run-meta")).toContainText("unspecified");
});

test("a decided run opens locked and refuses every mark", async ({ page }) => {
  const run = seededRun("decided");
  run.decision = {
    decision: "stop",
    note: "The pattern does not survive the check.",
    decided_at_utc: STAMP,
  };
  const server = await installServer(page, run);
  await openRun(page, run);

  await expect(page.getByTestId("sim-status")).toHaveText("decided");
  await expect(page.getByTestId("sim-lock")).toBeVisible();
  await expect(page.getByTestId("sim-decision-record")).toContainText("stop");
  await expect(page.getByTestId("sim-decision-submit")).toHaveCount(0);
  await expect(page.getByTestId("mark-class-1")).toBeDisabled();
  await expect(page.getByTestId("mark-undo")).toBeDisabled();

  await page.getByTestId("chart-application").focus();
  await page.keyboard.press("1");
  await page.getByTestId("mark-class-1").click({ force: true });
  await expect(page.getByTestId("sim-marks-empty")).toBeVisible();
  expect(server.markPosts).toBe(0);
});

test("a checked run opens with the stored check without rerunning", async ({ page }) => {
  const run = seededRun("checked");
  const server = await installServer(page, run);
  server.check = CHECK;
  await openRun(page, run);

  await expect(page.getByTestId("sim-check-table")).toBeVisible();
  await expect(page.getByTestId("sim-check-verdict")).toHaveText("survives");
  expect(server.checkCalls).toBe(0);
});

test("an underpowered check is not rendered as failed", async ({ page }) => {
  const run = seededRun("checked");
  const server = await installServer(page, run);
  server.check = {
    ...CHECK,
    verdict: "underpowered",
    passed: false,
    failures: [{ code: "too_few_events", side: "long" }],
    sides: [
      {
        ...CHECK.sides[0],
        verdict: "underpowered",
        underpowered: true,
      },
    ],
  };
  await openRun(page, run);

  await expect(page.getByTestId("sim-check-verdict")).toHaveText("underpowered");
  await expect(page.getByTestId("sim-check-passed")).toHaveText(
    "Thresholds not judged: the sample is underpowered.",
  );
  await expect(page.getByTestId("sim-check-failures")).toContainText(
    "long: fewer than 30 non-overlapping events",
  );
  await expect(page.getByTestId("sim-check-verdict")).not.toHaveText("failed");
  await expect(page.getByTestId("sim-check-side-verdict-long")).toHaveText("underpowered");
  expect(server.checkCalls).toBe(0);
});

test("a no_pattern check keeps the exact verdict", async ({ page }) => {
  const run = seededRun("checked");
  const server = await installServer(page, run);
  server.check = {
    ...CHECK,
    verdict: "no_pattern",
    passed: false,
    failures: [{ code: "mean_net_not_positive", side: "long" }],
    sides: [
      {
        ...CHECK.sides[0],
        verdict: "no_pattern",
        underpowered: false,
      },
    ],
  };
  await openRun(page, run);

  await expect(page.getByTestId("sim-check-verdict")).toHaveText("no_pattern");
  await expect(page.getByTestId("sim-check-verdict")).not.toHaveText("failed");
  await expect(page.getByTestId("sim-check-side-verdict-long")).toHaveText("no_pattern");
  await expect(page.getByTestId("sim-check-failures")).toContainText(
    "long: the filtered mean net is not positive",
  );
  expect(server.checkCalls).toBe(0);
});

test("simulation show renders created_at and counts", async ({ page }) => {
  const run = seededRun("marking");
  run.marks = [
    {
      mark_id: "loaded-human-1",
      chart: 0,
      bar: 2,
      marked_time_utc: STAMP,
      action: "entry",
      quality: "good",
      side: "long",
      origin: "human",
      note: "loaded from the server",
    },
  ];
  await installServer(page, run);
  await openRun(page, run);

  const meta = page.getByTestId("sim-run-meta");
  await expect(meta).toContainText("Created (UTC)");
  await expect(meta).toContainText("2026-11-14 10:00:00Z");
  await expect(meta.locator('[data-field="counts.windows"]')).toHaveText("2");
  await expect(meta.locator('[data-field="counts.marked_windows"]')).toHaveText("1");
  await expect(meta.locator('[data-field="counts.human_marks"]')).toHaveText("1");
  await expect(meta.locator('[data-field="counts.oracle_marks"]')).toHaveText("0");
});

test("records an explicit neutral mark with a note", async ({ page }) => {
  const run = seededRun("marking");
  const server = await installServer(page, run);
  await openRun(page, run);

  await page.getByTestId("chart-application").focus();
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowLeft");
  await page.getByTestId("mark-note").fill("no clear edge");
  await page.getByTestId("mark-action").selectOption("exit");
  await page.getByTestId("mark-quality").selectOption("neutral");
  await page.getByTestId("mark-side").selectOption("short");
  await page.getByTestId("mark-submit").click();

  await expect(page.getByTestId("sim-marks")).toContainText("Exit · Neutral · Short");
  await expect(page.getByTestId("sim-review-human-total")).toHaveText("1");
  expect(server.run?.marks).toHaveLength(1);
  expect(server.run?.marks[0]).toMatchObject({
    action: "exit",
    quality: "neutral",
    side: "short",
    note: "no clear edge",
  });
});

test("deletes a human mark loaded from the server", async ({ page }) => {
  const run = seededRun("marking");
  run.marks = [
    {
      mark_id: "loaded-human-1",
      chart: 0,
      bar: 2,
      marked_time_utc: STAMP,
      action: "entry",
      quality: "good",
      side: "long",
      origin: "human",
      note: "loaded from the server",
    },
  ];
  const server = await installServer(page, run);
  await openRun(page, run);

  await expect(page.getByTestId("sim-mark-loaded-human-1")).toBeVisible();
  await page.getByTestId("sim-mark-delete-loaded-human-1").click();
  await expect(
    page.getByTestId("sim-mark-delete-confirm").getByTestId("command-preview"),
  ).toContainText("quantrule simulation unmark");
  await page.getByTestId("sim-mark-delete-confirm").getByRole("button", { name: "Confirm" }).click();
  await expect(page.getByTestId("sim-mark-loaded-human-1")).toHaveCount(0);
  await expect(page.getByTestId("sim-marks-empty")).toBeVisible();
  expect(server.run?.marks).toHaveLength(0);
});

test("does not offer delete on an oracle mark", async ({ page }) => {
  const run = seededRun("reviewed");
  run.marks = oracleMarks(run);
  await installServer(page, run);
  await openRun(page, run);

  await expect(page.getByTestId(`sim-mark-${run.sim_id}-oracle-1`)).toBeVisible();
  await expect(
    page.getByTestId(`sim-mark-delete-${run.sim_id}-oracle-1`),
  ).toHaveCount(0);
});

test("a server-locked run refuses a mark and keeps the note", async ({ page }) => {
  const run = seededRun("marking");
  const server = await installServer(page, run);
  server.lockMarks = true;
  await openRun(page, run);

  await expect(page.getByTestId("simulation-chart")).toBeVisible();
  await page.getByTestId("chart-application").focus();
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowLeft");
  await page.getByTestId("mark-note").fill("this note must survive the refusal");
  await page.getByTestId("mark-class-1").click();

  await expect(page.getByTestId("mark-error")).toContainText("simulation.locked");
  await expect(page.getByTestId("mark-note")).toHaveValue(
    "this note must survive the refusal",
  );
  await expect(page.getByTestId("sim-marks-empty")).toBeVisible();
  expect(server.markPosts).toBe(1);
});

test("shows empty states for no windows, marks, and check", async ({ page }) => {
  const run = seededRun("draft");
  run.windows = [];
  await installServer(page, run);
  await openRun(page, run);

  await expect(page.getByTestId("sim-no-windows")).toBeVisible();
  await expect(page.getByTestId("sim-marks-empty")).toBeVisible();
  await expect(page.getByTestId("sim-check-empty")).toBeVisible();
  await expect(page.getByTestId("sim-review-empty")).toBeVisible();
  await expect(page.getByTestId("simulation-chart")).toHaveCount(0);
});

test("a deferred first detail cannot replace the selected second run", async ({ page }) => {
  const first = seededRun("draft");
  first.sim_id = "sim_a";
  first.premise = "premise A";
  const second = seededRun("draft");
  second.sim_id = "sim_b";
  second.premise = "premise B";
  let releaseFirst!: () => void;
  const firstGate = new Promise<void>((resolve) => {
    releaseFirst = resolve;
  });

  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      const decoded = decodeURIComponent(path);
      const method = route.request().method();
      if (decoded === "/simulation/runs" && method === "GET") {
        await route.fulfill({ json: [summary(first), summary(second)] });
        return true;
      }
      if (decoded === `/simulation/runs/${first.sim_id}` && method === "GET") {
        await firstGate;
        await route.fulfill({ json: detail(first) });
        return true;
      }
      if (decoded === `/simulation/runs/${second.sim_id}` && method === "GET") {
        await route.fulfill({ json: detail(second) });
        return true;
      }
      const run = decoded.startsWith(`/simulation/runs/${first.sim_id}/`)
        ? first
        : decoded.startsWith(`/simulation/runs/${second.sim_id}/`)
          ? second
          : null;
      if (run !== null && decoded.endsWith("/windows") && method === "POST") {
        await route.fulfill({ json: { windows: run.windows } });
        return true;
      }
      if (run !== null && decoded.includes("/windows/") && decoded.endsWith("/series")) {
        const chart = Number(decoded.split("/").at(-2));
        await route.fulfill({ json: series(run, chart) });
        return true;
      }
      if (run !== null && decoded.endsWith("/marks") && method === "GET") {
        await route.fulfill({ json: { marks: run.marks } });
        return true;
      }
      if (run !== null && decoded.endsWith("/check") && method === "GET") {
        await route.fulfill({
          status: 404,
          json: {
            error: { code: "simulation.check_absent", message: "the run has no stored check" },
          },
        });
        return true;
      }
      return false;
    },
  });

  await openSimulation(page);
  await page.getByRole("button", { name: `Open ${first.sim_id}` }).click();
  await expect(page.getByTestId("simulation-run")).toBeVisible();
  await page.getByTestId("sim-back").click();
  await page.getByRole("button", { name: `Open ${second.sim_id}` }).click();

  await expect(page.getByTestId("sim-status")).toHaveText("draft");
  await expect(page.getByTestId("sim-run-meta")).toContainText("premise B");
  await expect(page.getByTestId("sim-windows")).toContainText("W0");

  releaseFirst();
  await page.waitForTimeout(100);
  await expect(page.getByTestId("sim-run-meta")).toContainText("premise B");
  await expect(page.getByTestId("sim-run-meta")).not.toContainText("premise A");
  await expect(page.getByTestId("sim-windows")).toContainText("W0");
});

test("a disconnected gateway clears the simulation rows", async ({ page }) => {
  const run = seededRun("marking");
  const server = await installServer(page, run);
  await openSimulation(page);

  await expect(page.getByTestId("simulation-table")).toContainText(run.premise);
  server.online = false;
  await page.getByTestId("simulation-refresh").click();

  await expect(page.getByTestId("simulation-disconnected")).toBeVisible();
  await expect(page.getByTestId("simulation-table")).toHaveCount(0);
  await expect(page.getByText(run.premise)).toHaveCount(0);
  await expect(page.getByTestId("simulation-create")).toHaveCount(0);
});


test("runs the exit lab over the marks and sends the configured options", async ({ page }) => {
  const run = seededRun("marking");
  const server = await installServer(page, run);
  await openRun(page, run);

  const lab = page.getByTestId("simulation-exit-lab");
  await expect(lab).toContainText("descriptive · not evidence");
  await page.getByLabel("Exit lab horizon bars").fill("40");
  await page.getByLabel("Exit lab cost basis points").fill("2.5");
  await page.getByTestId("simulation-exit-lab-run").click();

  await expect(page.getByTestId("simulation-exit-lab-meta")).toContainText("40 bars");
  await expect(page.getByTestId("simulation-exit-lab-label")).toContainText("fixed_2r");
  await expect(page.getByTestId("simulation-exit-lab-check")).toContainText("time");
  await expect(lab).toContainText("descriptive exit comparison; no edge claim");
  expect(server.exitLabBodies).toEqual([{ horizon_bars: 40, target_atr: 2, stop_atr: 1, partial_atr: 1, cost_bps: 2.5 }]);
});

test("shows the exit-lab refusal without inventing a table", async ({ page }) => {
  const run = seededRun("marking");
  const server = await installServer(page, run);
  server.exitLabError = "the run has no selected windows; select windows before the exit lab";
  await openRun(page, run);

  await page.getByTestId("simulation-exit-lab-run").click();
  await expect(page.getByTestId("simulation-exit-lab-error")).toContainText("no selected windows");
  await expect(page.getByTestId("simulation-exit-lab-label")).toHaveCount(0);
});

test("a simulation route change opens the second run", async ({ page }) => {
  const first = seededRun("draft");
  first.sim_id = "sim_a";
  first.premise = "premise A";
  const second = seededRun("draft");
  second.sim_id = "sim_b";
  second.premise = "premise B";

  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      const decoded = decodeURIComponent(path);
      const method = route.request().method();
      if (decoded === "/simulation/runs" && method === "GET") {
        await route.fulfill({ json: [summary(first), summary(second)] });
        return true;
      }
      if (decoded === `/simulation/runs/${first.sim_id}` && method === "GET") {
        await route.fulfill({ json: detail(first) });
        return true;
      }
      if (decoded === `/simulation/runs/${second.sim_id}` && method === "GET") {
        await route.fulfill({ json: detail(second) });
        return true;
      }
      const run = decoded.startsWith(`/simulation/runs/${first.sim_id}/`)
        ? first
        : decoded.startsWith(`/simulation/runs/${second.sim_id}/`)
          ? second
          : null;
      if (run !== null && decoded.endsWith("/windows") && method === "POST") {
        await route.fulfill({ json: { windows: run.windows } });
        return true;
      }
      if (run !== null && decoded.includes("/windows/") && decoded.endsWith("/series")) {
        const chart = Number(decoded.split("/").at(-2));
        await route.fulfill({ json: series(run, chart) });
        return true;
      }
      if (run !== null && decoded.endsWith("/marks") && method === "GET") {
        await route.fulfill({ json: { marks: run.marks } });
        return true;
      }
      if (run !== null && decoded.endsWith("/check") && method === "GET") {
        await route.fulfill({
          status: 404,
          json: {
            error: { code: "simulation.check_absent", message: "the run has no stored check" },
          },
        });
        return true;
      }
      return false;
    },
  });

  await page.goto(`/#/simulation/${encodeURIComponent(first.sim_id)}`);
  await expect(page.getByTestId("sim-run-meta")).toContainText("premise A");

  await page.evaluate((id) => {
    window.location.hash = `#/simulation/${encodeURIComponent(id)}`;
  }, second.sim_id);
  await expect(page.getByTestId("sim-run-meta")).toContainText("premise B");
  await expect(page.getByTestId("sim-run-meta")).not.toContainText("premise A");
});
