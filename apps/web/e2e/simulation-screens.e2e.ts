import { expect, test } from "@playwright/test";
import type { Route } from "@playwright/test";
import { installFixture } from "./fixtures";
import {
  CHECK,
  DIGEST,
  STAMP,
  detail,
  installServer,
  markBarOne,
  openRun,
  openSimulation,
  oracleMarks,
  seededRun,
  series,
  summary,
} from "./simulation-fixtures";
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
  await expect(page.getByTestId("meta-row-0")).toContainText("1.25%");
  await expect(page.getByTestId("meta-candidate")).toContainText("none");
  await page.getByTestId("meta-jump-0").click();
  await expect(page.getByTestId("bar-readout")).toHaveText("Bar 2");
});

test("the meta panel formats fraction metrics as percentages", async ({ page }) => {
  const run = seededRun("marking");
  await installServer(page, run);
  const metaPath = `/simulation/runs/${run.sim_id}/meta`;
  await page.route("**/api/v1/**", async (route) => {
    const path = decodeURIComponent(new URL(route.request().url()).pathname).replace(
      "/api/v1",
      "",
    );
    if (path !== metaPath) {
      await route.fallback();
      return;
    }
    const cell = {
      side: "long",
      ema_stack: 1,
      atr_bucket: 1,
      n: 12,
      mean_return: 0.01,
      hit_rate: 0.5833,
      mean_mfe: 1.2,
      mean_mae: 0.5,
    };
    await route.fulfill({
      json: {
        sim_id: run.sim_id,
        timeframe_secs: 900,
        horizon_bars: 20,
        min_cell: 30,
        origin: "human",
        label_window: { from: "2018-01-01T00:00:00Z", to: "2019-12-31T23:59:59Z" },
        check_window: { from: "2020-01-01T00:00:00Z", to: "2022-12-31T23:59:59Z" },
        rows: [],
        unmatched: 0,
        cells: [cell],
        candidate: cell,
        check: {
          cell,
          filtered: {
            n: 31,
            mean_net: 0.012,
            hit_rate: 0.6129,
            half_years: [],
            positive_half_years: 3,
          },
          control: {
            n: 40,
            mean_net: -0.004,
            hit_rate: 0.475,
            half_years: [],
            positive_half_years: 2,
          },
          underpowered: false,
          verdict: "survives",
        },
        claim: "meta percent fixture",
      },
    });
  });
  await openRun(page, run);
  await expect(page.getByTestId("meta-candidate")).toContainText(
    "mean 1.00% · hit 58.33%",
  );
  const cells = page.getByTestId("meta-cells").locator("tbody tr");
  await expect(cells).toContainText("1.00%");
  await expect(cells).toContainText("58.33%");
  const check = page.getByTestId("meta-check");
  await expect(check).toContainText("mean_net=1.20% hit_rate=61.29%");
  await expect(check).toContainText("mean_net=-0.40% hit_rate=47.50%");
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
  await expect(page.getByTestId("simulation-cli-source")).toContainText(
    "quantrule simulation series sim_created",
  );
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
  const decisionConfirm = page.getByTestId("sim-decision-confirm");
  await expect(decisionConfirm.getByTestId("command-preview")).toContainText(
    "quantrule simulation decide",
  );
  await expect(decisionConfirm.getByTestId("command-preview")).toContainText(
    "The boundary holds",
  );
  await decisionConfirm.getByRole("button", { name: "Confirm" }).click();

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

test("the check panel formats mean net as a percentage without an R label", async ({
  page,
}) => {
  const run = seededRun("checked");
  const server = await installServer(page, run);
  const side = CHECK.sides[0]!;
  server.check = {
    ...CHECK,
    mean_net: 0.01,
    control_mean_net: -0.005,
    sides: [
      {
        ...side,
        filtered: { ...side.filtered, mean_net: 0.01 },
        control: { ...side.control, mean_net: -0.005 },
      },
    ],
  };
  await openRun(page, run);

  const table = page.getByTestId("sim-check-table");
  await expect(table).toContainText("Mean net");
  await expect(table).toContainText("Control mean");
  await expect(table).not.toContainText("(R)");
  await expect(table.locator('[data-field="mean_net"]')).toHaveText("1.00%");
  await expect(table.locator('[data-field="control_mean_net"]')).toHaveText("-0.50%");

  const sidePanel = page.getByTestId("sim-check-side-long");
  await expect(sidePanel).toContainText("Filtered mean");
  await expect(sidePanel).toContainText("Control mean");
  await expect(sidePanel).not.toContainText("(R)");
  await expect(sidePanel.locator('[data-field="filtered.mean_net"]')).toHaveText("1.00%");
  await expect(sidePanel.locator('[data-field="control.mean_net"]')).toHaveText("-0.50%");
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

test("chart undo previews and confirms before unmarking", async ({ page }) => {
  const run = seededRun("marking");
  const server = await installServer(page, run);
  await openRun(page, run);
  await markBarOne(page, "posted in this session");
  await expect(page.getByTestId("sim-marks").locator("tbody tr")).toHaveCount(1);

  await page.getByTestId("mark-undo").click();
  const confirm = page.getByTestId("sim-mark-undo-confirm");
  await expect(confirm.getByTestId("command-preview")).toContainText(
    "quantrule simulation unmark",
  );
  await confirm.getByRole("button", { name: "Cancel" }).click();
  await expect(page.getByTestId("sim-marks").locator("tbody tr")).toHaveCount(1);
  expect(server.run?.marks).toHaveLength(1);

  await page.getByTestId("mark-undo").click();
  await page
    .getByTestId("sim-mark-undo-confirm")
    .getByRole("button", { name: "Confirm" })
    .click();
  await expect(page.getByTestId("sim-marks").locator("tbody tr")).toHaveCount(0);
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

test("a simulation run is addressable, survives reload, and clears its URL on Back", async ({
  page,
}) => {
  const run = seededRun("marking");
  await installServer(page, run);
  await openSimulation(page);
  await page.getByRole("button", { name: `Open ${run.sim_id}` }).click();
  await expect(page.getByTestId("simulation-run")).toBeVisible();
  await expect
    .poll(() => new URL(page.url()).hash)
    .toBe(`#/simulation/${encodeURIComponent(run.sim_id)}`);

  await page.reload();
  await expect(page.getByTestId("simulation-run")).toBeVisible();

  await page.getByTestId("sim-back").click();
  await expect(page.getByTestId("simulation-runs")).toBeVisible();
  await expect.poll(() => new URL(page.url()).hash).toBe("#/simulation");
});

test("the meta panel reloads after a mark mutation", async ({ page }) => {
  const run = seededRun("marking");
  const server = await installServer(page, run);
  await openRun(page, run);
  await expect(page.getByTestId("meta-no-rows")).toBeVisible();
  server.metaRows = true;
  await markBarOne(page, "refresh meta");
  await expect(page.getByTestId("meta-row-0")).toBeVisible();
});

test("a deferred meta response cannot replace the second run's meta", async ({ page }) => {
  const first = seededRun("marking");
  first.sim_id = "sim_meta_a";
  first.premise = "premise A";
  const second = seededRun("marking");
  second.sim_id = "sim_meta_b";
  second.premise = "premise B";
  let releaseFirst!: () => void;
  const firstGate = new Promise<void>((resolve) => {
    releaseFirst = resolve;
  });
  let firstMetaStarted = false;

  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      const decoded = decodeURIComponent(path);
      const method = route.request().method();
      if (decoded === "/simulation/runs" && method === "GET") {
        await route.fulfill({ json: [summary(first), summary(second)] });
        return true;
      }
      const run =
        decoded === `/simulation/runs/${first.sim_id}` ||
        decoded.startsWith(`/simulation/runs/${first.sim_id}/`)
          ? first
          : decoded === `/simulation/runs/${second.sim_id}` ||
              decoded.startsWith(`/simulation/runs/${second.sim_id}/`)
            ? second
            : null;
      if (run === null) {
        return false;
      }
      const suffix = decoded.slice(`/simulation/runs/${run.sim_id}`.length);
      if (suffix === "" && method === "GET") {
        await route.fulfill({ json: detail(run) });
        return true;
      }
      if (suffix === "/windows" && method === "POST") {
        await route.fulfill({ json: { windows: run.windows } });
        return true;
      }
      if (suffix.startsWith("/windows/") && suffix.endsWith("/series")) {
        const chart = Number(decoded.split("/").at(-2));
        await route.fulfill({ json: series(run, chart) });
        return true;
      }
      if (suffix === "/marks" && method === "GET") {
        await route.fulfill({ json: { marks: run.marks } });
        return true;
      }
      if (suffix === "/check" && method === "GET") {
        await route.fulfill({
          status: 404,
          json: {
            error: { code: "simulation.check_absent", message: "the run has no stored check" },
          },
        });
        return true;
      }
      if (suffix === "/meta" && method === "GET") {
        if (run === first) {
          firstMetaStarted = true;
          await firstGate;
        }
        await route.fulfill({
          json: {
            sim_id: run.sim_id,
            timeframe_secs: run === first ? 900 : 1800,
            horizon_bars: 20,
            min_cell: 30,
            origin: "human",
            label_window: { from: "2018-01-01T00:00:00Z", to: "2019-12-31T23:59:59Z" },
            check_window: { from: "2020-01-01T00:00:00Z", to: "2022-12-31T23:59:59Z" },
            rows: [],
            unmatched: 0,
            cells: [],
            candidate: null,
            check: null,
            claim: `meta for ${run.sim_id}`,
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
  await expect.poll(() => firstMetaStarted).toBe(true);

  await page.evaluate((id) => {
    window.location.hash = `#/simulation/${encodeURIComponent(id)}`;
  }, second.sim_id);
  await expect(page.getByTestId("meta-claim")).toContainText("meta for sim_meta_b");
  releaseFirst();
  await page.waitForTimeout(100);
  await expect(page.getByTestId("meta-claim")).toContainText("meta for sim_meta_b");
  await expect(page.getByTestId("meta-claim")).not.toContainText("meta for sim_meta_a");
});

test("the run list renders summaries without per-row detail reads", async ({ page }) => {
  const first = seededRun("draft");
  first.sim_id = "sim_list_a";
  first.premise = "list A";
  const second = seededRun("marking");
  second.sim_id = "sim_list_b";
  second.premise = "list B";
  const detailReads: string[] = [];

  await installFixture(page, {
    routes: async (path: string, route: Route) => {
      const decoded = decodeURIComponent(path);
      const method = route.request().method();
      if (decoded === "/simulation/runs" && method === "GET") {
        await route.fulfill({ json: [summary(first), summary(second)] });
        return true;
      }
      if (decoded.startsWith("/simulation/runs/") && method === "GET") {
        detailReads.push(decoded);
        return false;
      }
      return false;
    },
  });

  await openSimulation(page);
  await expect(page.getByTestId("simulation-table")).toContainText("list A");
  await expect(page.getByTestId("simulation-table")).toContainText("list B");
  await page.waitForTimeout(100);
  expect(detailReads).toEqual([]);
});

test("the mark-origin filter keeps the server review counts and matrix", async ({ page }) => {
  const run = seededRun("reviewed");
  run.marks = [
    {
      mark_id: "human-1",
      chart: 0,
      bar: 2,
      marked_time_utc: STAMP,
      action: "entry",
      quality: "good",
      side: "long",
      origin: "human",
      note: "paired with the oracle",
    },
    ...oracleMarks(run),
  ];
  await installServer(page, run);
  await openRun(page, run);

  await expect(page.getByTestId("sim-review-human-total")).toHaveText("1");
  await expect(page.getByTestId("sim-review-oracle-total")).toHaveText("2");
  await expect(page.getByTestId("sim-review-matrix")).toBeVisible();
  await expect(page.getByTestId("sim-review-cell-good-good")).toHaveAttribute("data-count", "1");
  await expect(page.getByTestId("sim-review-oracle-only")).toContainText("1 oracle only");

  await page.getByLabel("Mark origin filter").selectOption("human");
  await expect(page.getByTestId("sim-marks").locator('[data-origin="human"]')).toHaveCount(1);
  await expect(page.getByTestId("sim-marks").locator('[data-origin="oracle"]')).toHaveCount(0);
  await expect(page.getByTestId("sim-review-human-total")).toHaveText("1");
  await expect(page.getByTestId("sim-review-oracle-total")).toHaveText("2");
  await expect(page.getByTestId("sim-review-matrix")).toBeVisible();
  await expect(page.getByTestId("sim-review-cell-good-good")).toHaveAttribute("data-count", "1");
});
