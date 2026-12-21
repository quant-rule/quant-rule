/**
 * The simulation transport seam.
 *
 * Every simulation call goes through this module, so a screen never knows a
 * URL and the day the `simulation` service ships only this file needs the real
 * shape confirmed. The paths and bodies follow
 * `docs/architecture/http-api.md` section 6. The response types are local
 * view types until DIST-102 fixes the envelopes; the normalizers accept the
 * two envelope forms the shell already tolerates (a bare array or an object
 * carrying the same records under `windows` or `marks`).
 */

import { call, callVoid, fetchBytes } from "./api";
import { commandById, VIEWS } from "./generated/contract";
import type {
  ChartMark,
  ChartSeries,
  MarkDraft,
  MarkOrigin,
} from "./chart/types";
import type { ReviewMatrix, ReviewPair } from "./simulationReview";

/** Where a simulation run is in the research loop. */
export type SimulationStatus =
  | "draft"
  | "marking"
  | "reviewed"
  | "checked"
  | "decided";

/** The decision a run can record; a decision closes marking. */
export type SimulationDecisionKind = "test" | "refine" | "stop";

/** One simulation run in a list. */
export interface SimulationSummary {
  sim_id: string;
  premise: string;
  status: SimulationStatus;
  windows: number;
  marks: number;
  /** The recorded bundle the run reads. */
  bundle: string;
  /** Windows carrying at least one mark. */
  marked_windows: number;
  /**
   * The recorded decision, when the list projection carries it. The list
   * endpoint currently publishes the summary only; the browser reads the
   * detail rather than guessing a decision from the status.
   */
  decision?: SimulationDecision | SimulationDecisionKind | null;
  /** The server-assigned creation time, when the list projection carries it. */
  created_at?: string;
  archived_at?: string | null;
  /** The server-owned actions this record allows. */
  allowed_actions?: string[];
}

/** The fields a researcher supplies to create a run. */
export interface SimulationCreate {
  premise: string;
  bundle: string;
  /** Optional context; an absent or empty value records as unspecified. */
  inputs?: string;
  seed: number;
  criteria: string;
}

/** One deterministic window selection, as a half-open bar range. */
export interface SimulationWindow {
  index: number;
  start: number;
  end: number;
  timeframe_secs: number;
}

/** One recorded decision. */
export interface SimulationDecision {
  decision: SimulationDecisionKind;
  note: string;
  decided_at_utc?: string;
}

/** The counts the detail endpoint publishes. */
export interface SimulationCounts {
  windows?: number;
  marked_windows?: number;
  human_marks?: number;
  oracle_marks?: number;
}

/** One simulation run in detail. */
export interface SimulationRun {
  sim_id: string;
  premise: string;
  status: SimulationStatus;
  bundle?: string;
  inputs?: string;
  inputs_digest?: string;
  seed?: number;
  criteria?: string;
  /** The recorded bundle data version. */
  data_version?: string;
  /** The recorded bundle model version. */
  model_version?: string;
  /** The recorded bundle registry version. */
  registry_version?: string;
  /** The declared research partition. */
  partition?: string;
  /** The bundle timeframe, in seconds; absent only before the bundle loads. */
  timeframe_secs?: number | null;
  counts?: SimulationCounts;
  decision?: SimulationDecision | null;
  created_at?: string;
  /** The server-owned actions this record allows. */
  allowed_actions?: string[];
}

/** The server's top-level check verdict; `underpowered` is not a failure. */
export type SimulationVerdict = "underpowered" | "no_pattern" | "survives";

/** The verdict values the generated public contract declares. */
export const SIMULATION_VERDICTS: readonly SimulationVerdict[] = (
  VIEWS.SimulationCheck.fields.find((field) => field.name === "verdict")?.values ?? []
) as readonly SimulationVerdict[];

/** One side's measured statistics. */
export interface SimulationStats {
  n: number;
  mean_net: number | null;
  hit_rate: number | null;
  half_years?: {
    bucket: string;
    n: number;
    mean_net: number;
  }[];
  positive_half_years?: number | null;
}

/** One side result, including its own verdict. */
export interface SimulationSide {
  side: string;
  filter?: Record<string, unknown>;
  filtered?: SimulationStats;
  control?: SimulationStats;
  underpowered?: boolean;
  verdict: SimulationVerdict;
}

/** The thresholds the check was registered with. */
export interface SimulationThresholds {
  min_events: number;
  min_positive_half_years: number;
}

/** One structured reason a check criterion failed. */
export type SimulationCheckFailureCode =
  | "no_side_result"
  | "too_few_events"
  | "mean_net_not_positive"
  | "hit_rate_not_above_half"
  | "mean_net_not_above_control"
  | "hit_rate_not_above_control"
  | "direction_not_three_half_years";

/** One structured check failure. */
export interface SimulationCheckFailure {
  code: SimulationCheckFailureCode;
  side?: "long" | "short" | null;
}

/** Map one structured failure code to the client's human wording. */
export function checkFailureText(
  failure: SimulationCheckFailure,
  thresholds?: SimulationThresholds | null,
): string {
  const minEvents = thresholds?.min_events ?? 30;
  const minHalfYears = thresholds?.min_positive_half_years ?? 3;
  let message: string;
  switch (failure.code) {
    case "no_side_result":
      message = "the check produced no side result";
      break;
    case "too_few_events":
      message = `fewer than ${minEvents} non-overlapping events`;
      break;
    case "mean_net_not_positive":
      message = "the filtered mean net is not positive";
      break;
    case "hit_rate_not_above_half":
      message = "the filtered hit rate is not above 50%";
      break;
    case "mean_net_not_above_control":
      message = "the filtered set does not beat the control mean";
      break;
    case "hit_rate_not_above_control":
      message = "the filtered set does not beat the control hit rate";
      break;
    case "direction_not_three_half_years":
      message = `the direction does not hold in ${minHalfYears} half-years`;
      break;
    default:
      message = `unknown(${String(failure.code)})`;
      break;
  }
  return failure.side ? `${failure.side}: ${message}` : message;
}

/** The event study and its verdict; the field names match the check table. */
export interface SimulationCheck {
  inputs_digest?: string;
  event: string;
  event_code: number;
  from: string;
  to: string;
  cost_bps: number;
  control_mode: string;
  events: number;
  mean_net: number | null;
  hit_rate: number | null;
  control: number;
  control_mean_net: number | null;
  control_hit_rate: number | null;
  positive_half_years: number | null;
  passed: boolean;
  failures: SimulationCheckFailure[];
  /** The exact word the shell prints: `underpowered`, `no_pattern`, or `survives`. */
  verdict: SimulationVerdict;
  thresholds?: SimulationThresholds;
  sides?: SimulationSide[];
}

/** The response to a stored mark. */
export interface MarkAck {
  mark_id: string;
  /** The server may publish the bar time it assigned, when the contract adds it. */
  marked_time_utc?: string;
}

/** Whether a create form carries every field the endpoint needs. */
export function canCreate(input: SimulationCreate): boolean {
  return (
    input.premise.trim().length > 0 &&
    input.bundle.trim().length > 0 &&
    input.criteria.trim().length > 0 &&
    Number.isInteger(input.seed) &&
    input.seed >= 0
  );
}

/**
 * The list limit the generated `simulation list` command declares.
 *
 * Reading it from the contract keeps the browser and the shell on one default.
 */
export const SIMULATION_LIST_LIMIT = Number(
  commandById("simulation.list")?.options.find((option) => option.name === "limit")
    ?.default ?? "50",
);

/** The status values the generated `simulation list` command declares. */
export const SIMULATION_STATUSES: readonly SimulationStatus[] =
  (commandById("simulation.list")?.options.find((option) => option.name === "status")
    ?.values ?? []) as readonly SimulationStatus[];

function base(simulationId: string): string {
  return `/simulation/runs/${encodeURIComponent(simulationId)}`;
}

/** The runs list path, with its optional filters. */
export function runsPath(options: {
  status?: SimulationStatus;
  limit?: number;
} = {}): string {
  const query = new URLSearchParams();
  if (options.status !== undefined) {
    query.set("status", options.status);
  }
  if (options.limit !== undefined) {
    query.set("limit", String(options.limit));
  }
  const suffix = query.toString();
  return suffix === "" ? "/simulation/runs" : `/simulation/runs?${suffix}`;
}

/** The detail path for one simulation run. */
export function runPath(simulationId: string): string {
  return base(simulationId);
}

/** The window-selection path for one simulation run. */
export function windowsPath(simulationId: string): string {
  return `${base(simulationId)}/windows`;
}

/** The display window both clients send. */
export interface SeriesOptions {
  candles?: number;
  contextBars?: number;
}

function seriesQuery(options: SeriesOptions = {}): string {
  const query = new URLSearchParams();
  if (options.candles !== undefined) {
    query.set("candles", String(options.candles));
  }
  if (options.contextBars !== undefined) {
    query.set("context_bars", String(options.contextBars));
  }
  const suffix = query.toString();
  return suffix === "" ? "" : `?${suffix}`;
}

/** The series path for one chart window. */
export function seriesPath(
  simulationId: string,
  chart: number,
  options: SeriesOptions = {},
): string {
  return `${base(simulationId)}/windows/${chart}/series${seriesQuery(options)}`;
}

/** The canonical numbered SVG path for one chart window. */
export function chartSvgPath(
  simulationId: string,
  chart: number,
  options: SeriesOptions & { origin?: "human" | "oracle" | "all" } = {},
): string {
  const query = new URLSearchParams();
  if (options.candles !== undefined) {
    query.set("candles", String(options.candles));
  }
  if (options.contextBars !== undefined) {
    query.set("context_bars", String(options.contextBars));
  }
  if (options.origin !== undefined) {
    query.set("origin", options.origin);
  }
  const suffix = query.toString();
  return `${base(simulationId)}/windows/${chart}/chart.svg${suffix === "" ? "" : `?${suffix}`}`;
}

/** The meta path for one simulation run. */
export function metaPath(simulationId: string, origin: "human" | "all" = "human"): string {
  return `${base(simulationId)}/meta?origin=${encodeURIComponent(origin)}`;
}

/** The marks path for one simulation run. */
export function marksPath(simulationId: string): string {
  return `${base(simulationId)}/marks`;
}

/** The oracle path for one simulation run. */
export function oraclePath(simulationId: string): string {
  return `${base(simulationId)}/oracle`;
}

/** The check path for one simulation run. */
export function checkPath(simulationId: string): string {
  return `${base(simulationId)}/check`;
}

/** The decision path for one simulation run. */
export function decisionPath(simulationId: string): string {
  return `${base(simulationId)}/decision`;
}

/** Read the run list; a failure is the caller's to present, never a stale list. */
export async function listRuns(
  options: { status?: SimulationStatus; limit?: number } = {},
): Promise<SimulationSummary[]> {
  return call<SimulationSummary[]>(runsPath(options));
}

/**
 * The wire body for one create request.
 *
 * The shell omits an absent `--inputs`, and the server records an empty value
 * as `unspecified`; omitting a blank browser value therefore produces the same
 * request and the same `sim_id` as the shell command.
 */
export function createBody(input: SimulationCreate): Record<string, unknown> {
  const text = input.inputs?.trim() ?? "";
  return {
    premise: input.premise,
    bundle: input.bundle,
    ...(text === "" ? {} : { inputs: text }),
    seed: input.seed,
    criteria: input.criteria,
  };
}

/** Create one simulation run and return its server-assigned id. */
export async function createRun(input: SimulationCreate): Promise<string> {
  const ack = await call<{ sim_id?: unknown }>("/simulation/runs", {
    method: "POST",
    body: JSON.stringify(createBody(input)),
  });
  if (typeof ack.sim_id !== "string" || ack.sim_id.length === 0) {
    throw new Error("the server accepted the simulation without a sim_id");
  }
  return ack.sim_id;
}

/** Read one run's premise, inputs, counts, status, and decision. */
export async function fetchRun(simulationId: string): Promise<SimulationRun> {
  return call<SimulationRun>(runPath(simulationId));
}

type WindowsBody = SimulationWindow[] | { windows?: SimulationWindow[] };

function windowList(body: WindowsBody): SimulationWindow[] {
  const rows = Array.isArray(body) ? body : (body.windows ?? []);
  const windows = rows.map((row) => {
    if (
      !Number.isInteger(row.index) ||
      row.index < 0 ||
      !Number.isInteger(row.start) ||
      !Number.isInteger(row.end) ||
      row.start < 0 ||
      row.end < row.start
    ) {
      throw new Error("the server returned an invalid simulation window");
    }
    return {
      index: row.index,
      start: row.start,
      end: row.end,
      timeframe_secs:
        typeof row.timeframe_secs === "number" && row.timeframe_secs > 0
          ? row.timeframe_secs
          : 0,
    };
  });
  return windows.sort((left, right) => left.index - right.index);
}

/**
 * Ask the server for the deterministic window selection.
 *
 * The endpoint is idempotent for the same seed, so opening a run may call it
 * again to recover the navigator after a reload.
 */
export async function selectWindows(
  simulationId: string,
): Promise<SimulationWindow[]> {
  const body = await call<WindowsBody>(windowsPath(simulationId), {
    method: "POST",
  });
  return windowList(body);
}

/** Read one window's series. */
export async function fetchSeries(
  simulationId: string,
  chart: number,
  options: SeriesOptions = {},
): Promise<ChartSeries> {
  return call<ChartSeries>(seriesPath(simulationId, chart, options));
}

/** Download the canonical numbered chart SVG. */
export async function fetchChartSvg(
  simulationId: string,
  chart: number,
  options: SeriesOptions & { origin?: "human" | "oracle" | "all" } = {},
): Promise<Blob> {
  const bytes = await fetchBytes(chartSvgPath(simulationId, chart, options));
  return new Blob([bytes], { type: "image/svg+xml" });
}

type ServerMark = Omit<ChartMark, "chart"> & { chart: number | string };
type MarksBody = ServerMark[] | { marks?: ServerMark[] };

function normalizeMark(row: ServerMark): ChartMark {
  if (typeof row.mark_id !== "string" || row.mark_id.length === 0) {
    throw new Error("the server returned a mark without a mark id");
  }
  const chart = typeof row.chart === "number" ? row.chart : Number(row.chart);
  if (!Number.isInteger(chart) || chart < 0) {
    throw new Error("the server returned a mark with an invalid window");
  }
  return { ...row, chart };
}

function markList(body: MarksBody): ChartMark[] {
  const rows = Array.isArray(body) ? body : (body.marks ?? []);
  return rows.map(normalizeMark);
}

/** Read the marks, optionally only one origin. */
export async function fetchMarks(
  simulationId: string,
  origin?: MarkOrigin,
): Promise<ChartMark[]> {
  const query = origin === undefined ? "" : `?origin=${encodeURIComponent(origin)}`;
  const body = await call<MarksBody>(`${marksPath(simulationId)}${query}`);
  return markList(body);
}

interface ServerReviewPair {
  chart: number;
  bar: number;
  action: ReviewPair["action"];
  side: ReviewPair["side"];
  human: ServerMark;
  oracle: ServerMark;
  agree: boolean;
}

interface ServerReviewWindow {
  chart: number;
  human: number;
  oracle: number;
  matched: number;
  agreed: number;
  disagreed: number;
  human_only: number;
  oracle_only: number;
}

interface ServerReview {
  sim_id: string;
  cells: { human: string; oracle: string; pairs: ServerReviewPair[] }[];
  matched: ServerReviewPair[];
  agreed: ServerReviewPair[];
  disagreed: ServerReviewPair[];
  human_only: ServerMark[];
  oracle_only: ServerMark[];
  windows: ServerReviewWindow[];
}

function reviewPair(pair: ServerReviewPair): ReviewPair {
  return {
    chart: pair.chart,
    bar: pair.bar,
    action: pair.action,
    side: pair.side,
    human: normalizeMark(pair.human),
    oracle: normalizeMark(pair.oracle),
    agree: pair.agree,
  };
}

/** Read the service's human-versus-oracle review. */
export async function fetchReview(simulationId: string): Promise<ReviewMatrix> {
  const path = `/simulation/runs/${encodeURIComponent(simulationId)}/review`;
  const body = await call<ServerReview>(path);
  if (typeof body.sim_id !== "string" || body.sim_id.length === 0) {
    throw new Error("the server returned a review without a simulation id");
  }
  return {
    cells: body.cells.map((cell) => ({
      human: cell.human as ReviewMatrix["cells"][number]["human"],
      oracle: cell.oracle as ReviewMatrix["cells"][number]["oracle"],
      pairs: cell.pairs.map(reviewPair),
    })),
    matched: body.matched.map(reviewPair),
    agreed: body.agreed.map(reviewPair),
    disagreed: body.disagreed.map(reviewPair),
    humanOnly: body.human_only.map(normalizeMark),
    oracleOnly: body.oracle_only.map(normalizeMark),
    windows: body.windows.map((window) => ({
      chart: window.chart,
      human: window.human,
      oracle: window.oracle,
      matched: window.matched,
      agreed: window.agreed,
      disagreed: window.disagreed,
      humanOnly: window.human_only,
      oracleOnly: window.oracle_only,
    })),
  };
}

/** Store one human mark and return its server-assigned id. */
export async function postMark(
  simulationId: string,
  draft: MarkDraft,
): Promise<MarkAck> {
  const ack = await call<MarkAck>(marksPath(simulationId), {
    method: "POST",
    body: JSON.stringify(draft),
  });
  if (typeof ack.mark_id !== "string" || ack.mark_id.length === 0) {
    throw new Error("the server accepted the mark without a mark id");
  }
  return ack;
}

/** Delete one mark; a 204 is the success shape and carries no JSON. */
export async function deleteMark(
  simulationId: string,
  markId: string,
): Promise<void> {
  await callVoid(`${marksPath(simulationId)}/${encodeURIComponent(markId)}`, {
    method: "DELETE",
  });
}

/** Ask the server for the deterministic oracle marks. */
export async function postOracle(simulationId: string): Promise<ChartMark[]> {
  const body = await call<MarksBody>(oraclePath(simulationId), {
    method: "POST",
  });
  return markList(body);
}

type CheckBody = SimulationCheck | { check?: SimulationCheck };

/** Run the event-study check and return its table and verdict. */
export async function postCheck(
  simulationId: string,
): Promise<SimulationCheck> {
  const body = await call<CheckBody>(checkPath(simulationId), {
    method: "POST",
  });
  const result = "passed" in body ? body : body.check;
  if (result === undefined || typeof result.passed !== "boolean") {
    throw new Error("the server returned no check verdict");
  }
  return result;
}

type DecisionBody = SimulationDecision | { decision?: SimulationDecision };

/** Read the stored check; an absent check is a stable error. */
export async function fetchCheck(simulationId: string): Promise<SimulationCheck> {
  const body = await call<CheckBody>(checkPath(simulationId));
  const result = "passed" in body ? body : body.check;
  if (result === undefined || typeof result.passed !== "boolean") {
    throw new Error("the server returned no check verdict");
  }
  return result;
}

/** Record test, refine, or stop, with the reason; the run locks marking. */
export async function postDecision(
  simulationId: string,
  decision: SimulationDecisionKind,
  note: string,
): Promise<SimulationDecision> {
  const body = await call<DecisionBody>(decisionPath(simulationId), {
    method: "POST",
    body: JSON.stringify({ decision, note }),
  });
  const record = "note" in body ? body : body.decision;
  if (
    record === undefined ||
    (record.decision !== "test" &&
      record.decision !== "refine" &&
      record.decision !== "stop")
  ) {
    throw new Error("the server returned no decision record");
  }
  return record;
}

/** One aggregate row of an exit-rule comparison. */
export interface ExitLabRow {
  set: string;
  side: string;
  rule: string;
  n: number;
  mean_return: number;
  hit_rate: number;
  mean_captured: number | null;
}

/** One recorded window of the exit lab. */
export interface ExitLabWindow {
  from: string;
  to: string;
}

/** The exit-rule comparison over the human marks and the recorded check event. */
export interface ExitLab {
  sim_id: string;
  horizon_bars: number;
  cost_bps: number;
  label_window: ExitLabWindow;
  check_window: ExitLabWindow;
  label_entries: number;
  check_entries: number;
  label_table: ExitLabRow[];
  check_table: ExitLabRow[];
  claim: string;
}

/** The configuration the screen sends; the server validates and defaults it. */
export interface ExitLabConfig {
  horizon_bars: number;
  target_atr: number;
  stop_atr: number;
  partial_atr: number;
  cost_bps: number;
}

/** Run the exit comparison over one simulation run's marks. */
export async function runExitLab(simId: string, config: ExitLabConfig): Promise<ExitLab> {
  return call<ExitLab>(`/simulation/runs/${encodeURIComponent(simId)}/exit-lab`, {
    method: "POST",
    body: JSON.stringify(config),
  });
}

/** One half-year bucket in the meta evaluation. */
export interface SimulationMetaHalfYear {
  bucket: string;
  n: number;
  mean_net: number;
}

/** One filtered or control set. */
export interface SimulationMetaStats {
  n: number;
  mean_net: number | null;
  hit_rate: number | null;
  half_years: SimulationMetaHalfYear[];
  positive_half_years: number | null;
}

/** One labelled entry with its forward path and context. */
export interface SimulationMetaRow {
  chart: string;
  chart_index?: number | null;
  window_bar?: number | null;
  marked_time_utc: string;
  bar: number;
  side: "long" | "short";
  quality: "good" | "bad" | "neutral";
  return_50: number;
  mfe_50: number;
  mae_50: number;
  ema_stack: number | null;
  rsi_zone: number | null;
  rsi: number | null;
  atr_ratio: number | null;
  adx: number | null;
  close_position: number | null;
  upper_wick: number | null;
  lower_wick: number | null;
  body_ratio: number | null;
  atr_bucket: number | null;
}

/** One context cell. */
export interface SimulationMetaCell {
  side: "long" | "short";
  ema_stack: number | null;
  atr_bucket: number | null;
  n: number;
  mean_return: number;
  hit_rate: number;
  mean_mfe: number;
  mean_mae: number;
}

/** The candidate check. */
export interface SimulationMetaCheck {
  cell: SimulationMetaCell;
  filtered: SimulationMetaStats;
  control: SimulationMetaStats;
  underpowered: boolean;
  verdict: "underpowered" | "survives" | "no_pattern";
}

/** The indicator-at-marks meta evaluation. */
export interface SimulationMeta {
  sim_id: string;
  timeframe_secs: number;
  horizon_bars: number;
  min_cell: number;
  origin: "human" | "all";
  label_window: { from: string; to: string };
  check_window: { from: string; to: string };
  rows: SimulationMetaRow[];
  unmatched: number;
  cells: SimulationMetaCell[];
  candidate: SimulationMetaCell | null;
  check: SimulationMetaCheck | null;
  claim: string;
}

/** Read the indicator-at-marks meta evaluation. */
export async function fetchMeta(
  simulationId: string,
  origin: "human" | "all" = "human",
): Promise<SimulationMeta> {
  const body = await call<SimulationMeta>(metaPath(simulationId, origin));
  if (!Array.isArray(body.rows) || !Array.isArray(body.cells)) {
    throw new Error("the server returned no meta rows");
  }
  return body;
}
