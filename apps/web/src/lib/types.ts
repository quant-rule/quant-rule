/** A `sha256:<64 hex>` content digest. */
export type Digest = string;

export interface ServiceHealth {
  name: string;
  state: "healthy" | "degraded" | "down";
  detail: string | null;
}

export interface HealthReport {
  v: string;
  /** The service that produced the report; `/ready` uses it to reject a mismatch. */
  service: string;
  state: "healthy" | "degraded" | "down";
  services: ServiceHealth[];
  queue_depth: number;
  workers: number;
  image_digest: Digest | null;
}

export interface VersionInfo {
  product: string;
  api: string;
  image_digest: Digest | null;
  contracts: [string, string][];
  /** The generated client-contract hash; absent from an older gateway. */
  client_contract?: string;
}

/** One completed startup retention cleanup. */
export interface CleanupReport {
  completed_utc: string;
  stages_removed: number;
  objects_removed: number;
  error: string | null;
}

/** The evidence service's retention and cleanup snapshot. */
export interface OperationsReport {
  stage_retention_days: number;
  stage_store: boolean;
  last_cleanup: CleanupReport | null;
}

/** One dataset in a list. */
export interface DatasetSummary {
  data_version: Digest;
  name: string;
  candles: number;
  first_bar: number;
  last_bar: number;
  bytes: number;
  archived_at?: string;
  /** The server-owned actions this record allows. */
  allowed_actions?: string[];
}

/** One row skipped by a tolerant ingest. */
export interface SkippedRow {
  line: number;
  reason:
    | "line_too_long"
    | "field_count"
    | "unexpected_header"
    | "row_limit"
    | "misaligned"
    | "duplicate"
    | "out_of_order"
    | "timestamp"
    | "number"
    | "price"
    | "volume"
    | "ohlc";
}

/** The quality report of a tolerant ingest. */
export interface QualityReport {
  rows_read: number;
  accepted: number;
  rejected: number;
  duplicates: number;
  out_of_order: number;
  invalid: number;
  skipped: SkippedRow[];
}

/** A dataset record, including where its bytes live. */
export interface DatasetRecord {
  summary: DatasetSummary;
  object_key: string;
  sha256: Digest;
  quality: QualityReport | null;
  created_at: string;
}

/** One profile in a list. */
export interface ProfileSummary {
  profile_id: string;
  name: string;
  datasets: number;
  runs: number;
  simulations: number;
}

/** One owned profile without the counted summary. */
export interface AuthProfile {
  profile_id: string;
  name: string;
}

/** The lifecycle state of a run. */
export type RunState = "queued" | "running" | "succeeded" | "failed" | "cancelled";

/** One run in a list. */
export interface RunSummary {
  run_id: Digest;
  status: RunState;
  config_id: string;
  data_version: Digest;
  submitted_at: string;
  elapsed_ms: number | null;
  archived_at?: string;
  /** The server-owned actions this record allows. */
  allowed_actions?: string[];
}

/** Where a configuration came from. */
export type ConfigOrigin = "repository" | "upload";

/** One configuration in a list. */
export interface ConfigSummary {
  config_id: string;
  name: string;
  origin: ConfigOrigin;
  valid: boolean;
  message: string | null;
  config_hash: Digest | null;
}


/** One configuration with normalized, path-redacted sections. */
export interface ConfigDetail {
  summary: ConfigSummary;
  created_at: string;
  run: unknown | null;
  data: unknown | null;
  model: unknown | null;
  execution: unknown | null;
  portfolio: unknown | null;
  strategy: unknown | null;
  references: RunArtifactReference[];
}

/** The response to a run submission. */
export interface SubmitRunResponse {
  run_id: Digest;
  status: RunState;
  created: boolean;
}

/** One data-plane stage. */
export type StageName = "data" | "model" | "backtest" | "evidence";

/** The state of one stage. */
export type StageStatus = "pending" | "running" | "done" | "failed" | "skipped";

export interface StageProgress {
  name: StageName;
  state: StageStatus;
  elapsed_ms: number | null;
}

export interface Provenance {
  data_version: Digest;
  config_hash: Digest | null;
  config_hash_unavailable?: string | null;
  model_version: string;
  image_digest: Digest | null;
  image_digest_unavailable?: string | null;
}

export interface ArtifactRef {
  name: string;
  bytes: number;
  sha256: Digest;
}

/** One selected model in a multi-model run selection manifest. */
export interface ModelSelectionEntry {
  model_id: string;
  model_version: string;
  model_artifact_id: Digest;
  baseline_ref?: string | null;
}

/** A reference-only model-selection manifest. */
export interface ModelSelectionManifest {
  schema: string;
  data_version: Digest;
  config_id: string;
  config_hash: Digest;
  selection_digest: Digest;
  models: ModelSelectionEntry[];
  evidence: boolean;
}

/** One run in detail. */
export interface RunDetail {
  run_id: Digest;
  status: RunState;
  owner: string;
  config_id: string;
  stages: StageProgress[];
  model_artifact_id: Digest | null;
  model_selection?: ModelSelectionManifest | null;
  provenance: Provenance;
  artifacts: ArtifactRef[];
  digest: Digest | null;
  error: string | null;
}

/** One monthly return published by the portfolio ledger. */
export interface MonthlyReturn {
  year: number;
  month: number;
  return_fraction: number | null;
}

/** The published portfolio metrics a run report presents. */
export interface RunMetrics {
  initial_cash: number;
  final_equity: number;
  total_return: number;
  realized_pnl: number;
  unrealized_pnl: number;
  gross_pnl: number;
  net_pnl: number;
  execution_fees: number;
  commission: number;
  funding_paid: number;
  funding_received: number;
  max_drawdown: number;
  max_drawdown_duration_bars: number;
  trades: number;
  wins: number;
  losses: number;
  win_rate: number | null;
  profit_factor: number | null;
  average_trade: number | null;
  average_hold_bars: number | null;
  exposure: number | null;
  halted: boolean;
  monthly_returns: MonthlyReturn[];
}

/** One run's report over its published portfolio metrics. */
export interface RunReport {
  run_id: Digest;
  status: RunState;
  data_version: Digest;
  config_hash: Digest | null;
  model_artifact_id: Digest | null;
  digest: Digest | null;
  available: boolean;
  note: string | null;
  metrics: RunMetrics | null;
}

/** One derived metric row. */
export interface AnalysisMetric {
  id: string;
  section: string;
  value: number | null;
  unit: string;
  direction: "higher" | "lower" | "neutral";
  source: "published" | "derived" | "linked";
  status: "available" | "unavailable" | "not_applicable";
  reason: string | null;
  observations: number | null;
}

/** One robustness or process check. */
export interface AnalysisCheck {
  id: string;
  status: string;
  reason: string | null;
}

/** The evaluation constants of one analysis. */
export interface AnalysisAssumptions {
  risk_free_rate: number;
  confidence: number;
  bootstrap_resamples: number;
  monte_carlo_paths: number;
  seed: number;
  periods_per_year: number | null;
  benchmark_basis: string;
  regime_rule: string;
}

/** The actual period of one analysis. */
export interface AnalysisPeriod {
  from: string | null;
  to: string | null;
  days: number;
  observations: number;
}

/** One source artifact behind an analysis. */
export interface AnalysisSource {
  name: string;
  sha256: Digest;
}

/** One yearly return. */
export interface AnalysisYearReturn {
  year: number;
  return_fraction: number | null;
}

/** One regime row. */
export interface AnalysisRegime {
  regime: string;
  days: number;
  return_fraction: number | null;
  trades: number;
  win_rate: number | null;
}

/** One run's derived evaluation. */
export interface RunAnalysis {
  schema: string;
  run_id: Digest;
  status: RunState;
  available: boolean;
  note: string | null;
  source_digest: Digest | null;
  sources: AnalysisSource[];
  period: AnalysisPeriod;
  assumptions: AnalysisAssumptions;
  metrics: AnalysisMetric[];
  checks: AnalysisCheck[];
  monthly_returns: MonthlyReturn[];
  yearly_returns: AnalysisYearReturn[];
  regimes: AnalysisRegime[];
}

/** One chart manifest entry. */
export interface RunChartRef {
  id: string;
  section: string;
  available: boolean;
  reason: string | null;
}

/** The chart manifest of one run. */
export interface RunChartManifest {
  run_id: Digest;
  available: boolean;
  note: string | null;
  charts: RunChartRef[];
}

/** One published closed trade. */
export interface RunTrade {
  trade_id: number;
  side: "long" | "short";
  quantity: number;
  entry_bar: number;
  entry_time: string;
  entry_price: number;
  exit_bar: number;
  exit_time: string;
  exit_price: number;
  gross_pnl: number;
  execution_fees: number;
  commission: number;
  funding: number;
  net_pnl: number;
  return_fraction: number | null;
  hold_bars: number;
  exit_reason: "strategy" | "stop" | "target";
}

/** One run's published trades, capped by the requested limit. */
export interface RunTrades {
  run_id: Digest;
  status: RunState;
  available: boolean;
  note: string | null;
  total: number;
  limit: number;
  trades: RunTrade[];
}

/** One published equity point. */
export interface RunEquityPoint {
  date: string;
  cash: number;
  position_value: number;
  equity: number;
  peak_equity: number;
  drawdown: number;
}

/** One run's published equity and drawdown series. */
export interface RunEquity {
  run_id: Digest;
  status: RunState;
  available: boolean;
  note: string | null;
  points: RunEquityPoint[];
}

/** One metric row in a run comparison. */
export interface RunComparisonRow {
  metric: string;
  candidate: number | null;
  baseline: number | null;
  delta: number | null;
  direction: "higher" | "lower" | "neutral";
}

/** A comparison of two runs' published portfolio metrics. */
export interface RunComparison {
  candidate_run_id: Digest;
  baseline_run_id: Digest;
  candidate_status: RunState;
  baseline_status: RunState;
  available: boolean;
  note: string | null;
  rows: RunComparisonRow[];
}

/** The role one cited object plays in a run. */
export type ReferenceKind =
  | "model_artifact"
  | "strategy_pack"
  | "signal_artifact"
  | "portfolio_policy"
  | "execution_model";

/** The pack metadata a lineage record keeps as provenance. */
export interface PackProvenance {
  kind: "strategy" | "portfolio" | "execution";
  name: string;
  version: string;
  owner: string;
  state: "draft" | "validated" | "frozen" | "retired";
}

/** One object a run cited, with pack provenance when it names a pack. */
export interface RunArtifactReference {
  kind: ReferenceKind;
  id: Digest;
  hash: Digest;
  pack?: PackProvenance;
}

/** The research artifact references a run recorded. */
export interface RunLineage {
  run_id: Digest;
  references: RunArtifactReference[];
  recorded_at: string;
}

/** One timeframe's coverage in a coverage report. */
export interface TimeframeCoverage {
  timeframe: string;
  bars: number;
  partial_buckets: number;
  gaps: number;
  missing: number;
  coverage_share: number | null;
  first_bar: number | null;
  last_bar: number | null;
}

/** One dataset/partition overlap. */
export interface PartitionCoverage {
  partition: "model_dev" | "model_validation" | "model_confirmation" | "strategy_dev" | "strategy_validation" | "portfolio_dev" | "portfolio_holdout";
  from: string;
  to: string;
  overlap_from: string | null;
  overlap_to: string | null;
  overlap_days: number;
  covered: boolean;
  instruments: string[];
}

/** A dataset's coverage and research-partition context. */
export interface CoverageReport {
  data_version: Digest;
  first_bar: number;
  last_bar: number;
  timeframes: TimeframeCoverage[];
  partitions: PartitionCoverage[];
  holdout_covered: boolean;
  excluded_2023: boolean;
}

/** One timeframe's bars and coverage in an inspection. */
export interface TimeframeBars {
  timeframe: string;
  bars: number;
  partial_buckets: number;
  gaps: number;
  missing: number;
  first_bar: number | null;
  last_bar: number | null;
}

/** A dataset's timeframe ladder, counted from its stored bytes. */
export interface TimeframeInspection {
  data_version: Digest;
  timeframes: TimeframeBars[];
}

/** One published event record, as the gateway serializes it. */
export interface InspectEvent {
  event_code?: number;
  event_type?: number;
  event_subtype?: number;
  type?: number;
  source?: number;
  occurred_bar?: number;
  available_bar?: number;
  bar?: number;
  direction?: number;
  reference_code?: number | null;
  primary_value?: number | null;
  reference_value?: number | null;
  [key: string]: unknown;
}

/** The event batch for one dataset and timeframe. */
export interface InspectEvents {
  data_version: Digest;
  timeframe: string;
  events: InspectEvent[];
}

/** The recorded canonical digest of one run. */
export interface RunDigest {
  run_id: Digest;
  digest: Digest;
}

/** Which engine a diagnostic stage runs. */
export type StageKind = "model" | "strategy" | "portfolio";

/** The lifecycle of a diagnostic stage. */
export type StageState = "queued" | "running" | "succeeded" | "failed" | "cancelled";

/** One input a stage consumes. */
export type StageInput =
  | { kind: "data_version"; data_version: Digest }
  | { kind: "model_artifact"; model_artifact_id: Digest }
  | { kind: "model_artifacts"; selection_digest: Digest; model_artifact_ids: Digest[] }
  | { kind: "decisions_artifact"; decisions_artifact_id: Digest };

/** The provenance of one stage run. */
export interface StageProvenance {
  data_version: Digest;
  config_hash: Digest;
  model_version: string;
  image_digest: Digest;
}

/** A content-addressed stage artifact bundle. */
export interface StageArtifact {
  artifact_id: Digest;
  files: ArtifactRef[];
}

/** One diagnostic stage in a list. */
export interface StageRunSummary {
  stage_run_id: Digest;
  kind: StageKind;
  state: StageState;
  config_id: string;
  submitted_at: string;
  artifact_id: Digest | null;
  cited: boolean;
  evidence: false;
  /** The server-owned actions this record allows. */
  allowed_actions?: string[];
}

/** One diagnostic stage in detail. */
export interface StageRunDetail {
  stage_run_id: Digest;
  kind: StageKind;
  state: StageState;
  owner: string;
  config_id: string;
  input: StageInput;
  provenance: StageProvenance;
  artifact: StageArtifact | null;
  submitted_at: string;
  error: string | null;
  attempts: number;
  cited: boolean;
  evidence: false;
}

/** The response to a stage submission. */
export interface StageSubmitResponse {
  stage_run_id: Digest;
  state: StageState;
  created: boolean;
}

/** One event row from a model stage's events.csv. */
export type StageEventRow = Record<string, string>;

/** The filtered event batch and report coverage of one model stage. */
export interface StageEventView {
  stage_run_id: Digest;
  timeframe: string;
  columns: string[];
  events: StageEventRow[];
  coverage: StageCoverage[];
}

/** One published strategy decision record. */
export interface StageDecision {
  schema: string;
  timeframe_secs: number;
  bar_index: number;
  open_time: number;
  evidence?: unknown;
  available_bar_index: number;
  position_before: "flat" | "long" | "short";
  position_after: "flat" | "long" | "short";
  decision: "hold" | "enter" | "enter_bracket" | "exit";
  side: "long" | "short" | null;
  reason: string | null;
  intent: unknown;
  atr14: number | null;
  [key: string]: unknown;
}

/** One published portfolio metrics record. */
export interface PortfolioMetrics {
  schema: string;
  initial_cash: number;
  final_equity: number;
  net_pnl: number;
  execution_fees: number;
  commission: number;
  funding_paid: number;
  funding_received: number;
  max_drawdown: number;
  exposure: number | null;
  halted: boolean;
  [key: string]: unknown;
}

/** One comma-separated published artifact. */
export interface PortfolioTable {
  columns: string[];
  rows: string[][];
}

/** One line of a published summary. */
export interface PortfolioSummaryEntry {
  label: string;
  value: string;
}

/** The published execution and portfolio view. */
export interface PortfolioView {
  orders: PortfolioTable;
  fills: PortfolioTable;
  rejections: PortfolioTable;
  trades: PortfolioTable;
  executionSummary: PortfolioSummaryEntry[];
  riskEvents: PortfolioTable;
  metrics: PortfolioMetrics;
  summary: PortfolioSummaryEntry[];
}

/** One coverage row from a model stage's report.json. */
export interface StageCoverage {
  timeframe_secs: number;
  bars: number | null;
  expected_bars: number | null;
  coverage_share: number | null;
}

/** The active gateway authentication mode. */
export type AuthMode = "open" | "token" | "accounts";

/** The public account-mode report. */
export interface AuthStatus {
  mode: AuthMode;
  registration: "open" | "closed";
  mail_configured: boolean;
}

/** The signed-in user. */
export interface UserSummary {
  user_id: string;
  email: string;
  email_verified_at: string | null;
}

/** The signed-in session report. */
export interface SessionView {
  user: UserSummary;
  profiles: AuthProfile[];
  default_profile: string;
  session_token: string | null;
}

/** One browser, CLI, or agent session. */
export interface SessionSummary {
  session_id: string;
  kind: "browser" | "cli" | "api";
  label: string | null;
  created_at: string;
  last_used_at: string | null;
  expires_at: string;
  revoked_at: string | null;
}

/** The session list. */
export interface SessionList {
  sessions: SessionSummary[];
}

/** Notification preferences. */
export interface NotificationPreferences {
  run_succeeded: boolean;
  run_failed: boolean;
  research_decided: boolean;
}

/** The signed-in account. */
export interface AccountView {
  user: UserSummary;
  preferences: NotificationPreferences;
  profiles: ProfileSummary[];
}

/** The one-time agent token creation response. */
export interface CreatedToken {
  token: string;
  session: SessionSummary;
}
