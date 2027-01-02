import { describe, expect, it } from "bun:test";

import type { RunReport } from "./types";

(globalThis as Record<string, unknown>).$state = <T>(value: T) => value;

const modulePath: string = "./runsPanel.svelte.ts";
const { RunsReportCache } = await import(modulePath);

function report(totalReturn: number): RunReport {
  return {
    run_id: "sha256:" + "a".repeat(64),
    status: "succeeded",
    data_version: "sha256:" + "b".repeat(64),
    config_hash: null,
    model_artifact_id: null,
    digest: "sha256:" + "c".repeat(64),
    available: true,
    note: null,
    metrics: {
      initial_cash: 10_000,
      final_equity: 10_000 * (1 + totalReturn),
      total_return: totalReturn,
      realized_pnl: 0,
      unrealized_pnl: 0,
      gross_pnl: 0,
      net_pnl: 0,
      execution_fees: 0,
      commission: 0,
      funding_paid: 0,
      funding_received: 0,
      max_drawdown: 0.1,
      max_drawdown_duration_bars: 3,
      trades: 4,
      wins: 2,
      losses: 2,
      win_rate: 0.5,
      profit_factor: 1.5,
      average_trade: 0.1,
      average_hold_bars: 5,
      exposure: 0.5,
      halted: false,
      monthly_returns: [],
    },
  };
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

describe("RunsReportCache", () => {
  it("reads a succeeded visible row once and returns its metrics", async () => {
    let calls = 0;
    const cache = new RunsReportCache(
      () => 1,
      async () => {
        calls += 1;
        return report(0.25);
      },
    );
    cache.requestVisible([
      { run_id: "run-1", status: "succeeded" },
      { run_id: "run-1", status: "succeeded" },
      { run_id: "run-2", status: "running" },
    ]);
    await Promise.resolve();
    await Promise.resolve();
    expect(calls).toBe(1);
    expect(cache.metricsFor("run-1").total_return).toBe(0.25);
    expect(cache.metricsFor("run-2").total_return).toBeNull();
  });

  it("does not cache a failed read and allows an explicit retry", async () => {
    let calls = 0;
    const cache = new RunsReportCache(
      () => 1,
      async () => {
        calls += 1;
        if (calls === 1) throw new Error("temporary");
        return report(0.5);
      },
    );
    cache.requestVisible([{ run_id: "run-1", status: "succeeded" }]);
    await Promise.resolve();
    await Promise.resolve();
    expect(calls).toBe(1);
    expect(cache.metricsFor("run-1").total_return).toBeNull();
    cache.retryFailedReports();
    await Promise.resolve();
    await Promise.resolve();
    expect(calls).toBe(2);
    expect(cache.metricsFor("run-1").total_return).toBe(0.5);
  });

  it("drops a stale response after the profile scope changes", async () => {
    let generation = 1;
    const pending = deferred<RunReport>();
    const cache = new RunsReportCache(
      () => generation,
      () => pending.promise,
    );
    cache.requestVisible([{ run_id: "run-1", status: "succeeded" }]);
    generation += 1;
    cache.reset();
    pending.resolve(report(0.9));
    await Promise.resolve();
    await Promise.resolve();
    expect(cache.metricsFor("run-1").total_return).toBeNull();
  });

  it("reset clears cached reports and in-flight ownership", async () => {
    const cache = new RunsReportCache(() => 1, async () => report(0.75));
    cache.requestVisible([{ run_id: "run-1", status: "succeeded" }]);
    await Promise.resolve();
    await Promise.resolve();
    expect(cache.metricsFor("run-1").total_return).toBe(0.75);
    cache.reset();
    expect(cache.metricsFor("run-1").total_return).toBeNull();
  });
});
