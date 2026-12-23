/**
 * Render and assert the QuantRule export/sharing UX mockup.
 * Uses existing Playwright/Chromium tooling in apps/web/node_modules; no new dependency.
 */
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "../../../..");
const renders = join(here, "renders");
mkdirSync(renders, { recursive: true });
const { chromium } = await import(
  pathToFileURL(join(root, "apps/web/node_modules/playwright/index.mjs")).href
);

const CASES = [
  ["desktop-1440-run-report-actions.png", 1440, 960, "run-report", "actions", "ink"],
  ["desktop-1440-run-report-pdf-receipt.png", 1440, 960, "run-report", "pdf-receipt", "ink"],
  ["desktop-1440-run-report-pdf-error.png", 1440, 960, "run-report", "pdf-error", "ink"],
  ["desktop-1440-run-report-email-preview.png", 1440, 960, "run-report", "email-preview", "ink"],
  ["desktop-1440-run-report-email-preview-body.png", 1440, 960, "run-report", "email-preview-body", "ink"],
  ["desktop-1440-run-report-email-accepted.png", 1440, 960, "run-report", "email-accepted", "ink"],
  ["desktop-1440-run-report-email-already.png", 1440, 960, "run-report", "email-already", "ink"],
  ["desktop-1440-run-report-unavailable.png", 1440, 960, "run-report", "unavailable", "ink"],
  ["desktop-1440-research-comparison-actions.png", 1440, 960, "research-comparison", "actions", "ink"],
  ["desktop-1440-research-comparison-email-preview.png", 1440, 960, "research-comparison", "email-preview", "ink"],
  ["desktop-1440-simulation-review-actions.png", 1440, 960, "simulation-review", "actions", "ink"],
  ["desktop-1440-simulation-review-email-preview.png", 1440, 960, "simulation-review", "email-preview", "ink"],
  ["desktop-1440-print-preview.png", 1440, 960, "run-report", "print", "ink"],
  ["desktop-1440-run-report-paper.png", 1440, 960, "run-report", "actions", "paper"],
  ["mobile-390-run-report-actions.png", 390, 844, "run-report", "actions", "ink"],
  ["mobile-390-run-report-email-preview.png", 390, 844, "run-report", "email-preview", "ink"],
  ["mobile-390-run-report-email-accepted.png", 390, 844, "run-report", "email-accepted", "ink"],
  ["mobile-320-run-report-actions.png", 320, 900, "run-report", "actions", "ink"],
  ["mobile-320-run-report-email-preview.png", 320, 720, "run-report", "email-preview", "ink"],
];

const browser = await chromium.launch({ headless: true });
const manifest = {
  schema: "quantrule.design-mockup-capture/v1",
  snapshot: "b39c5531acf511b3d4a9be843d40b444792e3fd6",
  note: "Illustrative fixture data only. Not production evidence, a baseline, or a delivery measurement.",
  renders: [],
};
let failed = 0;
for (const [file, width, height, surface, state, theme] of CASES) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  const errors = [];
  const requests = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(String(error)));
  page.on("request", (request) => {
    if (!request.url().startsWith("file://")) requests.push(request.url());
  });
  const url = `${pathToFileURL(join(here, "index.html")).href}?surface=${surface}&state=${state}&theme=${theme}&capture=1`;
  await page.goto(url, { waitUntil: "load" });
  await page.waitForTimeout(80);
  const assertions = await page.evaluate(
    ({ state, width, height, surface }) => {
      const out = [];
      const fail = (message) => out.push(message);
      const overflow = document.documentElement.scrollWidth - document.documentElement.clientWidth;
      if (overflow > 0) fail(`horizontal overflow ${overflow}px`);
      if (document.body.classList.contains("capture") === false) fail("capture controls visible");
      const buttons = [...document.querySelectorAll("button")];
      if (state !== "print") {
        for (const button of buttons) {
          const text = (button.textContent ?? "").trim();
          if (button.getAttribute("aria-label") === null && text === "") {
            fail("unnamed button");
          }
          const rect = button.getBoundingClientRect();
          if (rect.width <= 0 || rect.height <= 0) fail(`zero-size button ${text}`);
          if (text !== "Copy" && text !== "Close" && rect.height < 43.5) {
            fail(`button below 44px: ${text} ${rect.height}`);
          }
        }
      }
      if (state === "actions" || state === "unavailable" || state === "pdf-receipt" || state === "pdf-error" || state === "email-accepted" || state === "email-already" || state === "email-error") {
        const labels = [...document.querySelectorAll(".action-group-label")].map((el) => el.textContent.trim());
        if (labels.join("|") !== "Export|Email a copy") fail(`labels ${labels.join("|")}`);
        const download = [...document.querySelectorAll("button")].find((b) => b.textContent.trim() === "Download PDF");
        if (!download) fail("missing Download PDF");
        const secondary = [...document.querySelectorAll(".secondary-actions button")].map((b) => b.textContent.trim());
        const expected = surface === "run-report" ? ["Print", "Markdown", "CSV"] : ["Print"];
        if (secondary.join("|") !== expected.join("|")) fail(`secondary ${secondary.join("|")}`);
        if (surface === "run-report") {
          if (!document.body.textContent.includes("verified-account@example.com")) fail("missing recipient");
        }
        if (state === "unavailable" && ![...document.querySelectorAll("button")].some((b) => b.disabled)) {
          fail("unavailable state does not disable email controls");
        }
      }
      if (state === "pdf-receipt") {
        if (!document.body.textContent.includes("PDF export completed")) fail("missing PDF receipt");
        if (!document.body.textContent.includes("Published evidence — unchanged")) fail("missing evidence separation");
      }
      if (state === "email-accepted") {
        if (!document.body.textContent.includes("Accepted by the mail transport")) fail("missing accepted receipt");
        if (!document.body.textContent.includes("Transport acceptance does not guarantee delivery")) fail("missing caveat");
      }
      if (state === "email-already") {
        if (!document.body.textContent.includes("Already accepted — no new email sent")) fail("missing already state");
        if (!document.body.textContent.includes("does not include its attachment list")) fail("missing attachment implication guard");
      }
      if (state === "email-preview" || state === "email-preview-body") {
        const dialog = document.querySelector(".dialog-card");
        if (!dialog) fail("missing dialog");
        const rect = dialog.getBoundingClientRect();
        if (width >= 1000 && (rect.width < 759 || rect.width > 841)) fail(`dialog width ${rect.width}`);
        if (width < 600 && rect.width > width) fail(`mobile dialog width ${rect.width}`);
        const footer = dialog.querySelector(".dialog-footer");
        const footerRect = footer.getBoundingClientRect();
        if (footerRect.bottom > height + 1) fail("footer outside viewport");
        const rows = dialog.querySelectorAll(".attachment-row").length;
        const expectedRows = surface === "run-report" ? 4 : 1;
        if (rows !== expectedRows) fail(`attachment rows ${rows}`);
        if (!document.body.textContent.includes("Not sent")) fail("missing not-sent status");
        if (!document.body.textContent.includes("Preview only.")) fail("missing read-only statement");
        if (!document.body.textContent.includes("10 MiB maximum")) fail("missing cap");
        const details = dialog.querySelectorAll("details").length;
        if (details < expectedRows + 1) fail("missing details disclosures");
        const body = dialog.querySelector('[data-testid="email-preview-body"]');
        if (state === "email-preview-body" && !body.open) fail("body not expanded");
        if (state === "email-preview" && body.open) fail("body unexpectedly expanded");
      }
      if (state === "print") {
        if (document.querySelector(".document-output")) fail("actions present in print");
        if (document.querySelector(".page-head")) fail("page chrome present in print");
        if (!document.querySelector('[data-testid="print-sheet"]')) fail("missing print sheet");
      }
      const core = document.querySelector(".document-output") ?? document.querySelector(".print-sheet");
      if (core) {
        const style = getComputedStyle(core);
        if (style.borderRadius !== "0px") fail(`radius ${style.borderRadius}`);
        if (style.boxShadow !== "none") fail(`shadow ${style.boxShadow}`);
        if (style.backgroundImage !== "none") fail("gradient background");
      }
      return out;
    },
    { state, width, height, surface },
  ).catch((error) => [`evaluation failed: ${error}`]);
  for (const url of requests) assertions.push(`external request: ${url}`);
  for (const error of errors) assertions.push(`console: ${error}`);
  const target = join(renders, file);
  await page.screenshot({ path: target, fullPage: state !== "email-preview" && state !== "email-preview-body" && state !== "print" });
  const bytes = readFileSync(target);
  manifest.renders.push({
    file,
    viewport: { width, height },
    surface,
    state,
    theme,
    bytes: bytes.length,
    sha256: createHash("sha256").update(bytes).digest("hex"),
    assertions: { passed: assertions.length === 0, failures: assertions },
  });
  if (assertions.length > 0) {
    failed += 1;
    console.error(`FAIL ${file}: ${assertions.join("; ")}`);
  } else {
    console.log(`ok ${file}`);
  }
  await page.close();
}
await browser.close();
writeFileSync(join(renders, "capture-manifest.json"), JSON.stringify(manifest, null, 2) + "\n");
if (failed > 0) {
  console.error(`${failed} render(s) failed`);
  process.exit(1);
}
console.log(`ok ${CASES.length} mockup renders`);
