import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import type { Page, Route } from "@playwright/test";
import { createHash } from "node:crypto";

const DIGEST = "sha256:" + "a".repeat(64);
const FROZEN = "sha256:" + "f".repeat(64);
const RUN = "sha256:" + "b".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const CONFIG = "sha256:" + "d".repeat(64);
const IMAGE = "sha256:" + "e".repeat(64);
const PREVIOUS = "sha256:" + "9".repeat(64);
const ARTIFACT_BODY = "{\"ok\":true}\n";
const ARTIFACT = "sha256:" + createHash("sha256").update(ARTIFACT_BODY).digest("hex");
const ARTIFACT_BYTES = Buffer.byteLength(ARTIFACT_BODY);

const PROVENANCE = {
  data_version: DATA,
  config_hash: CONFIG,
  model_version: "M1.0",
  image_digest: IMAGE,
};

function actions(status: string): string[] {
  if (status === "queued" || status === "running") {
    return ["cancel"];
  }
  return status === "succeeded" ? ["fetch"] : [];
}

function list(status: string) {
  return [
    {
      run_id: RUN,
      status,
      config_id: "cfg_abc",
      data_version: DATA,
      submitted_at: "2026-11-13T12:00:00Z",
      elapsed_ms: 1_200,
      allowed_actions: actions(status),
    },
  ];
}

function detail(status: string) {
  return {
    run_id: RUN,
    status,
    owner: "default",
    config_id: "cfg_abc",
    stages: [
      { name: "data", state: status === "failed" ? "failed" : "done", elapsed_ms: 1_200 },
      { name: "model", state: status === "failed" ? "skipped" : "done", elapsed_ms: 2_400 },
      { name: "backtest", state: status === "failed" ? "pending" : "done", elapsed_ms: 3_600 },
      { name: "evidence", state: status === "failed" ? "pending" : "done", elapsed_ms: 120 },
    ],
    model_artifact_id: FROZEN,
    provenance: PROVENANCE,
    artifacts: [{ name: "results.json", bytes: ARTIFACT_BYTES, sha256: ARTIFACT }],
    digest: status === "succeeded" ? DIGEST : null,
    error: status === "failed" ? "data stage failed" : null,
    allowed_actions: actions(status),
  };
}

function trades() {
  return {
    run_id: RUN,
    status: "succeeded",
    available: true,
    note: null,
    total: 1,
    limit: 100,
    trades: [{
      trade_id: 1,
      side: "long",
      quantity: 2,
      entry_bar: 10,
      entry_time: "2023-11-14T22:13:20Z",
      entry_price: 100,
      exit_bar: 20,
      exit_time: "2023-11-14T22:28:20Z",
      exit_price: 110,
      gross_pnl: 20,
      execution_fees: 1,
      commission: 2,
      funding: 0.5,
      net_pnl: 16.5,
      return_fraction: 0.00165,
      hold_bars: 10,
      exit_reason: "target",
    }],
  };
}

function comparison() {
  return {
    candidate_run_id: RUN,
    baseline_run_id: "sha256:" + "9".repeat(64),
    candidate_status: "succeeded",
    baseline_status: "succeeded",
    available: true,
    note: null,
    rows: [
      { metric: "total_return", candidate: 0.02, baseline: 0.01, delta: 0.01, direction: "higher" },
      { metric: "max_drawdown", candidate: 0.01, baseline: 0.02, delta: -0.01, direction: "lower" },
    ],
  };
}

function equity() {
  return {
    run_id: RUN,
    status: "succeeded",
    available: true,
    note: null,
    points: [
      { date: "2023-11-14T22:13:20Z", cash: 9000, position_value: 1000, equity: 10000, peak_equity: 10000, drawdown: 0 },
      { date: "2023-11-15T22:13:20Z", cash: 9200, position_value: 1100, equity: 10300, peak_equity: 10300, drawdown: 0 },
    ],
  };
}

function report(status: string) {
  const succeeded = status === "succeeded";
  return {
    run_id: RUN,
    status,
    data_version: DATA,
    config_hash: CONFIG,
    model_artifact_id: FROZEN,
    digest: succeeded ? DIGEST : null,
    available: succeeded,
    note: succeeded ? null : `the run is ${status}`,
    metrics: succeeded
      ? {
          initial_cash: 10_000,
          final_equity: 10_200,
          total_return: 0.02,
          realized_pnl: 200,
          unrealized_pnl: 0,
          gross_pnl: 210,
          net_pnl: 200,
          execution_fees: 5,
          commission: 5,
          funding_paid: 0,
          funding_received: 0,
          max_drawdown: 0.01,
          max_drawdown_duration_bars: 3,
          trades: 2,
          wins: 1,
          losses: 1,
          win_rate: 0.5,
          profit_factor: 2,
          average_trade: 100,
          average_hold_bars: 4,
          exposure: 0.5,
          halted: false,
          monthly_returns: [{ year: 2026, month: 12, return_fraction: 0.02 }],
        }
      : null,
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
      json: [{ profile_id: "default", name: "Default", datasets: 1, runs: 1, simulations: 0 }],
    });
    return true;
  }
  return false;
}

async function mockDetail(
  page: Page,
  status: string,
  artifactBody = ARTIFACT_BODY,
  lineage = true,
  recordActions?: string[],
): Promise<void> {
  const annotations: Array<Record<string, unknown>> = [];
  let emailCalls = 0;
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const request = route.request();
    const path = decodeURIComponent(new URL(request.url()).pathname).replace("/api/v1", "");
    if (path === "/runs") {
      const url = new URL(request.url());
      if (url.searchParams.get("status") === "succeeded") {
        return route.fulfill({
          json: [
            ...list(status),
            {
              ...list(status)[0],
              run_id: PREVIOUS,
              submitted_at: "2026-11-12T12:00:00Z",
            },
          ],
        });
      }
      return route.fulfill({ json: list(status) });
    }
    if (path === "/catalog/datasets") {
      return route.fulfill({
        json: [{
          data_version: DATA,
          name: "candles.csv",
          candles: 3,
          first_bar: 1_704_067_200,
          last_bar: 1_704_067_320,
          bytes: 96,
        }],
      });
    }
    if (path === "/catalog/configs") {
      return route.fulfill({
        json: [{
          config_id: "cfg_abc",
          name: "run",
          origin: "repository",
          valid: true,
          message: null,
          config_hash: CONFIG,
        }],
      });
    }
    if (path === `/runs/${RUN}/analysis`) {
      return route.fulfill({
        json: {
          schema: "quantrule.analysis/v1",
          run_id: RUN,
          status: "succeeded",
          available: false,
          note: "no_trades",
          source_digest: null,
          sources: [],
          period: { from: null, to: null, days: 0, observations: 0 },
          assumptions: {
            risk_free_rate: 0,
            confidence: 0.95,
            bootstrap_resamples: 5000,
            monte_carlo_paths: 0,
            seed: 0,
            periods_per_year: null,
            benchmark_basis: "none",
            regime_rule: "none",
          },
          metrics: [],
          checks: [],
          monthly_returns: [],
          yearly_returns: [],
          regimes: [],
        },
      });
    }
    if (path === `/catalog/configs/cfg_abc`) {
      return route.fulfill({
        json: {
          summary: {
            config_id: "cfg_abc",
            name: "run",
            origin: "repository",
            valid: true,
            message: null,
            config_hash: CONFIG,
          },
          created_at: "2026-11-13T12:00:00Z",
          run: null,
          data: null,
          model: null,
          execution: null,
          portfolio: null,
          strategy: null,
          references: [],
        },
      });
    }
    if (path === `/runs/${RUN}/annotations`) {
      if (request.method() === "POST") {
        const body = request.postDataJSON() as { note?: string; tags?: string[] };
        const row = {
          run_id: RUN,
          version: annotations.length + 1,
          owner: "default",
          note: body.note ?? "",
          tags: body.tags ?? [],
          created_at: "2026-12-02T00:00:00Z",
        };
        annotations.unshift(row);
        return route.fulfill({ status: 201, json: row });
      }
      return route.fulfill({ json: { run_id: RUN, versions: annotations } });
    }
    if (path === `/runs/${RUN}/lineage`) {
      if (!lineage) {
        return route.fulfill({
          status: 404,
          json: {
            v: "quantrule.api/v1",
            error: {
              code: "run.lineage_not_found",
              message: `run ${RUN} has no recorded lineage`,
            },
          },
        });
      }
      return route.fulfill({
        json: {
          run_id: RUN,
          references: [
            { kind: "model_artifact", id: FROZEN, hash: FROZEN },
            {
              kind: "strategy_pack",
              id: "sha256:" + "1".repeat(64),
              hash: "sha256:" + "1".repeat(64),
              pack: {
                kind: "strategy",
                name: "compression-fade-5m",
                version: "1.0.0",
                owner: "operator",
                state: "frozen",
              },
            },
            { kind: "signal_artifact", id: "sha256:" + "2".repeat(64), hash: "sha256:" + "2".repeat(64) },
          ],
          recorded_at: "2026-11-22T00:05:00Z",
        },
      });
    }
    if (path === `/runs/${RUN}/digest`) {
      return route.fulfill({ json: { run_id: RUN, digest: DIGEST } });
    }
    if (path === `/runs/${RUN}/report`) {
      return route.fulfill({ json: report(status) });
    }
    if (path === `/runs/${RUN}/email` && request.method() === "POST") {
      emailCalls += 1;
      return route.fulfill({
        json: {
          sent: emailCalls === 1,
          recipient: "operator@quantrule.test",
          email_id: emailCalls === 1 ? "email-1" : null,
          sent_at: emailCalls === 1 ? "2026-12-06T12:00:00Z" : null,
          reason: emailCalls === 1 ? null : "already_sent",
          message_bytes: emailCalls === 1 ? 4096 : null,
          attachments: emailCalls === 1
            ? [
                {
                  name: "run-report.pdf",
                  kind: "run_report_pdf",
                  content_type: "application/pdf",
                  bytes: 2048,
                  sha256: DIGEST,
                  included: true,
                  reason: null,
                },
                {
                  name: "config/run.json",
                  kind: "config_file",
                  content_type: "application/json",
                  bytes: 128,
                  sha256: CONFIG,
                  included: true,
                  reason: null,
                },
                {
                  name: "results-extra.bin",
                  kind: "run_artifact",
                  content_type: "application/octet-stream",
                  bytes: 4096,
                  sha256: DATA,
                  included: false,
                  reason: "message_cap",
                },
                {
                  name: "delivery-manifest.json",
                  kind: "delivery_manifest",
                  content_type: "application/json",
                  bytes: 256,
                  sha256: DATA,
                  included: true,
                  reason: null,
                },
              ]
            : [],
        },
      });
    }
    if (path === `/runs/${RUN}/email/preview` && request.method() === "GET") {
      return route.fulfill({
        json: {
          document_kind: "run_report",
          source_id: RUN,
          baseline_id: null,
          recipient: "operator@quantrule.test",
          subject: `QuantRule run ${RUN} succeeded`,
          body_text: "QuantRule run fixture body.",
          message_bytes: 4096,
          already_sent: emailCalls > 0,
          attachments: [
            {
              name: "run-report.pdf",
              kind: "run_report_pdf",
              content_type: "application/pdf",
              bytes: 2048,
              sha256: DIGEST,
              included: true,
              reason: null,
            },
            {
              name: "results-extra.bin",
              kind: "run_artifact",
              content_type: "application/octet-stream",
              bytes: 4096,
              sha256: DATA,
              included: false,
              reason: "message_cap",
            },
          ],
        },
      });
    }
    if (path === `/runs/${RUN}/trades`) {
      return route.fulfill({ json: trades() });
    }
    if (path === `/runs/${RUN}/equity`) {
      return route.fulfill({ json: equity() });
    }
    if (path === `/runs/${RUN}/compare`) {
      return route.fulfill({ json: comparison() });
    }
    if (path === `/runs/${RUN}/artifacts/results.json`) {
      return route.fulfill({
        status: 200,
        headers: { "content-type": "application/octet-stream" },
        body: Buffer.from(artifactBody),
      });
    }
    if (path.startsWith("/runs/") && request.method() === "GET") {
      const value = detail(status);
      if (recordActions !== undefined) {
        value.allowed_actions = recordActions;
      }
      return route.fulfill({ json: value });
    }
    return route.fulfill({ status: 500, json: {} });
  });
}

async function openDetail(
  page: Page,
  status: string,
  artifactBody = ARTIFACT_BODY,
  lineage = true,
  recordActions?: string[],
): Promise<void> {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: {
        writeText: async (text: string) => {
          (window as unknown as { copied: string }).copied = text;
        },
      },
    });
  });
  await mockDetail(page, status, artifactBody, lineage, recordActions);
  await page.goto("/");
  await openScreen(page, "Backtests");
  await page.getByRole("button", { name: `Open ${RUN}` }).click();
  await expect(page.getByRole("heading", { name: "Run detail" })).toBeVisible();
}

test("renders stages, provenance, artifacts, and copies the digest", async ({ page }) => {
  await openDetail(page, "succeeded");

  const timeline = page.getByTestId("run-timeline");
  await expect(timeline).toBeVisible();
  await expect(timeline).toContainText("data");
  await expect(timeline).toContainText("done");
  await expect(timeline).toContainText("1.2s");
  await expect(timeline).not.toContainText("%");
  await expect(page.locator('[data-field="stages[0].name"]')).toHaveText("data");
  await expect(page.locator('[data-field="stages[3].name"]')).toHaveText("evidence");
  await expect(page.locator('[data-field="provenance.model_version"]')).toHaveText("M1.0");
  await expect(page.getByText("Frozen model artifact")).toBeVisible();
  await expect(page.getByText("diagnostic input")).toBeVisible();
  await expect(page.locator('[data-field="provenance.image_digest"]')).toHaveText(IMAGE);
  await expect(page.getByText("Canonical digest")).toBeVisible();
  await expect(page.locator('[data-field="digest"]')).toHaveText(DIGEST);
  await expect(page.locator('[data-field="artifacts[0].name"]')).toHaveText("results.json");
  await expect(page.locator('[data-field="artifacts[0].bytes"]')).toHaveText("12 B");

  await page.getByRole("button", { name: "Copy canonical digest" }).click();
  await expect(page.getByText("Copied")).toBeVisible();
  expect(
    await page.evaluate(() => (window as unknown as { copied: string }).copied),
  ).toBe(DIGEST);
});

test("keeps the shared research context visible across every run tab", async ({ page }) => {
  await openDetail(page, "succeeded");
  const context = page.getByTestId("run-context");
  await expect(context).toBeVisible();
  await expect(context).toContainText("cfg_abc");
  await expect(context).toContainText("M1.0");
  for (const tab of ["Report", "Analysis", "Charts", "Trades", "Equity", "Compare", "Record"]) {
    await page.getByRole("tab", { name: tab }).click();
    await expect(context).toBeVisible();
    await expect(context).toContainText("cfg_abc");
    await expect(context).toContainText("M1.0");
  }
});

test("keeps raw JSON behind a closed disclosure", async ({ page }) => {
  await openDetail(page, "succeeded");
  const raw = page.locator("details.raw-json").first();
  await expect(raw).toBeVisible();
  expect(await raw.evaluate((element) => (element as HTMLDetailsElement).open)).toBe(false);
  await raw.locator("summary").click();
  expect(await raw.evaluate((element) => (element as HTMLDetailsElement).open)).toBe(true);
});

test("a failed run shows its recorded artifacts but offers no downloads", async ({ page }) => {
  await openDetail(page, "failed");

  await expect(page.locator('[data-field="error"]')).toHaveText("data stage failed");
  await expect(page.locator('[data-field="artifacts[0].name"]')).toHaveText("results.json");
  await expect(page.getByRole("heading", { name: "Artifact downloads" })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Download results.json" })).toHaveCount(0);
  await expect(page.getByTestId("run-verify")).toHaveCount(0);
});

test("verify reads the recorded digest", async ({ page }) => {
  await openDetail(page, "succeeded");

  await page.getByRole("button", { name: "Verify canonical digest" }).click();
  await expect(page.getByText("matches the digest above")).toBeVisible();
});

test("download offers an artifact that matches the record", async ({ page }) => {
  await openDetail(page, "succeeded");

  const pending = page.waitForEvent("download");
  await page.getByRole("button", { name: "Download results.json" }).click();
  const download = await pending;
  expect(download.suggestedFilename()).toBe("results.json");
  await expect(page.getByText("results.json matched the record and was saved.")).toBeVisible();
});

test("a substituted artifact is refused", async ({ page }) => {
  await openDetail(page, "succeeded", "{\"ok\":false}\n");

  await page.getByRole("button", { name: "Download results.json" }).click();
  await expect(page.getByRole("alert")).toContainText("does not match the run record");
  await expect(page.getByText(/matched the record and was saved/)).toHaveCount(0);
});

test("a succeeded run whose record withholds fetch offers no download", async ({ page }) => {
  await openDetail(page, "succeeded", ARTIFACT_BODY, true, []);

  await expect(page.locator('[data-field="digest"]')).toHaveText(DIGEST);
  await expect(page.getByRole("heading", { name: "Artifact downloads" })).toHaveCount(0);
  await expect(page.getByTestId("run-fetch")).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Download results.json" })).toHaveCount(0);
});

test("the lineage block shows the recorded references", async ({ page }) => {
  await openDetail(page, "succeeded");

  const lineage = page.getByTestId("run-lineage");
  await expect(lineage).toContainText("model_artifact");
  await expect(lineage).toContainText("strategy_pack");
  await expect(lineage).toContainText("compression-fade-5m");
  await expect(lineage).toContainText("signal_artifact");
  await expect(lineage).toContainText("recorded references");
});

test("a run without lineage shows the same refusal as the shell", async ({ page }) => {
  await openDetail(page, "succeeded", ARTIFACT_BODY, false);

  await expect(page.getByRole("alert")).toContainText("run.lineage_not_found");
  await expect(page.getByText("Run detail")).toBeVisible();
});

test("opens a run from a direct hash link", async ({ page }) => {
  await mockDetail(page, "succeeded");
  await page.goto(`/#/runs/${encodeURIComponent(RUN)}`);
  await expect(page.getByRole("heading", { name: "Run detail" })).toBeVisible();
  await expect(page.locator('[data-field="digest"]')).toHaveText(DIGEST);
});


test("renders the published portfolio report without downloading", async ({ page }) => {
  await openDetail(page, "succeeded");
  await page.getByTestId("run-report-open").click();
  await expect(page.getByTestId("run-report")).toBeVisible();
  await expect(page.locator('[data-field="metrics.total_return"]')).toHaveText("2.00%");
  await expect(page.locator('[data-field="metrics.profit_factor"]')).toHaveText("2");
  await expect(page.locator('[data-field="metrics.exposure"]')).toHaveText("50.00%");
  await expect(page.getByTestId("run-report-monthly")).toContainText("2026-12");
  await expect(page.locator('[data-field="report.image_digest"]')).toHaveText(
    `Image digest ${IMAGE}`,
  );
  await expect(page.locator('[data-field="report.image_digest"]')).not.toContainText(DIGEST);
});

test("emails the published report once", async ({ page }) => {
  await openDetail(page, "succeeded");
  await page.getByTestId("run-report-open").click();
  const email = page.getByTestId("report-email");
  await email.getByRole("button", { name: "Email report to me" }).click();
  await expect(page.getByTestId("report-email-status")).toContainText(
    "Accepted by the mail transport for operator@quantrule.test",
  );
  await expect(page.getByTestId("report-email-attachment-counts")).toHaveText(
    "3 included · 1 omitted · 4 considered",
  );
  await expect(page.getByTestId("report-email-attachment-table")).toContainText("Omitted");
  await expect(page.getByTestId("report-email-attachment-table")).toContainText(
    "Message size cap (message_cap)",
  );
  await email.getByRole("button", { name: "Email report to me" }).click();
  await expect(page.getByTestId("report-email-status")).toContainText(
    "Already accepted; no new message sent to operator@quantrule.test",
  );
  await expect(page.getByTestId("report-email-receipt")).toContainText(
    "This response does not include its attachment list.",
  );
  await expect(page.getByTestId("report-email-attachment-table")).toHaveCount(0);
});

test("previews the email before sending it", async ({ page }) => {
  await openDetail(page, "succeeded");
  await page.getByTestId("run-report-open").click();
  await page.getByTestId("run-email-preview").click();
  const dialog = page.getByTestId("report-email-preview-dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText("Email preview");
  await expect(dialog).toContainText("Not sent");
  await expect(page.getByTestId("email-preview-recipient")).toHaveText("operator@quantrule.test");
  await expect(page.getByTestId("email-preview-attachment-counts")).toHaveText(
    "1 included · 1 omitted · 2 considered",
  );
  await expect(page.getByTestId("email-preview-attachments")).toContainText("Message size cap");
  await page.getByTestId("email-preview-send").click();
  await expect(page.getByTestId("report-email-status")).toContainText(
    "Accepted by the mail transport for operator@quantrule.test",
  );
  await expect(dialog).not.toBeVisible();
});

test("renders a deterministic chart and opens a trade's evidence", async ({ page }) => {
  await openDetail(page, "succeeded");
  await page.getByTestId("run-report-open").click();
  const chart = page.getByTestId("run-chart");
  await expect(chart).toBeVisible();
  await expect(page.getByTestId("run-report-lead")).toContainText("Published results, costs and assumptions lead");
  const equity = page.getByTestId("run-chart-equity");
  const first = await equity.getAttribute("d");
  expect(first?.startsWith("M")).toBe(true);
  expect(first).not.toContain("NaN");

  await page.getByTestId("run-record-open").click();
  await page.getByTestId("run-report-open").click();
  expect(await page.getByTestId("run-chart-equity").getAttribute("d")).toBe(first);

  await page.getByTestId("run-chart-marker-1-entry").click({ force: true });
  const detail = page.getByTestId("run-chart-trade-detail");
  await expect(detail).toContainText("Trade 1");
  await expect(detail).toContainText("entry bar 10");
  await expect(detail).toContainText("target");
  await page.getByTestId("run-chart-marker-1-exit").focus();
  await page.keyboard.press("Enter");
  await expect(detail).toContainText("exit bar 20");

  const download = page.waitForEvent("download");
  await page.getByTestId("run-chart-export").click();
  expect((await download).suggestedFilename()).toContain(".svg");
});

test("shows an empty chart when the equity series is unavailable", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    if (await shell(route)) {
      return;
    }
    const path = decodeURIComponent(new URL(route.request().url()).pathname).replace("/api/v1", "");
    if (path === "/runs") {
      return route.fulfill({ json: list("succeeded") });
    }
    if (path === `/runs/${RUN}`) {
      return route.fulfill({ json: detail("succeeded") });
    }
    if (path === `/runs/${RUN}/equity`) {
      return route.fulfill({
        json: {
          run_id: RUN,
          status: "succeeded",
          available: false,
          note: "the run publishes no equity",
          points: [],
        },
      });
    }
    if (path === `/runs/${RUN}/trades`) {
      return route.fulfill({ json: trades() });
    }
    return route.fulfill({ status: 500, json: {} });
  });
  await page.goto("/");
  await openScreen(page, "Backtests");
  await page.getByRole("button", { name: `Open ${RUN}` }).click();
  await page.getByTestId("run-report-open").click();
  await expect(page.getByTestId("run-chart-note")).toContainText("no equity");
  await expect(page.getByTestId("run-chart-svg")).toHaveCount(0);
});

test("a non-succeeded run report is unavailable with a note", async ({ page }) => {
  await openDetail(page, "running");
  await page.getByTestId("run-report-open").click();
  await expect(page.getByTestId("run-report-note")).toContainText("the run is running");
  await expect(page.getByTestId("run-report-metrics")).toHaveCount(0);
});


test("renders the published trades and equity without downloading", async ({ page }) => {
  await openDetail(page, "succeeded");
  await page.getByTestId("run-trades-open").click();
  await expect(page.getByTestId("run-trades")).toBeVisible();
  await expect(page.getByTestId("run-trades-table")).toContainText("target");
  await expect(page.locator('[data-field="trades.1.trade_id"]')).toHaveText("1");
  await page.getByTestId("run-equity-open").click();
  await expect(page.getByTestId("run-equity")).toBeVisible();
  await expect(page.getByTestId("run-equity-table")).toContainText("2023-11-15");
  await expect(page.locator('[data-field="points.1.date"]')).toHaveText("2023-11-15T22:13:20Z");
});

test("bounds the trades input at the contract max and disables a truncated CSV export", async ({
  page,
}) => {
  await openDetail(page, "succeeded");
  await page.route("**/api/v1/runs/*/trades*", async (route) => {
    const url = new URL(route.request().url());
    await route.fulfill({
      json: {
        ...trades(),
        total: 1001,
        limit: Number(url.searchParams.get("limit") ?? "100"),
      },
    });
  });
  await page.getByTestId("run-trades-open").click();
  await expect(page.getByTestId("run-trades-limit")).toHaveAttribute("max", "1000");
  await expect(page.getByTestId("run-trades-export")).toBeDisabled();
  const warning = page.getByTestId("run-trades-export-limit");
  await expect(warning).toContainText("1001");
  await expect(warning).toContainText("1000");
  await expect(page.getByTestId("run-trades-count")).toContainText("1000 of 1001");
});


test("compares the candidate with a baseline run", async ({ page }) => {
  await openDetail(page, "succeeded");
  await page.getByTestId("run-compare-open").click();
  await page.getByTestId("run-compare-open").click();
  await expect(page.getByTestId("run-compare-context")).toContainText("Comparability");
  await page.getByTestId("run-compare-baseline").fill("sha256:" + "9".repeat(64));
  await page.getByTestId("run-compare-submit").click();
  await expect(page.getByTestId("run-compare-context")).toContainText("Comparability");
  await expect(page.getByTestId("run-compare-table")).toContainText("total_return");
  await expect(page.locator('[data-field="rows.total_return.candidate"]')).toHaveText("2.00%");
  await expect(page.getByTestId("run-compare-table")).toContainText("higher");
});

test("exports the published report as Markdown and CSV", async ({ page }) => {
  await openDetail(page, "succeeded");
  await page.getByTestId("run-report-open").click();
  const markdown = page.waitForEvent("download");
  await page.getByRole("button", { name: "Markdown", exact: true }).click();
  expect((await markdown).suggestedFilename()).toContain("report.md");
  const csv = page.waitForEvent("download");
  await page.getByRole("button", { name: "CSV", exact: true }).click();
  expect((await csv).suggestedFilename()).toContain("report.csv");
});

test("prefills a new run from the current run", async ({ page }) => {
  await openDetail(page, "succeeded");
  const before = page.url();
  const requests: string[] = [];
  page.on("request", (request) => requests.push(request.url()));
  await page.getByTestId("run-rerun").click();
  await expect.poll(() => new URL(page.url()).hash).toContain("#/configs?");
  const query = new URLSearchParams(new URL(page.url()).hash.split("?")[1] ?? "");
  expect(query.get("data_version")).toBe(DATA);
  expect(query.get("config_id")).toBe("cfg_abc");
  expect(query.get("model_artifact")).toBe(FROZEN);
  expect(
    requests.some((url) => url.includes("/runs?limit=200")),
    "the rerun must use the detail config id, not a list scan",
  ).toBe(false);
  await expect(page.getByTestId("rerun-prefill")).toContainText("cfg_abc");
  await expect(page.getByTestId("rerun-prefill")).toContainText("Prefilled from");
  expect(before).not.toBe(page.url());
});

test("compares the current run to the previous succeeded run", async ({ page }) => {
  await openDetail(page, "succeeded");
  await page.getByTestId("run-compare-open").click();
  await page.getByTestId("run-compare-previous").click();
  await expect(page.getByTestId("run-compare-table")).toContainText("total_return");
});

test("saves a run note and tags and lists the history", async ({ page }) => {
  await openDetail(page, "succeeded");
  const panel = page.getByTestId("run-annotations");
  await expect(panel).toContainText("No note or tag yet");
  await expect(page.getByTestId("run-annotation-save")).toBeDisabled();
  await page.getByTestId("run-annotation-note").fill("  the retest held  ");
  await page.getByTestId("run-annotation-tags").fill(" high-vol, retest, high-vol ");
  await expect(panel.getByTestId("command-preview")).toContainText(
    "quantrule run annotate",
  );
  await expect(panel.getByTestId("command-preview")).toContainText(
    "--note 'the retest held'",
  );
  await page.getByTestId("run-annotation-save").click();
  await expect(page.getByTestId("run-annotation-latest")).toContainText("the retest held");
  await expect(page.getByTestId("run-annotation-latest")).toContainText("high-vol");
  await expect(page.getByTestId("run-annotation-history")).toContainText("1");
  await expect(page.getByTestId("run-annotation-history")).toContainText("default");
});
