import { afterEach, describe, expect, it } from "bun:test";

import {
  archivePath,
  archiveRun,
  baselinePath,
  baselinesPath,
  canCreate,
  defaultCreateValues,
  comparePath,
  compareRun,
  createRun,
  decideRun,
  eraseRun,
  eraseRunPath,
  invalidationsPath,
  RESEARCH_LIST_LIMIT,
  runsPath,
  submitRun,
  validateRun,
  type CreateImprovement,
} from "./research";

const original = globalThis.fetch;

afterEach(() => {
  globalThis.fetch = original;
});

interface Seen {
  url: string;
  method: string;
  body: string | null;
}

function install(response: unknown): Seen[] {
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    seen.push({
      url: String(input),
      method: init?.method ?? "GET",
      body: typeof init?.body === "string" ? init.body : null,
    });
    return new Response(JSON.stringify(response), {
      status: 200,
      headers: { "content-type": "application/json" },
    });
  }) as unknown as typeof fetch;
  return seen;
}

function draft(): CreateImprovement {
  return {
    tier: "model",
    hypothesis: "the fixture hypothesis",
    partition: "model_dev",
    data_version: "sha256:" + "c".repeat(64),
    config_id: "cfg_abc",
    criteria_id: null,
    green_criteria: { return_target: 0.1 },
    baseline: null,
    code_commit: "c236539f",
    seed: 0,
    analytics: true,
  };
}

describe("research API paths", () => {
  it("builds filtered list, comparison, and registry paths", () => {
    expect(runsPath({ tier: "model", state: "created", limit: 5 })).toBe(
      "/research/runs?tier=model&state=created&limit=5",
    );
    expect(runsPath({ limit: -5 })).toBe("/research/runs?limit=50");
    expect(runsPath({ limit: 9999 })).toBe("/research/runs?limit=200");
    expect(runsPath()).toBe("/research/runs");
    expect(comparePath("MODEL-2026-11-17-01", "MODEL-2026-11-04-04..05")).toBe(
      "/research/runs/MODEL-2026-11-17-01/compare?baseline=MODEL-2026-11-04-04..05",
    );
    expect(comparePath("MODEL-2026-11-17-01")).toBe(
      "/research/runs/MODEL-2026-11-17-01/compare",
    );
    expect(baselinesPath()).toBe("/research/baselines");
    expect(baselinePath("model")).toBe("/research/baselines/model");
    expect(invalidationsPath()).toBe("/research/invalidations");
    expect(RESEARCH_LIST_LIMIT).toBe(50);
    expect(archivePath("MODEL-2026-11-17-01")).toBe(
      "/research/runs/MODEL-2026-11-17-01/archive",
    );
    expect(eraseRunPath("MODEL-2026-11-17-01")).toBe(
      "/research/runs/MODEL-2026-11-17-01?confirm=MODEL-2026-11-17-01",
    );
  });

  it("requires the pre-registration fields before enabling create", () => {
    expect(canCreate(draft())).toBe(true);
    expect(canCreate({ ...draft(), hypothesis: " " })).toBe(false);
    expect(canCreate({ ...draft(), data_version: "" })).toBe(false);
    expect(canCreate({ ...draft(), config_id: "" })).toBe(false);
    expect(canCreate({ ...draft(), green_criteria: {} })).toBe(false);
    expect(canCreate({ ...draft(), seed: -1 })).toBe(false);
  });

  it("sends the model_confirmation partition in a create request", async () => {
    const seen = install({});
    await createRun({ ...draft(), partition: "model_confirmation" });
    expect(seen).toHaveLength(1);
    expect(seen[0]!.url).toBe("/api/v1/research/runs");
    expect(JSON.parse(seen[0]!.body!)).toMatchObject({
      tier: "model",
      partition: "model_confirmation",
    });
  });

  it("requires criteria for strategy and portfolio but not model", () => {
    expect(canCreate({ ...draft(), tier: "model", criteria_id: null })).toBe(true);
    expect(
      canCreate({
        ...draft(),
        tier: "strategy",
        partition: "strategy_dev",
        criteria_id: null,
      }),
    ).toBe(false);
    expect(
      canCreate({
        ...draft(),
        tier: "portfolio",
        partition: "portfolio_dev",
        criteria_id: " ",
      }),
    ).toBe(false);
    expect(
      canCreate({
        ...draft(),
        tier: "strategy",
        partition: "strategy_dev",
        criteria_id: "criteria_1",
      }),
    ).toBe(true);
  });

  it("posts the create, submit, compare, and decision requests once each", async () => {
    const created = {
      improvement_id: "MODEL-2026-11-17-01",
      tier: "model",
      state: "created",
      decision: null,
      created_at: "2026-11-17T00:00:00Z",
      submitted_at: null,
      decided_at: null,
      decision_note: null,
      manifest: {
        schema: "quantrule.improvement-run/v3",
        improvement_id: "MODEL-2026-11-17-01",
        tier: "model",
        hypothesis: "the fixture hypothesis",
        created_utc: "2026-11-17T00:00:00Z",
        changed: "model",
        frozen: ["strategy", "portfolio"],
        partition: "model_dev",
        data_version: "sha256:" + "c".repeat(64),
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
      pipeline_run_id: null,
      canonical_digest: null,
    };
    let seen = install(created);
    await createRun(draft());
    expect(seen).toHaveLength(1);
    expect(seen[0]!.url).toBe("/api/v1/research/runs");
    expect(seen[0]!.method).toBe("POST");
    expect(JSON.parse(seen[0]!.body!)).toMatchObject({
      tier: "model",
      partition: "model_dev",
      config_id: "cfg_abc",
    });

    seen = install({ ...created, state: "submitted" });
    await submitRun("MODEL-2026-11-17-01");
    expect(seen[0]!.url).toBe(
      "/api/v1/research/runs/MODEL-2026-11-17-01/submit",
    );
    expect(seen[0]!.method).toBe("POST");

    seen = install({
      improvement_id: "MODEL-2026-11-17-01",
      tier: "model",
      candidate_run_id: "sha256:" + "b".repeat(64),
      baseline_id: null,
      candidate_digest: null,
      baseline_digest: null,
      rows: [],
      note: null,
    });
    await compareRun("MODEL-2026-11-17-01", "MODEL-2026-11-04-04..05");
    expect(seen[0]!.url).toBe(
      "/api/v1/research/runs/MODEL-2026-11-17-01/compare?baseline=MODEL-2026-11-04-04..05",
    );

    seen = install({ ...created, state: "decided", decision: "rejected" });
    await decideRun("MODEL-2026-11-17-01", "rejected", "the fixture failed");
    expect(seen[0]!.url).toBe(
      "/api/v1/research/runs/MODEL-2026-11-17-01/decision",
    );
    expect(JSON.parse(seen[0]!.body!)).toEqual({
      decision: "rejected",
      note: "the fixture failed",
    });
  });

  it("posts the preflight dry-run without changing the request", async () => {
    const seen = install({
      valid: true,
      tier: "model",
      partition: "model_dev",
      holdout_access: "none",
      config_from: "2018-01-01",
      config_to: "2020-12-31",
      dataset_first_bar: 1_546_300_800,
      dataset_last_bar: 1_609_459_200,
      fee_rate: 0,
      slippage_bps: 1.5,
      checks: [{ id: "config", passed: true, message: null }],
    });
    await validateRun(draft());
    expect(seen).toHaveLength(1);
    expect(seen[0]!.url).toBe("/api/v1/research/validate");
    expect(seen[0]!.method).toBe("POST");
    expect(JSON.parse(seen[0]!.body!)).toMatchObject({
      tier: "model",
      partition: "model_dev",
      green_criteria: { return_target: 0.1 },
    });
  });

  it("archives and erases only through their generated paths", async () => {
    let seen = install({});
    await archiveRun("MODEL-2026-11-17-01");
    expect(seen[0]!.url).toBe(
      "/api/v1/research/runs/MODEL-2026-11-17-01/archive",
    );
    expect(seen[0]!.method).toBe("POST");

    seen = install({});
    await eraseRun("MODEL-2026-11-17-01", "MODEL-2026-11-17-01");
    expect(seen[0]!.url).toBe(
      "/api/v1/research/runs/MODEL-2026-11-17-01?confirm=MODEL-2026-11-17-01",
    );
    expect(seen[0]!.method).toBe("DELETE");
  });

  it("refuses an erase whose confirmation differs", async () => {
    const seen = install({});
    await expect(
      eraseRun("MODEL-2026-11-17-01", "MODEL-2026-11-17-02"),
    ).rejects.toThrow("confirmation");
    expect(seen).toHaveLength(0);
  });
});

describe("research create defaults", () => {
  it("does not enable analytics without a contract default", () => {
    expect(defaultCreateValues().analytics).toBeNull();
  });
});
