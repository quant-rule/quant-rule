import { expect, test } from "@playwright/test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import type { Page, Route } from "@playwright/test";
import { installFixture } from "./fixtures";
import { openRun, seededRun, installServer, REVIEW_PDF } from "./simulation-fixtures";

const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const CONFIG = "sha256:" + "d".repeat(64);
const IMAGE = "sha256:" + "e".repeat(64);
const FROZEN = "sha256:" + "f".repeat(64);
const RUN = "sha256:" + "b".repeat(64);
const IMPROVEMENT = "MODEL-2026-11-17-01";
const BASELINE = "MODEL-2026-11-04-04..05";
const RUN_REPORT_PDF = Buffer.from("%PDF-1.7\nrun report browser fixture\n");
const COMPARISON_PDF = Buffer.from("%PDF-1.7\nresearch comparison browser fixture\n");

function documentHeaders(
  bytes: Buffer,
  schema: string,
  filename: string,
): Record<string, string> {
  return {
    "content-type": "application/pdf",
    "content-disposition": `attachment; filename="${filename}"`,
    "x-quantrule-document-schema": schema,
    "x-quantrule-renderer-version": "quantrule.pdf-renderer/v1",
    "x-quantrule-document-sha256": `sha256:${createHash("sha256").update(bytes).digest("hex")}`,
  };
}

const REPORT = {
  run_id: RUN,
  status: "succeeded",
  data_version: DATA,
  config_hash: CONFIG,
  model_artifact_id: FROZEN,
  digest: DIGEST,
  available: true,
  note: null,
  metrics: {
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
    exposure: null,
    halted: false,
    monthly_returns: [{ year: 2026, month: 12, return_fraction: 0.02 }],
  },
};

function detail() {
  return {
    run_id: RUN,
    status: "succeeded",
    owner: "default",
    config_id: "cfg_abc",
    stages: [{ name: "data", state: "done", elapsed_ms: 1200 }],
    model_artifact_id: FROZEN,
    provenance: {
      data_version: DATA,
      config_hash: CONFIG,
      model_version: "M1.0",
      image_digest: IMAGE,
    },
    artifacts: [],
    digest: DIGEST,
    error: null,
    allowed_actions: ["fetch"],
  };
}

function comparison() {
  return {
    improvement_id: IMPROVEMENT,
    tier: "model",
    candidate_run_id: RUN,
    baseline_id: BASELINE,
    candidate_digest: DIGEST,
    baseline_digest: null,
    rows: [
      {
        metric: "1m.coverage_share",
        candidate: 1,
        baseline: null,
        delta: null,
      },
    ],
    criteria_note: null,
    criteria: [
      {
        metric: "1m.coverage_share",
        operator: "gte",
        target: 0.9,
        observed: 1,
        passed: true,
        reason: null,
        unit: "ratio",
      },
    ],
    note: "the baseline has no pipeline run; baseline metrics are unavailable",
  };
}

async function installPrintCounter(page: Page): Promise<void> {
  await page.addInitScript(() => {
    let calls = 0;
    Object.defineProperty(window, "print", {
      configurable: true,
      value: () => {
        calls += 1;
        (window as unknown as { __printCalls: number }).__printCalls = calls;
      },
    });
  });
}

async function expectPrintCalls(page: Page, expected: number): Promise<void> {
  expect(
    await page.evaluate(
      () => (window as unknown as { __printCalls?: number }).__printCalls ?? 0,
    ),
  ).toBe(expected);
}

function luminance(hex: string): number {
  const value = hex.trim();
  if (!/^#[0-9a-fA-F]{6}$/.test(value)) {
    throw new Error(`expected a six-digit hex colour, received ${value}`);
  }
  const channels = [1, 3, 5].map((index) => {
    const channel = Number.parseInt(value.slice(index, index + 2), 16) / 255;
    return channel <= 0.03928
      ? channel / 12.92
      : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * channels[0]! + 0.7152 * channels[1]! + 0.0722 * channels[2]!;
}

function contrast(foreground: string, background: string): number {
  const a = luminance(foreground);
  const b = luminance(background);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

async function expectPrintLayout(
  page: Page,
  headerTestId: string,
  headerText: string,
): Promise<void> {
  await page.emulateMedia({ media: "print" });
  await expect(page.getByTestId(headerTestId)).toBeVisible();
  await expect(page.getByTestId(headerTestId)).toContainText(headerText);
  const observed = await page.evaluate(() => {
    const visible = (element: Element): boolean => {
      const style = getComputedStyle(element);
      const rect = element.getBoundingClientRect();
      return (
        style.display !== "none" &&
        style.visibility !== "hidden" &&
        rect.width > 0 &&
        rect.height > 0
      );
    };
    const leaked: string[] = [];
    for (const selector of [
      ".masthead",
      ".topbar",
      ".primary-tabs",
      ".screen-tabs",
      ".reconnect",
      ".document-output",
      ".action-groups",
      ".run-header",
      "[role=\"tablist\"]",
      "[data-testid=\"run-context\"]",
    ]) {
      for (const element of document.querySelectorAll(selector)) {
        if (visible(element)) leaked.push(selector);
      }
    }
    for (const selector of ["button", "form", "input", "select", "textarea"]) {
      for (const element of document.querySelectorAll(selector)) {
        if (visible(element)) leaked.push(selector);
      }
    }
    const root = getComputedStyle(document.documentElement);
    return {
      leaked,
      print: matchMedia("print").matches,
      chartSurface: root.getPropertyValue("--chart-surface").trim(),
      chartText: root.getPropertyValue("--chart-text").trim(),
      chartEquity: root.getPropertyValue("--chart-equity").trim(),
      tableHeaderGroup: [...document.querySelectorAll("thead")].every(
        (element) => getComputedStyle(element).display === "table-header-group",
      ),
    };
  });
  expect(observed.print).toBe(true);
  expect(observed.leaked).toEqual([]);
  expect(observed.chartSurface.toLowerCase()).toBe("#ffffff");
  expect(contrast(observed.chartText, observed.chartSurface)).toBeGreaterThanOrEqual(4.5);
  expect(contrast(observed.chartEquity, observed.chartSurface)).toBeGreaterThanOrEqual(4.5);
  expect(observed.tableHeaderGroup).toBe(true);
}

test("run report prints with browser Print and light chart contrast", async ({ page }) => {
  await installPrintCounter(page);
  let downloads = 0;
  page.on("download", () => {
    downloads += 1;
  });
  let badRunHash = false;
  await installFixture(page, {
    routes: async (rawPath: string, route: Route) => {
      const path = decodeURIComponent(rawPath);
      if (path === `/runs/${RUN}`) {
        await route.fulfill({ json: detail() });
        return true;
      }
      if (path === `/runs/${RUN}/report`) {
        await route.fulfill({ json: REPORT });
        return true;
      }
      if (path === `/runs/${RUN}/report.pdf`) {
        const headers = documentHeaders(
          RUN_REPORT_PDF,
          "quantrule.run-report-document/v1",
          "run-report.pdf",
        );
        if (badRunHash) headers["x-quantrule-document-sha256"] = `sha256:${"0".repeat(64)}`;
        await route.fulfill({ status: 200, headers, body: RUN_REPORT_PDF });
        return true;
      }
      if (path === `/runs/${RUN}/annotations`) {
        await route.fulfill({ json: { run_id: RUN, versions: [] } });
        return true;
      }
      if (path === `/runs/${RUN}/lineage`) {
        await route.fulfill({
          json: { run_id: RUN, references: [], recorded_at: "2026-11-22T00:05:00Z" },
        });
        return true;
      }
      if (path === `/runs/${RUN}/equity`) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            available: true,
            note: null,
            points: [
              {
                date: "2023-11-14T22:13:20Z",
                cash: 9000,
                position_value: 1000,
                equity: 10000,
                peak_equity: 10000,
                drawdown: 0,
              },
              {
                date: "2023-11-15T22:13:20Z",
                cash: 9200,
                position_value: 1000,
                equity: 10200,
                peak_equity: 10200,
                drawdown: 0,
              },
            ],
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/trades`) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            available: true,
            note: null,
            total: 0,
            limit: 1000,
            trades: [],
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/analysis`) {
        await route.fulfill({
          status: 404,
          json: { error: { code: "run.analysis_unavailable", message: "no analysis" } },
        });
        return true;
      }
      if (path.startsWith("/catalog/configs/")) {
        await route.fulfill({
          status: 404,
          json: { error: { code: "catalog.not_found", message: "no config" } },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto(`/#/runs/${encodeURIComponent(RUN)}?tab=report`);
  await expect(page.getByTestId("run-report")).toBeVisible();
  await expect(page.getByTestId("run-chart-svg")).toBeVisible();
  await expect(
    page.getByTestId("run-report-export").locator(".action-group-label"),
  ).toHaveText(["Export", "Email a copy"]);
  await expect(
    page.getByTestId("report-email").getByRole("button", { name: "Preview email" }),
  ).toBeVisible();

  await page.getByTestId("run-report-print").click();
  await expectPrintCalls(page, 1);

  const runDownload = page.waitForEvent("download");
  await page.getByTestId("run-report-pdf").click();
  const savedRun = await runDownload;
  expect(savedRun.suggestedFilename()).toBe("run-report.pdf");
  const savedRunPath = await savedRun.path();
  expect(readFileSync(savedRunPath!)).toEqual(RUN_REPORT_PDF);
  await expect(page.getByTestId("document-export-receipt")).toContainText("Verified");
  await expect(page.getByTestId("document-export-checksum")).toContainText("sha256:");
  await expect(page.getByTestId("document-export-evidence-digest")).toHaveText(DIGEST);
  expect(downloads).toBe(1);

  badRunHash = true;
  await page.getByTestId("run-report-pdf").click();
  await expect(page.getByTestId("run-report-pdf-error")).toContainText(
    "document.checksum_mismatch",
  );
  await expect(page.getByTestId("document-export-receipt")).toHaveCount(0);
  expect(downloads).toBe(1);

  await expectPrintLayout(page, "run-report-print-header", "Canonical digest");
});

test("research comparison prints with browser Print and light chart contrast", async ({ page }) => {
  await installPrintCounter(page);
  await installFixture(page, {
    routes: async (rawPath: string, route: Route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/research/runs") {
        await route.fulfill({
          json: [
            {
              improvement_id: IMPROVEMENT,
              tier: "model",
              state: "submitted",
              decision: null,
              created_at: "2026-11-17T00:00:00Z",
              submitted_at: "2026-11-17T00:05:00Z",
              decided_at: null,
              archived_at: null,
              allowed_actions: ["decide", "compare"],
            },
          ],
        });
        return true;
      }
      if (path === `/research/runs/${IMPROVEMENT}`) {
        await route.fulfill({
          json: {
            improvement_id: IMPROVEMENT,
            tier: "model",
            state: "submitted",
            decision: null,
            decision_note: null,
            manifest: {
              schema: "quantrule.improvement-run/v3",
              improvement_id: IMPROVEMENT,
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
            },
            pipeline_run_id: RUN,
            canonical_digest: null,
            created_at: "2026-11-17T00:00:00Z",
            submitted_at: "2026-11-17T00:05:00Z",
            decided_at: null,
            allowed_actions: ["decide", "compare"],
          },
        });
        return true;
      }
      if (path === `/research/runs/${IMPROVEMENT}/compare`) {
        await route.fulfill({ json: comparison() });
        return true;
      }
      if (path === `/research/runs/${IMPROVEMENT}/comparison.pdf`) {
        expect(new URL(route.request().url()).searchParams.get("baseline")).toBe(BASELINE);
        await route.fulfill({
          status: 200,
          headers: documentHeaders(COMPARISON_PDF, "quantrule.research-comparison-document/v1", "research-comparison.pdf"),
          body: COMPARISON_PDF,
        });
        return true;
      }
      if (path === `/research/runs/${IMPROVEMENT}/email/preview`) {
        await route.fulfill({
          json: {
            document_kind: "research_comparison",
            source_id: IMPROVEMENT,
            baseline_id: BASELINE,
            recipient: "operator@quantrule.test",
            subject: `QuantRule research comparison ${IMPROVEMENT}`,
            body_text: "Research comparison fixture body.",
            message_bytes: 2048,
            already_sent: false,
            attachments: [
              {
                name: "research-comparison.pdf",
                kind: "research_comparison_pdf",
                content_type: "application/pdf",
                bytes: 1024,
                sha256: DIGEST,
                included: true,
                reason: null,
              },
            ],
          },
        });
        return true;
      }
      if (path === "/research/baselines") {
        await route.fulfill({
          json: [
            {
              baseline_id: BASELINE,
              tier: "model",
              run_id: BASELINE,
              improvement_id: null,
              accepted_by: "Human",
              accepted_on: "2026-11-04",
              scope: "1m",
              supersedes: null,
              created_at: "2026-11-04T00:00:00Z",
            },
          ],
        });
        return true;
      }
      if (path === "/research/invalidations") {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto(`/#/research/${IMPROVEMENT}`);
  await expect(page.getByTestId("research-detail")).toBeVisible();
  await page.getByRole("button", { name: "Compare with baseline" }).click();
  await expect(page.getByTestId("research-compare")).toBeVisible();
  await expect(
    page.getByTestId("research-export").locator(".action-group-label"),
  ).toHaveText(["Export", "Email a copy"]);
  await expect(
    page.getByTestId("research-email").getByRole("button", { name: "Preview email" }),
  ).toBeVisible();

  const printButton = page.getByTestId("research-compare-print");
  await printButton.click();
  await expectPrintCalls(page, 1);

  const comparisonDownload = page.waitForEvent("download");
  await page.getByTestId("research-export-pdf").click();
  const savedComparison = await comparisonDownload;
  expect(savedComparison.suggestedFilename()).toBe("research-comparison.pdf");
  const savedComparisonPath = await savedComparison.path();
  expect(readFileSync(savedComparisonPath!)).toEqual(COMPARISON_PDF);
  await expect(page.getByTestId("document-export-receipt")).toContainText("research-comparison.pdf");

  const header = page.getByTestId("research-compare-print-header");
  await expect(header).toContainText("QuantRule research comparison");
  await expectPrintLayout(page, "research-compare-print-header", "Candidate digest");
});

test("research comparison previews and emails its own PDF without arbitrary recipients", async ({ page }) => {
  let emailPreviewCalls = 0;
  let emailCalls = 0;
  await installFixture(page, {
    routes: async (rawPath: string, route: Route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/research/runs") {
        await route.fulfill({
          json: [
            {
              improvement_id: IMPROVEMENT,
              tier: "model",
              state: "submitted",
              decision: null,
              created_at: "2026-11-17T00:00:00Z",
              submitted_at: "2026-11-17T00:05:00Z",
              decided_at: null,
              archived_at: null,
              allowed_actions: ["decide", "compare"],
            },
          ],
        });
        return true;
      }
      if (path === `/research/runs/${IMPROVEMENT}`) {
        await route.fulfill({
          json: {
            improvement_id: IMPROVEMENT,
            tier: "model",
            state: "submitted",
            decision: null,
            decision_note: null,
            manifest: {
              schema: "quantrule.improvement-run/v3",
              improvement_id: IMPROVEMENT,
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
            },
            pipeline_run_id: RUN,
            canonical_digest: null,
            created_at: "2026-11-17T00:00:00Z",
            submitted_at: "2026-11-17T00:05:00Z",
            decided_at: null,
            allowed_actions: ["decide", "compare"],
          },
        });
        return true;
      }
      if (path === `/research/runs/${IMPROVEMENT}/compare`) {
        await route.fulfill({ json: comparison() });
        return true;
      }
      if (path === `/research/runs/${IMPROVEMENT}/email/preview`) {
        emailPreviewCalls += 1;
        expect(new URL(route.request().url()).searchParams.get("baseline")).toBe(BASELINE);
        await route.fulfill({
          json: {
            document_kind: "research_comparison",
            source_id: IMPROVEMENT,
            baseline_id: BASELINE,
            recipient: "operator@quantrule.test",
            subject: `QuantRule research comparison ${IMPROVEMENT}`,
            body_text: "Research comparison fixture body.",
            message_bytes: 2048,
            already_sent: emailCalls > 0,
            attachments: [
              {
                name: "research-comparison.pdf",
                kind: "research_comparison_pdf",
                content_type: "application/pdf",
                bytes: 1024,
                sha256: DIGEST,
                included: true,
                reason: null,
              },
            ],
          },
        });
        return true;
      }
      if (path === `/research/runs/${IMPROVEMENT}/email`) {
        emailCalls += 1;
        expect(new URL(route.request().url()).searchParams.get("baseline")).toBe(BASELINE);
        const first = emailCalls === 1;
        await route.fulfill({
          json: {
            sent: first,
            recipient: "operator@quantrule.test",
            email_id: first ? "email-research-1" : null,
            sent_at: first ? "2026-12-06T12:00:00Z" : null,
            reason: first ? null : "already_sent",
            message_bytes: first ? 2048 : null,
            attachments: first
              ? [
                  {
                    name: "research-comparison.pdf",
                    kind: "research_comparison_pdf",
                    content_type: "application/pdf",
                    bytes: 1024,
                    sha256: DIGEST,
                    included: true,
                    reason: null,
                  },
                ]
              : [],
          },
        });
        return true;
      }
      if (path === "/research/baselines") {
        await route.fulfill({ json: [] });
        return true;
      }
      if (path === "/research/invalidations") {
        await route.fulfill({ json: [] });
        return true;
      }
      return false;
    },
  });
  await page.goto(`/#/research/${IMPROVEMENT}`);
  await page.getByRole("button", { name: "Compare with baseline" }).click();
  await expect(page.getByTestId("research-compare")).toBeVisible();
  await page.getByTestId("research-email-preview").click();
  const dialog = page.getByTestId("research-email-preview-dialog");
  await expect(dialog).toContainText("Email preview");
  await expect(dialog).toContainText("Not sent");
  await expect(dialog).toContainText("research-comparison.pdf");
  await expect(dialog).toContainText("Research comparison PDF (required)");
  await expect(page.getByTestId("email-preview-recipient")).toHaveText("operator@quantrule.test");
  expect(emailPreviewCalls).toBe(1);
  expect(emailCalls).toBe(0);
  await dialog.getByTestId("email-preview-send").click();
  await expect(dialog).not.toBeVisible();
  await expect(page.getByTestId("report-email-status")).toContainText(
    "Accepted by the mail transport for operator@quantrule.test",
  );
  await expect(page.getByTestId("report-email-attachment-counts")).toHaveText(
    "1 included · 0 omitted · 1 considered",
  );
  expect(emailCalls).toBe(1);
  await page
    .getByTestId("research-email")
    .getByRole("button", { name: "Email comparison to me" })
    .click();
  await expect(page.getByTestId("report-email-status")).toContainText(
    "Already accepted; no new message sent to operator@quantrule.test",
  );
  await expect(page.getByTestId("report-email-receipt")).toContainText(
    "This response does not include its attachment list.",
  );
  expect(emailCalls).toBe(2);
});

test("simulation review previews and emails its own PDF", async ({ page }) => {
  const run = seededRun("reviewed");
  const server = await installServer(page, run);
  await openRun(page, run);
  await page.getByTestId("simulation-email-preview").click();
  const dialog = page.getByTestId("simulation-email-preview-dialog");
  await expect(dialog).toContainText("Email preview");
  await expect(dialog).toContainText("Not sent");
  await expect(dialog).toContainText("simulation-review.pdf");
  await expect(dialog).toContainText("Simulation review PDF (required)");
  await expect(page.getByTestId("email-preview-recipient")).toHaveText("operator@quantrule.test");
  expect(server.emailPreviewCalls).toBe(1);
  expect(server.emailCalls).toBe(0);
  await dialog.getByTestId("email-preview-send").click();
  await expect(dialog).not.toBeVisible();
  await expect(page.getByTestId("report-email-status")).toContainText(
    "Accepted by the mail transport for operator@quantrule.test",
  );
  await expect(page.getByTestId("report-email-attachment-counts")).toHaveText(
    "1 included · 0 omitted · 1 considered",
  );
  expect(server.emailCalls).toBe(1);
  await page
    .getByTestId("simulation-email")
    .getByRole("button", { name: "Email review to me" })
    .click();
  await expect(page.getByTestId("report-email-status")).toContainText(
    "Already accepted; no new message sent to operator@quantrule.test",
  );
  await expect(page.getByTestId("report-email-receipt")).toContainText(
    "This response does not include its attachment list.",
  );
  expect(server.emailCalls).toBe(2);
});

test("simulation review prints with browser Print and light chart contrast", async ({ page }) => {
  await installPrintCounter(page);
  const run = seededRun("reviewed");
  const server = await installServer(page, run);
  await openRun(page, run);
  await expect(page.getByTestId("simulation-print")).toBeVisible();
  await expect(
    page.getByTestId("simulation-export").locator(".action-group-label"),
  ).toHaveText(["Export", "Email a copy"]);
  await expect(
    page.getByTestId("simulation-email").getByRole("button", { name: "Preview email" }),
  ).toBeVisible();

  await page.getByTestId("simulation-print").click();
  await expectPrintCalls(page, 1);

  const simulationDownload = page.waitForEvent("download");
  await page.getByTestId("simulation-export-pdf").click();
  const savedSimulation = await simulationDownload;
  expect(savedSimulation.suggestedFilename()).toBe("simulation-review.pdf");
  const savedSimulationPath = await savedSimulation.path();
  expect(readFileSync(savedSimulationPath!)).toEqual(REVIEW_PDF);
  await expect(page.getByTestId("document-export-boundary")).toContainText("Research plane — never evidence");

  await expectPrintLayout(
    page,
    "simulation-print-header",
    "Research plane — never evidence.",
  );
  expect(server.run?.sim_id).toBe(run.sim_id);
});
