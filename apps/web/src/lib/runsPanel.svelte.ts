/**
 * Controllers for the runs panel's report metrics and bulk actions.
 *
 * The report cache reads one visible succeeded run once and exposes its four
 * list metrics; the bulk controller owns selection, archive progress, and
 * comparison for the runs list. The panel keeps polling, filters, sorting,
 * columns, and the table presentation.
 */

import { call, errorText } from "./api";
import { archive } from "./history";
import { compareRun } from "./runs";
import type { RunComparison, RunReport } from "./types";

/** The four report metrics shown in the runs table. */
export interface ListMetrics {
  total_return: number | null;
  max_drawdown: number | null;
  trades: number | null;
  profit_factor: number | null;
}

/** One failed bulk archive item. */
export interface BulkFailure {
  id: string;
  message: string;
}

/** Loads one report; tests inject a deterministic loader. */
export type ReportLoader = (runId: string) => Promise<RunReport>;

/** Reads and caches per-run report metrics for visible rows. */
export class RunsReportCache {
  reportCache = $state<Record<string, RunReport | null>>({});
  private readonly requestedReports = new Set<string>();
  private readonly failedReports = new Set<string>();
  private readonly scopeGeneration: () => number;
  private readonly loadReport: ReportLoader;

  constructor(scopeGeneration: () => number, loadReport?: ReportLoader) {
    this.scopeGeneration = scopeGeneration;
    this.loadReport =
      loadReport ??
      ((runId) => call<RunReport>(`/runs/${encodeURIComponent(runId)}/report`));
  }

  reset(): void {
    this.reportCache = {};
    this.requestedReports.clear();
    this.failedReports.clear();
  }

  metricsFor(runId: string): ListMetrics {
    const report = this.reportCache[runId];
    const metrics = report?.available ? report.metrics : null;
    return {
      total_return: metrics?.total_return ?? null,
      max_drawdown: metrics?.max_drawdown ?? null,
      trades: metrics?.trades ?? null,
      profit_factor: metrics?.profit_factor ?? null,
    };
  }

  requestVisible(rows: readonly { run_id: string; status: string }[]): void {
    for (const row of rows) {
      if (
        row.status !== "succeeded" ||
        this.requestedReports.has(row.run_id) ||
        this.failedReports.has(row.run_id)
      ) {
        continue;
      }
      this.requestedReports.add(row.run_id);
      void this.readReport(row.run_id);
    }
  }

  retryFailedReports(): void {
    const ids = [...this.failedReports];
    this.failedReports.clear();
    for (const id of ids) {
      this.requestedReports.delete(id);
      void this.readReport(id);
    }
  }

  private async readReport(runId: string): Promise<void> {
    const at = this.scopeGeneration();
    try {
      const report = await this.loadReport(runId);
      if (at !== this.scopeGeneration()) {
        return;
      }
      this.reportCache = { ...this.reportCache, [runId]: report };
      this.failedReports.delete(runId);
    } catch {
      if (at !== this.scopeGeneration()) {
        return;
      }
      this.reportCache = { ...this.reportCache, [runId]: null };
      this.requestedReports.delete(runId);
      this.failedReports.add(runId);
    }
  }
}

/** Selection, archive progress, and comparison for the runs list. */
export class RunsBulkController {
  selected = $state<Set<string>>(new Set());
  bulkBusy = $state(false);
  bulkError = $state<string | null>(null);
  bulkNote = $state<string | null>(null);
  bulkProgress = $state<{ done: number; total: number } | null>(null);
  bulkFailures = $state<BulkFailure[]>([]);
  swapped = $state(false);
  comparison = $state<RunComparison | null>(null);

  readonly selectedIds = $derived([...this.selected]);
  readonly candidateId = $derived(
    this.swapped ? this.selectedIds[1] ?? "" : this.selectedIds[0] ?? "",
  );
  readonly baselineId = $derived(
    this.swapped ? this.selectedIds[0] ?? "" : this.selectedIds[1] ?? "",
  );

  private readonly scopeGeneration: () => number;
  private readonly loadRuns: () => Promise<void>;
  private readonly pageRunIds: () => string[];

  constructor(
    scopeGeneration: () => number,
    loadRuns: () => Promise<void>,
    pageRunIds: () => string[],
  ) {
    this.scopeGeneration = scopeGeneration;
    this.loadRuns = loadRuns;
    this.pageRunIds = pageRunIds;
  }

  reset(): void {
    this.selected = new Set();
    this.comparison = null;
    this.swapped = false;
    this.bulkBusy = false;
    this.bulkError = null;
    this.bulkNote = null;
    this.bulkProgress = null;
    this.bulkFailures = [];
  }

  toggleSelected(key: string, checked: boolean): void {
    const next = new Set(this.selected);
    if (checked) next.add(key);
    else next.delete(key);
    this.selected = next;
    this.comparison = null;
    this.swapped = false;
  }

  toggleAll(checked: boolean): void {
    this.selected = checked ? new Set(this.pageRunIds()) : new Set();
    this.comparison = null;
    this.swapped = false;
  }

  async archiveSelected(): Promise<void> {
    const at = this.scopeGeneration();
    const ids = [...this.selected];
    if (ids.length === 0) {
      this.bulkError = "Select at least one run.";
      return;
    }
    if (this.bulkBusy) {
      return;
    }
    this.bulkBusy = true;
    this.bulkError = null;
    this.bulkNote = null;
    this.bulkFailures = [];
    this.bulkProgress = { done: 0, total: ids.length };
    const failures: BulkFailure[] = [];
    let archived = 0;
    try {
      for (const runId of ids) {
        if (at !== this.scopeGeneration()) {
          return;
        }
        try {
          await archive("run", runId);
          archived += 1;
        } catch (error) {
          failures.push({
            id: runId,
            message: errorText(error),
          });
          this.bulkFailures = [...failures];
        }
        if (at !== this.scopeGeneration()) {
          return;
        }
        this.bulkProgress = { done: archived + failures.length, total: ids.length };
      }
      const failedIds = new Set(failures.map((failure) => failure.id));
      this.selected = new Set(ids.filter((id) => failedIds.has(id)));
      this.bulkFailures = failures;
      this.bulkProgress = null;
      if (failures.length === 0) {
        this.bulkNote = `Archived ${archived} run${archived === 1 ? "" : "s"}.`;
      } else {
        this.bulkNote = `Archived ${archived} of ${ids.length} runs; ${failures.length} failed.`;
      }
      this.comparison = null;
      await this.loadRuns();
    } finally {
      if (at === this.scopeGeneration()) {
        this.bulkBusy = false;
      }
    }
  }

  async compareSelected(): Promise<void> {
    const at = this.scopeGeneration();
    const candidate = this.candidateId;
    const baseline = this.baselineId;
    if (candidate === "" || baseline === "") {
      this.bulkError = "Select exactly two runs to compare.";
      return;
    }
    this.bulkBusy = true;
    this.bulkError = null;
    this.bulkNote = null;
    try {
      const next = await compareRun(candidate, baseline);
      if (at !== this.scopeGeneration()) {
        return;
      }
      this.comparison = next;
    } catch (error) {
      if (at === this.scopeGeneration()) {
        this.comparison = null;
        this.bulkError = errorText(error);
      }
    } finally {
      if (at === this.scopeGeneration()) {
        this.bulkBusy = false;
      }
    }
  }
}
