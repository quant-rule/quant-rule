import { expect, test } from "@playwright/test";
import type { Page, Route } from "@playwright/test";
import { CONTRACT_HASH } from "../src/lib/generated/contract";
import { API, DIGEST } from "./fixtures";

const RUN = "sim_fixture";
const CHART = 1;

const SERIES = {
  sim_id: RUN,
  chart: CHART,
  timeframe_secs: 300,
  window_bars: 8,
  context_bars: 0,
  marking_start: 0,
  marking_end: 7,
  context_start: null,
  context_end: null,
  marking_offset: 0,
  window_bar_offset: 0,
  candles: [
    { bar: 0, absolute_bar: 0, time: "2020-01-01T00:00:00Z", window_bar: 0, context: false, markable: true, open: 100, high: 102, low: 99, close: 101, volume: 10 },
    { bar: 1, absolute_bar: 1, time: "2020-01-01T00:05:00Z", window_bar: 1, context: false, markable: true, open: 101, high: 103, low: 100, close: 100, volume: 20 },
    { bar: 2, absolute_bar: 2, time: "2020-01-01T00:10:00Z", window_bar: 2, context: false, markable: true, open: 100, high: 101, low: 98, close: 99, volume: 0 },
    { bar: 3, absolute_bar: 3, time: "2020-01-01T00:15:00Z", window_bar: 3, context: false, markable: true, open: 99, high: 102, low: 98, close: 102, volume: 30 },
    { bar: 4, absolute_bar: 4, time: "2020-01-01T00:20:00Z", window_bar: 4, context: false, markable: true, open: 102, high: 104, low: 101, close: 103, volume: 40 },
    { bar: 5, absolute_bar: 5, time: "2020-01-01T00:25:00Z", window_bar: 5, context: false, markable: true, open: 103, high: 105, low: 102, close: 104, volume: 50 },
    { bar: 6, absolute_bar: 6, time: "2020-01-01T00:30:00Z", window_bar: 6, context: false, markable: true, open: 104, high: 106, low: 103, close: 105, volume: 60 },
    { bar: 7, absolute_bar: 7, time: "2020-01-01T00:35:00Z", window_bar: 7, context: false, markable: true, open: 105, high: 107, low: 104, close: 106, volume: 70 },
  ],
  ema_fast: [101, 101, 100.5, 101, 102, 103, 104, 105],
  ema_mid: [null, 100.5, 100.4, 100.8, 101.8, 102.8, 103.8, 104.8],
  ema_slow: [null, null, null, 100.5, 101.5, 102.5, 103.5, 104.5],
  panel: { indicator_code: 2, values: [48, 52, 45, 60, 63, 58, 66, 70] },
  events: [
    {
      event_code: 8,
      event_type: 3,
      event_subtype_code: 1,
      source_code: 4,
      occurred_bar_index: 1,
      available_bar_index: 2,
      direction_code: 1,
    },
  ],
  levels: [
    {
      reference_code: 1001,
      scale_code: 1,
      kind_code: -1,
      price: 100,
      occurred_bar_index: 0,
      available_bar_index: 1,
    },
  ],
};

interface SeenMark {
  chart: number;
  bar: number;
  action: string;
  quality: string;
  side: string;
  note: string;
}

interface Harness {
  marks: SeenMark[];
  deletes: string[];
  seriesQueries: string[];
}

async function fulfillConnection(path: string, route: Route): Promise<boolean> {
  if (path === "/version") {
    await route.fulfill({
      json: {
        product: "1.0.0",
        api: API,
        image_digest: DIGEST,
        contracts: [],
        client_contract: CONTRACT_HASH,
      },
    });
    return true;
  }
  if (path === "/ready" || path === "/health") {
    await route.fulfill({
      json: {
        v: API,
        service: "gateway",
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
    await route.fulfill({ json: [] });
    return true;
  }
  return false;
}

async function installSimulation(page: Page): Promise<Harness> {
  const harness: Harness = { marks: [], deletes: [], seriesQueries: [] };
  let nextMark = 1;
  await page.route("**/api/v1/**", async (route: Route) => {
    const request = route.request();
    const path = new URL(request.url()).pathname.replace("/api/v1", "");
    if (await fulfillConnection(path, route)) {
      return;
    }
    if (path === `/simulation/runs/${RUN}/windows/${CHART}/series`) {
      harness.seriesQueries.push(new URL(request.url()).search);
      await route.fulfill({ json: SERIES });
      return;
    }
    if (path === `/simulation/runs/${RUN}/windows/${CHART}/chart.svg`) {
      await route.fulfill({
        status: 200,
        contentType: "image/svg+xml",
        body: '<?xml version="1.0" encoding="UTF-8"?><svg xmlns="http://www.w3.org/2000/svg" data-testid="server-chart"><g class="candle" data-bar="0" data-absolute-bar="0" data-time="2020-01-01T00:00:00Z" data-context="false"/></svg>',
      });
      return;
    }
    if (path === `/simulation/runs/${RUN}/marks` && request.method() === "POST") {
      harness.marks.push(request.postDataJSON() as SeenMark);
      const markId = `m${nextMark}`;
      nextMark += 1;
      await route.fulfill({ status: 201, json: { mark_id: markId } });
      return;
    }
    if (path.startsWith(`/simulation/runs/${RUN}/marks/`) && request.method() === "DELETE") {
      harness.deletes.push(path.split("/").at(-1) ?? "");
      await route.fulfill({ status: 204 });
      return;
    }
    await route.fulfill({
      status: 404,
      json: { error: { code: "test.unhandled", message: `${path} is not fixtured` } },
    });
  });
  return harness;
}

async function openHarness(page: Page): Promise<void> {
  await page.goto("/?fixture=simulation-chart");
  await expect(page.getByTestId("simulation-chart")).toBeVisible();
  // The harness is taller than a short viewport; scroll the SVG into view so
  // mouse coordinates are inside the viewport in every CI browser.
  await page.getByTestId("simulation-chart").scrollIntoViewIfNeeded();
}

async function plotPoint(
  page: Page,
  bar: number,
  count = 8,
): Promise<{ x: number; y: number }> {
  const svg = page.getByTestId("simulation-chart");
  const box = await svg.boundingBox();
  if (box === null) {
    throw new Error("the chart has no bounding box");
  }
  const left = box.x + (box.width * 64) / 960;
  const width = (box.width * 880) / 960;
  return {
    x: left + (width * (bar + 0.5)) / count,
    y: box.y + (box.height * 200) / 558,
  };
}

async function moveToBar(page: Page, bar: number): Promise<void> {
  const point = await plotPoint(page, bar);
  await page.mouse.move(point.x, point.y);
}

test("maps pointer position at both window edges", async ({ page }) => {
  await installSimulation(page);
  await openHarness(page);

  const svg = page.getByTestId("simulation-chart");
  const box = await svg.boundingBox();
  if (box === null) {
    throw new Error("the chart has no bounding box");
  }
  const left = box.x + (box.width * 64) / 960;
  const width = (box.width * 880) / 960;
  const y = box.y + (box.height * 200) / 558;

  await page.mouse.move(left + 0.5, y);
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 0");

  await page.mouse.move(left + width - 0.5, y);
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 7");

  await page.mouse.move(left - 2, y);
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar —");

  await page.getByTestId("chart-application").focus();
  await page.keyboard.press("Home");
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 0");
  await page.keyboard.press("End");
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 7");
  await page.keyboard.press("ArrowLeft");
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 6");
});

test("offers a visible focus action, shortcut legend, and pointer-independent readout", async ({ page }) => {
  await installSimulation(page);
  await openHarness(page);

  await expect(page.getByTestId("chart-shortcuts")).toBeVisible();
  await expect(page.getByTestId("chart-shortcuts")).toContainText("←/→ bar");
  await expect(page.getByTestId("chart-readout")).toContainText("Select a bar or choose Focus chart");

  await page.getByTestId("chart-focus").click();
  await expect(page.getByTestId("chart-application")).toBeFocused();
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 0");
  await expect(page.getByTestId("chart-readout")).toContainText("close 101");
  await expect(page.getByTestId("chart-application")).toHaveAttribute(
    "aria-label",
    /arrow keys/,
  );

  await page.keyboard.press("ArrowRight");
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 1");
  await expect(page.getByTestId("chart-readout")).toContainText("close 100");
});

test("captures a mark with a key, renders it, and undoes it", async ({ page }) => {
  const harness = await installSimulation(page);
  await openHarness(page);
  await moveToBar(page, 4);
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 4");

  await page.getByTestId("mark-note").fill("higher low into the level");
  await page.getByTestId("simulation-chart").scrollIntoViewIfNeeded();
  const point = await plotPoint(page, 4);
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 4");
  // The click selects the bar; focus the chart explicitly so the quick-mark
  // key cannot be typed into the note field on a slow CI runner.
  await page.getByTestId("chart-application").focus();
  await page.keyboard.press("1");

  await expect(page.getByTestId("mark-layer").locator("[data-mark-id]")).toHaveCount(1);
  await expect(page.locator('[data-mark-id="m1"]')).toHaveCount(1);
  await expect(page.getByTestId("mark-status")).toContainText("Entry · good · long");
  await expect(page.getByTestId("mark-note")).toHaveValue("");

  expect(harness.marks).toEqual([
    {
      chart: CHART,
      bar: 4,
      action: "entry",
      quality: "good",
      side: "long",
      note: "higher low into the level",
    },
  ]);

  await page.getByTestId("mark-note").fill("second mark");
  await page.getByTestId("mark-class-2").click();
  await expect(page.getByTestId("mark-layer").locator("[data-mark-id]")).toHaveCount(2);

  await page.keyboard.press("z");
  const confirm = page.getByTestId("sim-mark-undo-confirm");
  await expect(confirm).toBeVisible();
  await expect(confirm.getByTestId("command-preview")).toContainText(
    "quantrule simulation unmark",
  );
  await confirm.getByRole("button", { name: "Confirm" }).click();
  await expect(page.getByTestId("mark-layer").locator("[data-mark-id]")).toHaveCount(1);
  expect(harness.deletes).toEqual(["m2"]);
  await expect(page.locator('[data-mark-id="m1"]')).toHaveCount(1);
});

test("reaches all eight mark classes from the keyboard", async ({ page }) => {
  const harness = await installSimulation(page);
  await openHarness(page);
  await moveToBar(page, 2);

  const keys = ["1", "2", "3", "4", "5", "6", "7", "8"];
  const classes: string[] = [];
  for (let index = 0; index < keys.length; index += 1) {
    await page.keyboard.press(keys[index] ?? "");
    await expect(page.getByTestId("mark-layer").locator("[data-mark-id]")).toHaveCount(
      index + 1,
    );
  }
  for (const marker of await page.getByTestId("mark-layer").locator("[data-mark-id]").all()) {
    classes.push((await marker.getAttribute("data-mark-class")) ?? "");
  }
  expect(new Set(classes).size).toBe(8);
  expect(harness.marks.map((mark) => `${mark.action}-${mark.quality}-${mark.side}`)).toEqual(
    [...classes],
  );
});

test("a rejected mark keeps the note and shows the error", async ({ page }) => {
  await page.route("**/api/v1/**", async (route) => {
    const path = new URL(route.request().url()).pathname.replace("/api/v1", "");
    if (await fulfillConnection(path, route)) {
      return;
    }
    if (path === `/simulation/runs/${RUN}/windows/${CHART}/series`) {
      await route.fulfill({ json: SERIES });
      return;
    }
    if (path === `/simulation/runs/${RUN}/marks`) {
      await route.fulfill({
        status: 400,
        json: {
          error: {
            code: "simulation.mark_invalid",
            message: "bar outside the window",
          },
        },
      });
      return;
    }
    await route.fulfill({ status: 404, json: {} });
  });

  await openHarness(page);
  await moveToBar(page, 3);
  await page.getByTestId("mark-note").fill("this note must survive");
  await page.getByTestId("simulation-chart").scrollIntoViewIfNeeded();
  const point = await plotPoint(page, 3);
  await page.mouse.click(point.x, point.y);
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 3");
  await page.getByTestId("chart-application").focus();
  await page.keyboard.press("3");

  await expect(page.getByTestId("mark-error")).toContainText("simulation.mark_invalid");
  await expect(page.getByTestId("mark-note")).toHaveValue("this note must survive");
  await expect(page.getByTestId("mark-layer").locator("[data-mark-id]")).toHaveCount(0);
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 3");
  await expect(page.getByTestId("mark-class-3")).toHaveAttribute("aria-pressed", "true");
});

test("renders identical path data after a reload", async ({ page }) => {
  await installSimulation(page);
  await openHarness(page);

  const candles = page.getByTestId("simulation-chart").locator("path.candle");
  const before = await candles.evaluateAll((paths) => paths.map((path) => path.getAttribute("d")));
  expect(before.length).toBeGreaterThan(0);

  await page.reload();
  await expect(page.getByTestId("simulation-chart")).toBeVisible();
  const after = await candles.evaluateAll((paths) => paths.map((path) => path.getAttribute("d")));
  expect(after).toEqual(before);
});

test("downloads the canonical server SVG", async ({ page }) => {
  await installSimulation(page);
  await openHarness(page);
  const downloadPromise = page.waitForEvent("download");
  await page.getByTestId("simulation-chart-download").click();
  const download = await downloadPromise;
  expect(download.suggestedFilename()).toContain("sim_fixture");
});

test("shows the same candle table and offers its JSON download", async ({ page }) => {
  await installSimulation(page);
  await openHarness(page);
  const table = page.getByTestId("simulation-candles");
  await expect(table).toBeVisible();
  await expect(table.locator("tbody tr")).toHaveCount(8);
  await expect(table.locator('tbody tr').first().locator('[data-field="bar"]')).toHaveText("0");
  await expect(table.locator("tbody tr").first()).toContainText("2020-01-01 00:00:00Z");
  const downloadPromise = page.waitForEvent("download");
  await page.getByTestId("candle-json").click();
  const download = await downloadPromise;
  expect(download.suggestedFilename()).toContain("candles.json");
});

test("applies a candle and context display window", async ({ page }) => {
  const harness = await installSimulation(page);
  await openHarness(page);
  await page.getByLabel("Marking candles to display").fill("4");
  await page.getByLabel("Context bars per side").fill("2");
  await page.getByTestId("sim-apply-window").click();
  await expect.poll(() => harness.seriesQueries.at(-1)).toBe("?candles=4&context_bars=2");
});

test("rejects fractional and out-of-range display window values", async ({ page }) => {
  const harness = await installSimulation(page);
  await openHarness(page);
  const before = harness.seriesQueries.length;
  await page.getByLabel("Marking candles to display").fill("4.5");
  await page.getByTestId("sim-apply-window").click();
  await expect(page.getByTestId("chart-download-error")).toContainText("whole numbers");
  await page.getByLabel("Marking candles to display").fill("4");
  await page.getByLabel("Context bars per side").fill("10001");
  await page.getByTestId("sim-apply-window").click();
  await expect(page.getByTestId("chart-download-error")).toContainText("10000");
  expect(harness.seriesQueries.length).toBe(before);
});

test("exposes every generated series field", async ({ page }) => {
  await installSimulation(page);
  await openHarness(page);

  const fields = page.getByTestId("sim-series-fields");
  await expect(fields.locator('[data-field="sim_id"]')).toHaveAttribute(
    "data-value",
    JSON.stringify(RUN),
  );
  await expect(fields.locator('[data-field="chart"]')).toHaveAttribute(
    "data-value",
    JSON.stringify(CHART),
  );
  await expect(fields.locator('[data-field="candles"]')).toHaveAttribute(
    "data-value",
    JSON.stringify(SERIES.candles),
  );
  await expect(fields.locator('[data-field="ema_mid"]')).toHaveAttribute(
    "data-value",
    JSON.stringify(SERIES.ema_mid),
  );
  await expect(fields.locator('[data-field="panel.indicator_code"]')).toHaveAttribute(
    "data-value",
    JSON.stringify(SERIES.panel.indicator_code),
  );
  await expect(fields.locator('[data-field="levels"]')).toHaveAttribute(
    "data-value",
    JSON.stringify(SERIES.levels),
  );
});
