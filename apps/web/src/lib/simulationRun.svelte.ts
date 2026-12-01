/**
 * The simulation run detail screen.
 *
 * One server resource per screen: the run, its windows, the drawn series, and
 * the marks. A request counter keeps an in-flight read from a previous window
 * from overwriting the current one. The actions re-read the run so the screen
 * shows what the server recorded.
 */

import { ApiError, errorText } from "./api";
import type { ChartMark, ChartSeries, MarkOrigin } from "./chart/types";
import {
  deleteMark,
  fetchCheck,
  fetchMarks,
  fetchRun,
  fetchSeries,
  postCheck,
  postDecision,
  postOracle,
  selectWindows,
  type SimulationCheck,
  type SimulationDecisionKind,
  type SimulationRun,
  type SimulationWindow,
} from "./simulation";

/** What the simulation run detail screen knows. */
export interface SimulationRunView {
  run: SimulationRun | null;
  runLoading: boolean;
  runError: string | null;
  windows: SimulationWindow[];
  windowsLoading: boolean;
  windowsError: string | null;
  chart: number | null;
  series: ChartSeries | null;
  seriesLoading: boolean;
  seriesError: string | null;
  marks: ChartMark[];
  marksLoading: boolean;
  marksError: string | null;
  oracleBusy: boolean;
  checkBusy: boolean;
  checkResult: SimulationCheck | null;
  checkError: string | null;
  decisionBusy: boolean;
  decisionError: string | null;
  actionError: string | null;
  actionStatus: string | null;
}

function initial(): SimulationRunView {
  return {
    run: null,
    runLoading: true,
    runError: null,
    windows: [],
    windowsLoading: false,
    windowsError: null,
    chart: null,
    series: null,
    seriesLoading: false,
    seriesError: null,
    marks: [],
    marksLoading: false,
    marksError: null,
    oracleBusy: false,
    checkBusy: false,
    checkResult: null,
    checkError: null,
    decisionBusy: false,
    decisionError: null,
    actionError: null,
    actionStatus: null,
  };
}

let current = $state<SimulationRunView>(initial());

/** A counter that makes an in-flight window read stale. */
let windowRequest = 0;

/** A counter that makes an in-flight marks read stale. */
let marksRequest = 0;

/** Read the current run state. */
export function simulationRun(): SimulationRunView {
  return current;
}

/** Drop every row; the next read belongs to the open run. */
export function reset(): void {
  windowRequest += 1;
  marksRequest += 1;
  current = initial();
}

/** A decided run refuses every action. */
export function locked(): boolean {
  return current.run?.status === "decided" || current.run?.decision != null;
}

/** Replace the mark list after the chart appended or removed one. */
export function setMarks(marks: ChartMark[]): void {
  current = { ...current, marks };
}

/** Read the run, then its windows and marks. */
export async function openRun(simId: string): Promise<void> {
  reset();
  try {
    const run = await fetchRun(simId);
    current = { ...current, run };
  } catch (error) {
    current = { ...current, runLoading: false, runError: errorText(error) };
    return;
  }
  current = { ...current, runLoading: false };
  await Promise.all([loadWindows(simId), loadMarks(simId), loadCheck(simId)]);
}

/** Read the selected windows and draw the preferred one. */
export async function loadWindows(simId: string): Promise<void> {
  current = { ...current, windowsLoading: true, windowsError: null };
  try {
    const found = await selectWindows(simId);
    current = { ...current, windows: found };
    if (found.length === 0) {
      current = { ...current, chart: null, series: null };
      return;
    }
    const chart = current.chart;
    const preferred =
      chart !== null && found.some((window) => window.index === chart)
        ? chart
        : found[0].index;
    await openWindow(simId, preferred);
  } catch (error) {
    current = { ...current, windowsError: errorText(error) };
  } finally {
    current = { ...current, windowsLoading: false };
  }
}

/** Draw one window; a slower earlier request cannot overwrite it. */
export async function openWindow(simId: string, index: number): Promise<void> {
  const request = (windowRequest += 1);
  current = {
    ...current,
    chart: index,
    series: null,
    seriesError: null,
    seriesLoading: true,
  };
  try {
    const next = await fetchSeries(simId, index);
    if (request === windowRequest) {
      current = { ...current, series: next };
    }
  } catch (error) {
    if (request === windowRequest) {
      current = { ...current, seriesError: errorText(error) };
    }
  } finally {
    if (request === windowRequest) {
      current = { ...current, seriesLoading: false };
    }
  }
}

/** Read the stored check; an absent check is an empty state, not an error. */
export async function loadCheck(simId: string): Promise<void> {
  try {
    const result = await fetchCheck(simId);
    current = { ...current, checkResult: result, checkError: null };
  } catch (error) {
    if (error instanceof ApiError && error.code === "simulation.check_absent") {
      current = { ...current, checkResult: null, checkError: null };
      return;
    }
    current = { ...current, checkError: errorText(error) };
  }
}

/** Read the marks; a slower earlier request cannot overwrite them. */
export async function loadMarks(simId: string, origin?: MarkOrigin): Promise<void> {
  const request = (marksRequest += 1);
  current = { ...current, marksLoading: true, marksError: null };
  try {
    const next = await fetchMarks(simId, origin);
    if (request === marksRequest) {
      current = { ...current, marks: next };
    }
  } catch (error) {
    if (request === marksRequest) {
      current = { ...current, marks: [], marksError: errorText(error) };
    }
  } finally {
    if (request === marksRequest) {
      current = { ...current, marksLoading: false };
    }
  }
}

/**
 * Delete one recorded human mark, then re-read the marks and the run.
 *
 * The marks table can delete any human mark the server returned, not only a
 * mark this session posted; the chart's session undo stays the quick path. A
 * decided run refuses the removal, and the server enforces the same boundary.
 */
export async function removeMark(simId: string, markId: string): Promise<boolean> {
  if (locked()) {
    return false;
  }
  current = { ...current, actionError: null, actionStatus: null };
  try {
    await deleteMark(simId, markId);
    await Promise.all([loadMarks(simId), refreshRun(simId)]);
    current = { ...current, actionStatus: `Removed ${markId}.` };
    return true;
  } catch (error) {
    current = { ...current, actionError: errorText(error) };
    return false;
  }
}

/** Re-read the run after an action, keeping the confirmed state on a failure. */
export async function refreshRun(simId: string): Promise<void> {
  try {
    const run = await fetchRun(simId);
    current = { ...current, run };
  } catch {
    // The action already succeeded against the server; keep the confirmed run.
  }
}

/** Run the oracle, then re-read the marks and the run. */
export async function runOracle(simId: string): Promise<void> {
  if (current.oracleBusy || locked()) {
    return;
  }
  current = {
    ...current,
    oracleBusy: true,
    actionError: null,
    actionStatus: null,
  };
  try {
    await postOracle(simId);
    await Promise.all([loadMarks(simId), refreshRun(simId)]);
    current = { ...current, actionStatus: "Oracle marks recorded." };
  } catch (error) {
    current = { ...current, actionError: errorText(error) };
  } finally {
    current = { ...current, oracleBusy: false };
  }
}

/** Run the check on the unmarked window, then re-read the run. */
export async function runCheck(simId: string): Promise<void> {
  if (current.checkBusy) {
    return;
  }
  current = {
    ...current,
    checkBusy: true,
    checkResult: null,
    checkError: null,
    actionError: null,
    actionStatus: null,
  };
  try {
    const result = await postCheck(simId);
    current = { ...current, checkResult: result };
    await refreshRun(simId);
    current = {
      ...current,
      actionStatus: result.passed ? "The check passed." : "The check failed.",
    };
  } catch (error) {
    current = { ...current, checkError: errorText(error) };
  } finally {
    current = { ...current, checkBusy: false };
  }
}

/** Record one decision; returns whether the server accepted it. */
export async function submitDecision(
  simId: string,
  kind: SimulationDecisionKind,
  note: string,
): Promise<boolean> {
  if (current.decisionBusy || locked()) {
    return false;
  }
  const text = note.trim();
  current = {
    ...current,
    decisionBusy: true,
    decisionError: null,
    actionError: null,
    actionStatus: null,
  };
  try {
    const record = await postDecision(simId, kind, text);
    const run = current.run;
    current = {
      ...current,
      run: run === null ? null : { ...run, status: "decided", decision: record },
      actionStatus: "Decision recorded. Marking is closed.",
    };
    // The server owns the action list: a decision removes mark/unmark/oracle
    // and decide while keeping check readable, so re-read the record.
    await refreshRun(simId);
    return true;
  } catch (error) {
    current = { ...current, decisionError: errorText(error) };
    return false;
  } finally {
    current = { ...current, decisionBusy: false };
  }
}
