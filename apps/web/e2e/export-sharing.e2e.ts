import { expect, test } from "@playwright/test";
import type { Page, Route } from "@playwright/test";
import { installFixture } from "./fixtures";

const RUN = "sha256:" + "b".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const CONFIG = "sha256:" + "d".repeat(64);
const DIGEST = "sha256:" + "a".repeat(64);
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

async function openReport(page: Page): Promise<void> {
  await installFixture(page, {
    auth: { mode: "accounts", signedIn: true },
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
        await route.fulfill({
          json: {
            document_kind: "run_report",
            source_id: RUN,
            baseline_id: null,
            recipient: "alice@quantrule.test",
            subject: `Run report — ${RUN}`,
            body_text: "Run report fixture body.\nThe run record remains canonical.",
            message_bytes: 152_340,
            already_sent: false,
            attachments: ATTACHMENTS,
          },
        });
        return true;
      }
      return false;
    },
  });
  await page.goto(`/#/runs/${encodeURIComponent(RUN)}?tab=report`);
  await expect(page.getByTestId("run-report")).toBeVisible();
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
  for (const name of ["Download PDF", "Print", "Preview email", "Email report to me"]) {
    const box = await surface.getByRole("button", { name, exact: true }).boundingBox();
    expect(box?.height ?? 0).toBeGreaterThanOrEqual(44);
  }

  await page.getByTestId("run-email-preview").click();
  const dialog = page.getByTestId("report-email-preview-dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText("Email preview");
  await expect(page.getByTestId("dialog-title-badge")).toHaveText("Not sent");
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

  await page.getByTestId("email-preview-body").locator("summary").click();
  await expect(page.getByTestId("email-preview-body")).toContainText("Run report fixture body.");
  await page.keyboard.press("Escape");
  await expect(dialog).not.toBeVisible();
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
    for (const name of ["Download PDF", "Preview email", "Email report to me"]) {
      const button = surface.getByRole("button", { name, exact: true });
      const box = await button.boundingBox();
      expect(box?.width ?? 0).toBeGreaterThan(0);
      expect(box?.height ?? 0).toBeGreaterThanOrEqual(44);
    }
    await page.getByTestId("run-email-preview").click();
    const dialog = page.getByTestId("report-email-preview-dialog");
    await expect(dialog).toBeVisible();
    const dialogBox = await dialog.boundingBox();
    expect((dialogBox?.width ?? 0)).toBeLessThanOrEqual(width);
    await expect(page.getByTestId("email-preview-send")).toBeVisible();
    const overflowDialog = await dialog.evaluate((el) => el.scrollWidth - el.clientWidth);
    expect(overflowDialog).toBeLessThanOrEqual(0);
  });
}
