import { expect, test } from "@playwright/test";
import { openScreen } from "./navigation";
import { installFixture } from "./fixtures";

const DATA = "sha256:" + "c".repeat(64);

const DATASETS = [
  {
    data_version: DATA,
    name: "candles.csv",
    candles: 3,
    first_bar: 1_704_067_200,
    last_bar: 1_704_067_320,
    bytes: 96,
  },
];

const TIMEFRAMES = {
  data_version: DATA,
  timeframes: [
    { timeframe: "1m", bars: 3, partial_buckets: 0, gaps: 0, missing: 0, first_bar: 1_704_067_200, last_bar: 1_704_067_320 },
    { timeframe: "5m", bars: 1, partial_buckets: 1, gaps: 0, missing: 0, first_bar: 1_704_067_200, last_bar: 1_704_067_200 },
  ],
};

const COVERAGE = {
  data_version: DATA,
  first_bar: 1_704_067_200,
  last_bar: 1_704_067_320,
  timeframes: [
    { timeframe: "1m", bars: 3, partial_buckets: 0, gaps: 0, missing: 0, coverage_share: 1, first_bar: 1_704_067_200, last_bar: 1_704_067_320 },
  ],
  partitions: [
    { partition: "strategy_validation", from: "2024-01-01", to: "2024-12-31", overlap_from: "2024-01-01T00:00:00Z", overlap_to: "2024-01-02T00:00:00Z", overlap_days: 1, covered: true, instruments: ["BTCUSD", "ETHUSD", "XAUUSD"] },
    { partition: "model_confirmation", from: "2023-01-01", to: "2023-12-31", overlap_from: null, overlap_to: null, overlap_days: 0, covered: false, instruments: ["EURUSD", "XAUUSD"] },
  ],
  holdout_covered: false,
  excluded_2023: false,
};

const EVENTS = {
  data_version: DATA,
  timeframe: "5m",
  events: [
    {
      event_code: 1,
      event_type: 1,
      event_subtype: 2,
      source: 2,
      occurred_bar: 10,
      available_bar: 11,
      direction: 1,
      reference_code: 7,
      primary_value: 101.5,
      reference_value: 100,
    },
    {
      event_code: 8,
      event_type: 3,
      event_subtype: 1,
      source: 4,
      occurred_bar: 11,
      available_bar: 12,
      direction: -1,
      reference_code: null,
      primary_value: 48.25,
      reference_value: null,
    },
  ],
};

test("inspects candles, timeframes, and events", async ({ page }) => {
  await installFixture(page, {
    routes: async (path, route) => {
      if (path === "/catalog/datasets") {
        await route.fulfill({ json: DATASETS });
        return true;
      }
      if (path === "/inspect/candles") {
        await route.fulfill({ json: DATASETS[0] });
        return true;
      }
      if (path === "/inspect/timeframes") {
        await route.fulfill({ json: TIMEFRAMES });
        return true;
      }
      if (path === "/inspect/coverage") {
        await route.fulfill({ json: COVERAGE });
        return true;
      }
      if (path === "/inspect/events") {
        await route.fulfill({ json: EVENTS });
        return true;
      }
      return false;
    },
  });

  await page.goto("/");
  await openScreen(page, "Inspect");
  await expect(page.getByTestId("inspect-modes")).toContainText("Candles");
  await expect(page.getByTestId("inspect-modes")).toContainText("Timeframes");
  await expect(page.getByTestId("inspect-modes")).toContainText("Coverage");
  await expect(page.getByTestId("inspect-modes")).toContainText("Events");
  await expect(page.getByLabel("Data version")).toHaveValue(DATA);

  await page.locator("form.controls").getByRole("button", { name: "Inspect" }).click();
  await expect(page.getByRole("heading", { name: "Candles" })).toBeVisible();
  const candles = page.getByTestId("inspect-candles");
  await expect(candles.locator('[data-field="candles"]')).toHaveText("3");
  await expect(candles.locator('[data-field="first_bar"]')).toHaveText("2024-01-01 00:00:00Z");
  await expect(candles.locator('[data-field="first_bar"]')).toHaveAttribute(
    "data-value",
    "1704067200",
  );
  const candleTile = candles.locator(".stat", { hasText: "Candles" });
  await expect(candleTile).toHaveJSProperty("tagName", "DIV");
  await expect(candleTile).not.toHaveAttribute("role", "button");
  await expect(candleTile).not.toHaveAttribute("tabindex");
  await expect(candles.getByRole("button", { name: /^Candles:/ })).toHaveCount(0);

  await page.getByLabel("Inspection").selectOption("timeframes");
  await page.locator("form.controls").getByRole("button", { name: "Inspect" }).click();
  await expect(
    page.getByTestId("inspect-timeframes").getByRole("heading", { name: "Timeframes" }),
  ).toBeVisible();
  const ladder = page.getByTestId("inspect-timeframes");
  await expect(ladder.locator('[data-field="timeframes[0].timeframe"]')).toHaveText("1m");
  await expect(ladder.locator('[data-field="timeframes[0].bars"]')).toHaveText("3");
  await expect(ladder.locator('[data-field="timeframes[0].partial_buckets"]')).toHaveText("0");
  await expect(ladder.locator('[data-field="timeframes[1].timeframe"]')).toHaveText("5m");
  await expect(ladder.locator('[data-field="timeframes[1].partial_buckets"]')).toHaveText("1");

  await page.getByLabel("Inspection").selectOption("coverage");
  await page.locator("form.controls").getByRole("button", { name: "Inspect" }).click();
  await expect(page.getByRole("heading", { name: "Coverage" })).toBeVisible();
  const coverage = page.getByTestId("inspect-coverage");
  await expect(coverage).toContainText("1m");
  await expect(coverage).toContainText("strategy_validation");
  const partitions = page.getByTestId("inspect-partitions");
  await expect(partitions).toContainText("Instruments");
  await expect(partitions).toContainText("covered");
  await expect(
    partitions.locator("tr", { hasText: "strategy_validation" }).locator('[data-field="instruments"]'),
  ).toHaveText("BTCUSD, ETHUSD, XAUUSD");
  const confirmation = partitions.locator("tr", { hasText: "model_confirmation" });
  await expect(confirmation.locator('[data-field="instruments"]')).toHaveText("EURUSD, XAUUSD");
  await expect(confirmation).toContainText("outside");
  await expect(confirmation).not.toContainText("covered");
  await expect(confirmation).not.toContainText("BTCUSD");

  await page.getByLabel("Inspection").selectOption("events");
  await page.locator("form.controls").getByRole("button", { name: "Inspect" }).click();
  await expect(page.getByRole("heading", { name: "Events — 5m" })).toBeVisible();
  const events = page.getByTestId("inspect-events");
  const table = page.getByTestId("inspect-event-table");
  await expect(table).toContainText("level.test");
  await expect(table).toContainText("Level");
  await expect(table).toContainText("cross");
  await expect(table).toContainText("EMA mid");
  await expect(table).toContainText("up");
  await expect(table).toContainText("signal.rsi_threshold");
  await expect(table).toContainText("Signal");
  await expect(table).toContainText("threshold crossing");
  await expect(table).toContainText("RSI");
  await expect(table).toContainText("down");
  await expect(events.locator('[data-field="events[0].event_type"]')).toHaveText("Level");
  await expect(events.locator('[data-field="events[0].occurred_bar"]')).toHaveText("10");
  await expect(events.locator('[data-field="events[0].reference_code"]')).toHaveText("7");
  await expect(events.locator('[data-field="events[0].primary_value"]')).toHaveText("101.5");
  await expect(events.locator('[data-field="events[0].reference_value"]')).toHaveText("100");
  await expect(events.locator('[data-field="events[1].event_type"]')).toHaveText("Signal");
  await expect(events.locator('[data-field="events[1].available_bar"]')).toHaveText("12");
  await expect(events.locator('[data-field="events[1].direction"]')).toHaveText("down");
});
