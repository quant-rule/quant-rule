import { expect, test } from "@playwright/test";
import { createHash } from "node:crypto";
import { openScreen } from "./navigation";
import type { Page, Route } from "@playwright/test";
import { installFixture } from "./fixtures";

export type Status = "draft" | "marking" | "reviewed" | "checked" | "decided";
export type Origin = "human" | "oracle";
export type Action = "entry" | "exit";
export type Quality = "good" | "bad" | "neutral";
export type Side = "long" | "short";
export type DecisionKind = "test" | "refine" | "stop";

export const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "b".repeat(64);
const RUN_ID = "sim_682";
const CREATED_ID = "sim_created";
export const STAMP = "2026-11-14T10:00:00Z";
export const REVIEW_PDF = Buffer.from("%PDF-1.7\nsimulation review browser fixture\n");
const REVIEW_PDF_SHA256 = `sha256:${createHash("sha256").update(REVIEW_PDF).digest("hex")}`;

const WINDOWS = [
  { index: 0, start: 0, end: 8, timeframe_secs: 900 },
  { index: 1, start: 100, end: 108, timeframe_secs: 900 },
];

interface WindowRow {
  index: number;
  start: number;
  end: number;
}

export interface MarkRow {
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

export interface RunRow {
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

export interface Server {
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
  emailCalls: number;
  emailPreviewCalls: number;
}

export const CHECK = {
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

export function seededRun(status: Status): RunRow {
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

export function summary(run: RunRow): Record<string, unknown> {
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

export function detail(run: RunRow): Record<string, unknown> {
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

export function series(run: RunRow, chart: number): Record<string, unknown> {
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

export function oracleMarks(run: RunRow): MarkRow[] {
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

function buildReview(run: RunRow): Record<string, unknown> {
  const human = run.marks.filter((mark) => mark.origin === "human");
  const oracle = run.marks.filter((mark) => mark.origin === "oracle");
  const key = (mark: MarkRow) =>
    `${mark.chart}:${mark.bar}:${mark.action}:${mark.side}`;
  const remaining = [...oracle];
  const matched: Array<Record<string, unknown>> = [];
  const humanOnly: MarkRow[] = [];
  for (const mark of human) {
    const index = remaining.findIndex((candidate) => key(candidate) === key(mark));
    if (index < 0) {
      humanOnly.push(mark);
      continue;
    }
    const [other] = remaining.splice(index, 1);
    if (other === undefined) {
      humanOnly.push(mark);
      continue;
    }
    matched.push({
      chart: mark.chart,
      bar: mark.bar,
      action: mark.action,
      side: mark.side,
      human: mark,
      oracle: other,
      agree: mark.quality === other.quality,
    });
  }
  const oracleOnly = remaining;
  const agreed = matched.filter((pair) => pair.agree === true);
  const disagreed = matched.filter((pair) => pair.agree !== true);
  const qualities: readonly Quality[] = ["good", "bad", "neutral"];
  const cells = qualities.flatMap((humanQuality) =>
    qualities.map((oracleQuality) => ({
      human: humanQuality,
      oracle: oracleQuality,
      pairs: matched.filter(
        (pair) =>
          (pair.human as MarkRow).quality === humanQuality &&
          (pair.oracle as MarkRow).quality === oracleQuality,
      ),
    })),
  );
  const charts = [
    ...new Set([
      ...run.windows.map((window) => window.index),
      ...run.marks.map((mark) => mark.chart),
    ]),
  ].sort((left, right) => left - right);
  const windows = charts.map((chart) => ({
    chart,
    human: human.filter((mark) => mark.chart === chart).length,
    oracle: oracle.filter((mark) => mark.chart === chart).length,
    matched: matched.filter((pair) => pair.chart === chart).length,
    agreed: agreed.filter((pair) => pair.chart === chart).length,
    disagreed: disagreed.filter((pair) => pair.chart === chart).length,
    humanOnly: humanOnly.filter((mark) => mark.chart === chart).length,
    oracleOnly: oracleOnly.filter((mark) => mark.chart === chart).length,
  }));
  return {
    sim_id: run.sim_id,
    cells,
    matched,
    agreed,
    disagreed,
    human_only: humanOnly,
    oracle_only: oracleOnly,
    windows,
  };
}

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
      json: [
        { profile_id: "default", name: "Default", datasets: 1, runs: 0, simulations: 1 },
      ],
    });
    return true;
  }
  return false;
}

export async function installServer(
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
    emailCalls: 0,
    emailPreviewCalls: 0,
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
    if (path === `${base}/review.pdf` && request.method() === "GET") {
      await route.fulfill({
        status: 200,
        headers: {
          "content-type": "application/pdf",
          "content-disposition": 'attachment; filename="simulation-review.pdf"',
          "x-quantrule-document-schema": "quantrule.simulation-review-document/v1",
          "x-quantrule-renderer-version": "quantrule.pdf-renderer/v1",
          "x-quantrule-document-sha256": REVIEW_PDF_SHA256,
        },
        body: REVIEW_PDF,
      });
      return;
    }
    if (path === `${base}/email/preview` && request.method() === "GET") {
      server.emailPreviewCalls += 1;
      await route.fulfill({
        json: {
          document_kind: "simulation_review",
          source_id: run.sim_id,
          baseline_id: null,
          recipient: "operator@quantrule.test",
          subject: `QuantRule simulation review ${run.sim_id}`,
          body_text: "Simulation review fixture body.",
          message_bytes: 2048,
          attachments: [{
            name: "simulation-review.pdf",
            kind: "simulation_review_pdf",
            content_type: "application/pdf",
            bytes: REVIEW_PDF.length,
            sha256: REVIEW_PDF_SHA256.slice(7),
            included: true,
            reason: null,
          }],
          already_sent: server.emailCalls > 0,
        },
      });
      return;
    }
    if (path === `${base}/email` && request.method() === "POST") {
      server.emailCalls += 1;
      const first = server.emailCalls === 1;
      await route.fulfill({
        json: {
          sent: first,
          recipient: "operator@quantrule.test",
          email_id: first ? "email-sim-1" : null,
          sent_at: first ? "2026-12-06T12:00:00Z" : null,
          reason: first ? null : "already_sent",
          message_bytes: first ? 2048 : null,
          attachments: first ? [{
            name: "simulation-review.pdf",
            kind: "simulation_review_pdf",
            content_type: "application/pdf",
            bytes: REVIEW_PDF.length,
            sha256: REVIEW_PDF_SHA256.slice(7),
            included: true,
            reason: null,
          }] : [],
        },
      });
      return;
    }
    if (path === `${base}/review` && request.method() === "GET") {
      await route.fulfill({ json: buildReview(run) });
      return;
    }
    if (path === `${base}/marks` && request.method() === "GET") {
      const origin = new URL(request.url()).searchParams.get("origin");
      const marks =
        origin === null || origin === "all"
          ? run.marks
          : run.marks.filter((mark) => mark.origin === origin);
      await route.fulfill({ json: { marks } });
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

export async function openSimulation(page: Page): Promise<void> {
  await page.goto("/");
  await openScreen(page, "Simulation");
  await expect(page.getByTestId("simulation-runs")).toBeVisible();
}

export async function openRun(page: Page, run: RunRow): Promise<void> {
  await openSimulation(page);
  await page.getByRole("button", { name: `Open ${run.sim_id}` }).click();
  await expect(page.getByTestId("simulation-run")).toBeVisible();
}

export async function markBarOne(page: Page, note: string): Promise<void> {
  await expect(page.getByTestId("simulation-chart")).toBeVisible();
  await page.getByTestId("chart-application").focus();
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowLeft");
  await page.getByTestId("mark-note").fill(note);
  await page.getByTestId("mark-class-1").click();
}

