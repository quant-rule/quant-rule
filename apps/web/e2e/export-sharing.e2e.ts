import { expect, test } from "@playwright/test";
import type { Page, Route } from "@playwright/test";
import { createHash } from "node:crypto";
import { installFixture } from "./fixtures";
import { installServer, openRun, seededRun } from "./simulation-fixtures";

const RUN = "sha256:" + "b".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const CONFIG = "sha256:" + "d".repeat(64);
const DIGEST = "sha256:" + "a".repeat(64);
const IMPROVEMENT = "MODEL-2026-11-17-01";
const BASELINE = "MODEL-2026-11-04-04..05";
const REPORT_PDF = Buffer.from("%PDF-1.7\nexport sharing run report fixture\n");
const REPORT_PDF_SHA256 = `sha256:${createHash("sha256").update(REPORT_PDF).digest("hex")}`;

const ATTACHMENTS = [
  {
    name: "run-report.pdf",
    kind: "run_report_pdf",
    content_type: "application/pdf",
    bytes: 48_731,
    sha256: DIGEST,
    included: true,
    reason: null,
  },
  {
    name: "config/run.json",
    kind: "config_file",
    content_type: "application/json",
    bytes: 2_814,
    sha256: CONFIG,
    included: false,
    reason: "message_cap",
  },
  {
    name: "artifacts/metrics.json",
    kind: "run_artifact",
    content_type: "application/json",
    bytes: 1_204,
    sha256: DATA,
    included: true,
    reason: null,
  },
  {
    name: "delivery-manifest.json",
    kind: "delivery_manifest",
    content_type: "application/json",
    bytes: 684,
    sha256: DIGEST,
    included: true,
    reason: null,
  },
];

interface ReportOptions {
  pdfFailures?: number;
  previewFailures?: number;
  sendFailures?: number;
  previewAlreadySent?: boolean;
  emailVerifiedAt?: string | null;
}

interface ReportCounters {
  pdfCalls: number;
  previewCalls: number;
  sendCalls: number;
}

function report() {
  return {
    run_id: RUN,
    status: "succeeded",
    data_version: DATA,
    config_hash: CONFIG,
    model_artifact_id: null,
    digest: DIGEST,
    available: true,
    note: null,
    metrics: {
      initial_cash: 10_000,
      final_equity: 10_840,
      total_return: 0.084,
      realized_pnl: 840,
      unrealized_pnl: 0,
      gross_pnl: 932,
      net_pnl: 840,
      execution_fees: 42,
      commission: 50,
      funding_paid: 18,
      funding_received: 0,
      max_drawdown: 0.062,
      max_drawdown_duration_bars: 14,
      trades: 142,
      wins: 80,
      losses: 62,
      win_rate: 0.563,
      profit_factor: 1.74,
      average_trade: 5.9,
      average_hold_bars: 6.4,
      exposure: 0.41,
      halted: false,
      monthly_returns: [{ year: 2025, month: 1, return_fraction: 0.031 }],
    },
  };
}

function reportPdfHeaders(): Record<string, string> {
  return {
    "content-type": "application/pdf",
    "content-disposition": 'attachment; filename="run-report.pdf"',
    "x-quantrule-document-schema": "quantrule.run-report-document/v1",
    "x-quantrule-renderer-version": "quantrule.pdf-renderer/v1",
    "x-quantrule-document-sha256": REPORT_PDF_SHA256,
  };
}

function previewBody(alreadySent: boolean) {
  return {
    document_kind: "run_report",
    source_id: RUN,
    baseline_id: null,
    recipient: "alice@quantrule.test",
    subject: `Run report — ${RUN}`,
    body_text: "Run report fixture body.\nThe run record remains canonical.",
    message_bytes: 152_340,
    already_sent: alreadySent,
    attachments: ATTACHMENTS,
  };
}

function acceptedReceipt() {
  return {
    sent: true,
    recipient: "alice@quantrule.test",
    email_id: "email-run-1",
    sent_at: "2026-12-22T12:00:00Z",
    reason: null,
    message_bytes: 152_340,
    attachments: ATTACHMENTS,
  };
}

async function openReport(
  page: Page,
  options: ReportOptions = {},
): Promise<ReportCounters> {
  const counters: ReportCounters = { pdfCalls: 0, previewCalls: 0, sendCalls: 0 };
  const previewFailures = options.previewFailures ?? 0;
  const sendFailures = options.sendFailures ?? 0;
  const pdfFailures = options.pdfFailures ?? 0;
  await installFixture(page, {
    auth: { mode: "accounts", signedIn: true },
    sessionUser:
      options.emailVerifiedAt === null ? { email_verified_at: null } : undefined,
    profiles: [{ profile_id: "default", name: "Default", datasets: 1, runs: 1, simulations: 0 }],
    routes: async (rawPath: string, route: Route) => {
      const path = decodeURIComponent(rawPath);
      if (path === "/overview") {
        await route.fulfill({
          json: {
            counts: { active_runs: 0, recent_results: 1, pending_decisions: 0, baselines: 0, datasets: 1 },
            active_runs: [],
            recent_results: [],
            pending_decisions: [],
            baselines: [],
            latest_datasets: [],
          },
        });
        return true;
      }
      if (path === "/catalog/datasets" || path === "/catalog/configs") {
        await route.fulfill({ json: [] });
        return true;
      }
      if (path.startsWith("/catalog/configs/")) {
        await route.fulfill({ status: 404, json: { error: { code: "catalog.not_found", message: "no config" } } });
        return true;
      }
      if (path === `/runs/${RUN}`) {
        await route.fulfill({
          json: {
            run_id: RUN,
            status: "succeeded",
            owner: "default",
            config_id: "cfg_abc",
            stages: [{ name: "data", state: "done", elapsed_ms: 1000 }],
            model_artifact_id: null,
            provenance: { data_version: DATA, config_hash: CONFIG, model_version: "model:fixture@2026-12-22", image_digest: null },
            artifacts: [],
            digest: DIGEST,
            error: null,
            allowed_actions: ["fetch"],
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/report`) {
        await route.fulfill({ json: report() });
        return true;
      }
      if (path === `/runs/${RUN}/report.pdf`) {
        counters.pdfCalls += 1;
        if (counters.pdfCalls <= pdfFailures) {
          await route.fulfill({
            status: 500,
            json: {
              v: "quantrule.api/v1",
              error: { code: "document.unavailable", message: "document generation is unavailable" },
            },
          });
        } else {
          await route.fulfill({ status: 200, headers: reportPdfHeaders(), body: REPORT_PDF });
        }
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
              { date: "2025-01-01T00:00:00Z", cash: 9000, position_value: 1000, equity: 10000, peak_equity: 10000, drawdown: 0 },
              { date: "2025-01-02T00:00:00Z", cash: 9200, position_value: 1000, equity: 10200, peak_equity: 10200, drawdown: 0 },
            ],
          },
        });
        return true;
      }
      if (path === `/runs/${RUN}/trades`) {
        await route.fulfill({ json: { run_id: RUN, status: "succeeded", available: true, note: null, total: 0, limit: 1000, trades: [] } });
        return true;
      }
      if (path === `/runs/${RUN}/annotations`) {
        await route.fulfill({ json: { run_id: RUN, versions: [] } });
        return true;
      }
      if (path === `/runs/${RUN}/lineage`) {
        await route.fulfill({ json: { run_id: RUN, references: [], recorded_at: "2026-12-22T00:00:00Z" } });
        return true;
      }
      if (path === `/runs/${RUN}/email/preview`) {
        counters.previewCalls += 1;
        if (counters.previewCalls <= previewFailures) {
          await route.fulfill({
            status: 500,
            json: {
              v: "quantrule.api/v1",
              error: { code: "mail.transport_unavailable", message: "mail transport is unavailable" },
            },
          });
        } else {
          await route.fulfill({ json: previewBody(options.previewAlreadySent ?? false) });
        }
        return true;
      }
      if (path === `/runs/${RUN}/email` && route.request().method() === "POST") {
        counters.sendCalls += 1;
        if (counters.sendCalls <= sendFailures) {
          await route.fulfill({
            status: 500,
            json: {
              v: "quantrule.api/v1",
              error: { code: "mail.transport_unavailable", message: "mail transport is unavailable" },
            },
          });
        } else {
          await route.fulfill({ json: acceptedReceipt() });
        }
        return true;
      }
      return false;
    },
  });
  await page.goto(`/#/runs/${encodeURIComponent(RUN)}?tab=report`);
  await expect(page.getByTestId("run-report")).toBeVisible();
  return counters;
}

async function expectUniqueDialogLabels(page: Page): Promise<void> {
  const state = await page.evaluate(() => {
    const dialogs = [...document.querySelectorAll("dialog")];
    const labelled = dialogs.map((dialog) => dialog.getAttribute("aria-labelledby") ?? "");
    const ids = [...document.querySelectorAll("[id]")].map((element) => element.id);
    return {
      count: dialogs.length,
      labelled,
      uniqueLabels: new Set(labelled).size === labelled.length,
      duplicateIds: ids.filter((id, index) => ids.indexOf(id) !== index),
      labels: labelled.map((id) => document.getElementById(id)?.textContent?.trim() ?? null),
    };
  });
  expect(state.count).toBeGreaterThan(0);
  expect(state.uniqueLabels).toBe(true);
  expect(state.duplicateIds).toEqual([]);
  expect(state.labelled.every((id) => id.length > 0)).toBe(true);
  expect(state.labels.every((label) => label !== null && label.length > 0)).toBe(true);
}

async function expectDialogAccessible(page: Page, dialogTestId: string, title: string) {
  const dialog = page.getByTestId(dialogTestId);
  await expect(page.getByRole("dialog", { name: title })).toBeVisible();
  const info = await dialog.evaluate((element) => {
    const labelledBy = element.getAttribute("aria-labelledby") ?? "";
    const label = labelledBy.length > 0 ? document.getElementById(labelledBy)?.textContent?.trim() ?? null : null;
    const unnamed = [...element.querySelectorAll("button")]
      .filter((button) => {
        const text = (button.textContent ?? "").trim();
        const aria = button.getAttribute("aria-label") ?? "";
        return text.length === 0 && aria.length === 0;
      })
      .map((button) => button.outerHTML.slice(0, 100));
    return { label, unnamed };
  });
  expect(info.label).toBe(title);
  expect(info.unnamed).toEqual([]);
  return dialog;
}

async function expectActionTargets(page: Page): Promise<void> {
  const small = await page.evaluate(() => {
    const controls = new Set(
      [...document.querySelectorAll(
        ".document-output button, .document-output summary, dialog.wide button, dialog.wide summary",
      )],
    );
    const failures: string[] = [];
    for (const control of controls) {
      const rect = control.getBoundingClientRect();
      const style = getComputedStyle(control);
      if (rect.width === 0 || rect.height === 0 || style.visibility === "hidden" || style.display === "none") continue;
      const label = (control.textContent ?? control.getAttribute("aria-label") ?? "").trim().slice(0, 40);
      if (rect.height < 44) failures.push(`${label}: height ${rect.height}`);
      if (control.tagName === "BUTTON" && rect.width < 44) failures.push(`${label}: width ${rect.width}`);
    }
    return failures;
  });
  expect(small).toEqual([]);
}

test("shared action surface and wide email preview are structured and accessible", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 960 });
  await openReport(page);
  const surface = page.getByTestId("run-report-export");
  await expect(surface.locator(".action-group-label")).toHaveText(["Export", "Email a copy"]);
  await expect(surface.getByRole("button", { name: "Download PDF" })).toBeVisible();
  await expect(surface.getByRole("button", { name: "Print", exact: true })).toBeVisible();
  await expect(surface.getByRole("button", { name: "Markdown", exact: true })).toBeVisible();
  await expect(surface.getByRole("button", { name: "CSV", exact: true })).toBeVisible();
  await expect(page.getByTestId("report-email-recipient")).toHaveText("alice@quantrule.test");
  await expect(page.getByTestId("report-email-recipient-hint")).toContainText("no arbitrary recipients");
  await expectUniqueDialogLabels(page);
  await expectActionTargets(page);

  await page.getByTestId("run-email-preview").click();
  const dialog = await expectDialogAccessible(page, "report-email-preview-dialog", "Email preview");
  await expect(dialog).toContainText("Email preview");
  await expect(dialog.getByTestId("dialog-title-badge")).toHaveText("Not sent");
  const width = (await dialog.boundingBox())?.width ?? 0;
  expect(width).toBeGreaterThanOrEqual(760);
  expect(width).toBeLessThanOrEqual(840);
  await expect(page.getByTestId("email-preview-recipient")).toHaveText("alice@quantrule.test");
  await expect(page.getByTestId("email-preview-attachment-counts")).toHaveText(
    "3 included · 1 omitted · 4 considered",
  );
  await expect(page.getByTestId("report-email-attachment-row")).toHaveCount(4);
  await expect(page.getByTestId("email-preview-attachments")).toContainText("Message size cap (message_cap)");
  await expect(page.getByTestId("email-preview-size")).toContainText("152,340 bytes");
  await expect(page.getByTestId("email-preview-size")).toContainText("10 MiB maximum");
  await expect(page.getByTestId("email-preview-body")).toContainText("Message body");
  await expect(page.getByTestId("email-preview-send")).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Cancel" })).toBeVisible();
  await expectActionTargets(page);

  const omittedRow = page
    .getByTestId("report-email-attachment-row")
    .filter({ hasText: "config/run.json" });
  await omittedRow.locator("summary").click();
  await expect(omittedRow).toContainText("application/json");
  await expect(omittedRow).toContainText(CONFIG);
  await expect(omittedRow).toContainText("Message size cap (message_cap)");

  await page.getByTestId("email-preview-body").locator("summary").click();
  await expect(page.getByTestId("email-preview-body")).toContainText("Run report fixture body.");
  await page.keyboard.press("Escape");
  await expect(dialog).not.toBeVisible();
  await expect(page.getByTestId("run-email-preview")).toBeFocused();
});

for (const width of [320, 390, 768, 1440]) {
  test(`export and sharing surfaces fit ${width}px with visible controls`, async ({ page }) => {
    await page.setViewportSize({ width, height: 900 });
    await openReport(page);
    const surface = page.getByTestId("run-report-export");
    await expect(surface.getByRole("button", { name: "Download PDF" })).toBeVisible();
    await expect(page.getByTestId("report-email").getByRole("button", { name: "Email report to me" })).toBeVisible();
    const overflow = await surface.evaluate((el) => el.scrollWidth - el.clientWidth);
    expect(overflow).toBeLessThanOrEqual(0);
    await expectActionTargets(page);
    await page.getByTestId("run-email-preview").click();
    const dialog = page.getByTestId("report-email-preview-dialog");
    await expect(dialog).toBeVisible();
    const dialogBox = await dialog.boundingBox();
    expect((dialogBox?.width ?? 0)).toBeLessThanOrEqual(width);
    await expect(page.getByTestId("email-preview-send")).toBeVisible();
    const overflowDialog = await dialog.evaluate((el) => el.scrollWidth - el.clientWidth);
    expect(overflowDialog).toBeLessThanOrEqual(0);
    await expectActionTargets(page);
  });
}

test("email preview keeps header and footer visible while body scrolls in a short viewport", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 520 });
  await openReport(page);
  await page.getByTestId("run-email-preview").click();
  const dialog = page.getByTestId("report-email-preview-dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("heading", { name: "Email preview" })).toBeVisible();
  await expect(page.getByTestId("email-preview-send")).toBeVisible();
  const metrics = await dialog.evaluate((element) => {
    const body = element.querySelector(".body");
    const footer = element.querySelector("footer");
    return {
      scrollHeight: body instanceof HTMLElement ? body.scrollHeight : 0,
      clientHeight: body instanceof HTMLElement ? body.clientHeight : 0,
      footerBottom: footer?.getBoundingClientRect().bottom ?? 0,
      viewport: window.innerHeight,
    };
  });
  expect(metrics.scrollHeight).toBeGreaterThan(metrics.clientHeight);
  expect(metrics.footerBottom).toBeLessThanOrEqual(metrics.viewport);
  const before = await page.getByTestId("email-preview-send").boundingBox();
  await dialog.locator(".body").evaluate((element) => {
    if (element instanceof HTMLElement) element.scrollTop = element.scrollHeight;
  });
  const after = await page.getByTestId("email-preview-send").boundingBox();
  expect(Math.abs((after?.y ?? 0) - (before?.y ?? 0))).toBeLessThan(1);
});

test("PDF export failure shows recovery and retry saves without a partial receipt", async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 960 });
  const counters = await openReport(page, { pdfFailures: 1 });
  let downloads = 0;
  page.on("download", () => {
    downloads += 1;
  });
  await page.getByTestId("run-report-pdf").click();
  const error = page.getByTestId("run-report-pdf-error");
  await expect(error).toContainText("PDF not saved.");
  await expect(error).toContainText("document.unavailable");
  await expect(page.getByTestId("document-export-receipt")).toHaveCount(0);
  expect(downloads).toBe(0);
  const retry = page.getByTestId("run-report-pdf-retry");
  await expect(retry).toHaveText("Try again");
  expect((await retry.boundingBox())?.height ?? 0).toBeGreaterThanOrEqual(44);
  expect(counters.pdfCalls).toBe(1);

  const downloadPromise = page.waitForEvent("download");
  await retry.click();
  const download = await downloadPromise;
  expect(download.suggestedFilename()).toBe("run-report.pdf");
  await expect(page.getByTestId("document-export-receipt")).toContainText("Verified");
  await expect(page.getByTestId("document-export-checksum")).toContainText("sha256:");
  await expect(error).toHaveCount(0);
  expect(downloads).toBe(1);
  expect(counters.pdfCalls).toBe(2);
});

test("preview failure is recoverable without claiming a send", async ({ page }) => {
  const counters = await openReport(page, { previewFailures: 1 });
  await page.getByTestId("run-email-preview").click();
  const error = page.getByTestId("report-email-error");
  await expect(error).toBeVisible();
  await expect(error).toHaveAttribute("data-phase", "preview");
  await expect(error).toContainText("Preview not available.");
  await expect(error).toContainText("mail.transport_unavailable");
  await expect(error.getByTestId("report-email-retry")).toHaveText("Try preview again");
  await expect(page.getByTestId("report-email-preview-dialog")).not.toBeVisible();
  await expect(page.getByTestId("report-email-receipt")).toHaveCount(0);
  expect(counters.sendCalls).toBe(0);
  expect(counters.previewCalls).toBe(1);

  await error.getByTestId("report-email-retry").click();
  await expect(page.getByTestId("report-email-preview-dialog")).toBeVisible();
  await expect(page.getByTestId("email-preview-send")).toBeVisible();
  expect(counters.previewCalls).toBe(2);
  expect(counters.sendCalls).toBe(0);
});

test("direct send failure shows outside recovery and retry produces an accepted receipt", async ({ page }) => {
  const counters = await openReport(page, { sendFailures: 1 });
  await page.getByTestId("report-email").getByRole("button", { name: "Email report to me" }).click();
  const error = page.getByTestId("report-email-error");
  await expect(error).toBeVisible();
  await expect(error).toHaveAttribute("data-phase", "send");
  await expect(error).toContainText("Email not accepted.");
  await expect(error).toContainText("Nothing was sent.");
  await expect(error).toContainText("mail.transport_unavailable");
  await expect(error.getByTestId("report-email-retry")).toHaveText("Try sending again");
  await expect(page.getByTestId("report-email-receipt")).toHaveCount(0);
  expect(counters.sendCalls).toBe(1);

  await error.getByTestId("report-email-retry").click();
  const receipt = page.getByTestId("report-email-receipt");
  await expect(receipt).toBeVisible();
  await expect(page.getByRole("region", { name: "Email transport acceptance receipt" })).toBeVisible();
  await expect(receipt).toContainText("Accepted by the mail transport for alice@quantrule.test");
  await expect(error).toHaveCount(0);
  expect(counters.sendCalls).toBe(2);
});

test("send failure stays visible inside the open preview dialog and retries once", async ({ page }) => {
  const counters = await openReport(page, { sendFailures: 1 });
  await page.getByTestId("run-email-preview").click();
  const dialog = page.getByTestId("report-email-preview-dialog");
  await expect(dialog).toBeVisible();
  await page.getByTestId("email-preview-send").click();
  const error = dialog.getByTestId("report-email-error");
  await expect(error).toBeVisible();
  await expect(error).toHaveAttribute("data-phase", "send");
  await expect(error).toContainText("Email not accepted.");
  await expect(error).toContainText("Nothing was sent.");
  await expect(page.getByTestId("report-email-error")).toHaveCount(1);
  await expect(page.getByTestId("report-email-receipt")).toHaveCount(0);
  await expect(dialog).toBeVisible();
  await expect(dialog.getByTestId("email-preview-send")).toBeEnabled();
  await expect(dialog.getByTestId("email-preview-send")).toHaveText("Send email");
  expect(counters.sendCalls).toBe(1);

  await dialog.getByTestId("email-preview-send").click();
  await expect(dialog).not.toBeVisible();
  await expect(page.getByTestId("report-email-receipt")).toContainText("Accepted by the mail transport");
  await expect(page.getByTestId("report-email-error")).toHaveCount(0);
  expect(counters.sendCalls).toBe(2);
});

test("already-sent preview disables sending and explains why", async ({ page }) => {
  const counters = await openReport(page, { previewAlreadySent: true });
  await page.getByTestId("run-email-preview").click();
  const dialog = page.getByTestId("report-email-preview-dialog");
  await expect(dialog).toBeVisible();
  await expect(page.getByTestId("email-preview-already-sent")).toContainText("already accepted");
  const send = page.getByTestId("email-preview-send");
  await expect(send).toBeDisabled();
  await expect(send).toHaveText("Already accepted");
  await dialog.getByRole("button", { name: "Cancel" }).click();
  await expect(dialog).not.toBeVisible();
  expect(counters.sendCalls).toBe(0);
});

test("recipient falls back to verified account wording without a verified email", async ({ page }) => {
  await openReport(page, { emailVerifiedAt: null });
  await expect(page.getByTestId("report-email-recipient")).toHaveText("Your verified account email");
  await expect(page.getByTestId("report-email-recipient-hint")).toContainText(
    "Verified account email · no arbitrary recipients",
  );
});

function comparison() {
  return {
    improvement_id: IMPROVEMENT,
    tier: "model",
    candidate_run_id: RUN,
    baseline_id: BASELINE,
    candidate_digest: DIGEST,
    baseline_digest: null,
    rows: [
      { metric: "1m.coverage_share", candidate: 1, baseline: null, delta: null },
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

test("research comparison uses the shared surface and unique dialog labels", async ({ page }) => {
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
    page.getByTestId("research-email").getByRole("button", { name: "Email comparison to me" }),
  ).toBeVisible();
  await expectUniqueDialogLabels(page);
  await expectActionTargets(page);

  await page.getByTestId("research-email-preview").click();
  const dialog = await expectDialogAccessible(page, "research-email-preview-dialog", "Email preview");
  await expect(dialog).toContainText("research-comparison.pdf");
  await expect(page.getByTestId("email-preview-attachment-counts")).toHaveText(
    "1 included · 0 omitted · 1 considered",
  );
  await expect(dialog.getByTestId("email-preview-send")).toBeVisible();
  await expectUniqueDialogLabels(page);
});

test("simulation review uses the shared surface and preview", async ({ page }) => {
  const run = seededRun("reviewed");
  await installServer(page, run);
  await openRun(page, run);
  await expect(page.getByTestId("simulation-export")).toBeVisible();
  await expect(
    page.getByTestId("simulation-export").locator(".action-group-label"),
  ).toHaveText(["Export", "Email a copy"]);
  await expect(
    page.getByTestId("simulation-email").getByRole("button", { name: "Email review to me" }),
  ).toBeVisible();
  await expectUniqueDialogLabels(page);
  await expectActionTargets(page);

  await page.getByTestId("simulation-email-preview").click();
  const dialog = await expectDialogAccessible(page, "simulation-email-preview-dialog", "Email preview");
  await expect(dialog).toContainText("simulation-review.pdf");
  await expect(page.getByTestId("email-preview-attachment-counts")).toHaveText(
    "1 included · 0 omitted · 1 considered",
  );
  await expect(page.getByTestId("email-preview-send")).toBeVisible();
});
