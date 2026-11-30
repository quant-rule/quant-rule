/**
 * The browser's command coverage.
 *
 * The shell registry is the command surface; this table names the screen and
 * control that reaches each command's use case in the browser. The parity test
 * compares it with the shared command fixture, so a command added to the shell
 * without a browser control fails the suite instead of drifting silently.
 *
 * `help` is the one presentation-only command; the browser renders the
 * reference from this same table.
 */

/** One screen in the browser client. */
export const SECTIONS = [
  { id: "connection", label: "Connection", hint: "Gateway and services" },
  { id: "profiles", label: "Profiles", hint: "Research lines" },
  { id: "workbench", label: "Workbench", hint: "Data, model, and strategy stages" },
  { id: "datasets", label: "Datasets", hint: "Candles by content" },
  { id: "configs", label: "Configs", hint: "Hypotheses and runs" },
  { id: "runs", label: "Runs", hint: "Queued and finished" },
  { id: "packs", label: "Packs", hint: "Definitions and computed alpha" },
  { id: "research", label: "Research", hint: "Pre-registration and decisions" },
  { id: "operations", label: "Operations", hint: "Health, retention, verification" },
  { id: "inspect", label: "Inspect", hint: "Candles, ladders, events" },
  { id: "simulation", label: "Simulation", hint: "Chart-first research" },
  { id: "history", label: "History", hint: "Archive and erase" },
  { id: "help", label: "Help", hint: "Command reference" },
] as const;

/** The id of one browser screen. */
export type Section = (typeof SECTIONS)[number]["id"];

/** One command and the browser control that reaches it. */
export interface CommandCapability {
  /** The registered shell command name. */
  command: string;
  /** The screen that owns the use case. */
  section: Section;
  /** The control a human uses. */
  control: string;
  /** The component that owns the control. */
  component: string;
  /** The stable test id on the control. */
  testId: string;
}

/** Every registered command, in the order the shell lists it. */
export const COMMANDS: CommandCapability[] = [
  { command: "health", section: "connection", control: "Health report and service table", component: "ConnectionPanel.svelte", testId: "health-report" },
  { command: "dataset list", section: "datasets", control: "Dataset table", component: "DatasetsPanel.svelte", testId: "dataset-table" },
  { command: "dataset show", section: "datasets", control: "Dataset record detail", component: "DatasetsPanel.svelte", testId: "dataset-detail" },
  { command: "dataset upload", section: "datasets", control: "Upload form", component: "DatasetsPanel.svelte", testId: "dataset-upload" },
  { command: "config list", section: "configs", control: "Config table", component: "ConfigsPanel.svelte", testId: "config-table" },
  { command: "config show", section: "configs", control: "Config record detail", component: "ConfigsPanel.svelte", testId: "config-detail" },
  { command: "run submit", section: "configs", control: "Submit action", component: "ConfigsPanel.svelte", testId: "run-submit" },
  { command: "run status", section: "runs", control: "Run detail view", component: "RunDetail.svelte", testId: "run-status" },
  { command: "run list", section: "runs", control: "Runs table", component: "RunsPanel.svelte", testId: "run-table" },
  { command: "run fetch", section: "runs", control: "Verified artifact download", component: "RunDetail.svelte", testId: "run-fetch" },
  { command: "run cancel", section: "runs", control: "Cancel action", component: "RunsPanel.svelte", testId: "run-cancel" },
  { command: "stage run model", section: "workbench", control: "Model stage submit form", component: "ModelStagePanel.svelte", testId: "stage-submit" },
  { command: "stage run strategy", section: "workbench", control: "Strategy stage submit form", component: "StrategyStagePanel.svelte", testId: "strategy-submit" },
  { command: "stage run portfolio", section: "workbench", control: "Portfolio stage submit form", component: "PortfolioStagePanel.svelte", testId: "portfolio-submit" },
  { command: "stage explain", section: "workbench", control: "Strategy decision explain control", component: "StrategyStagePanel.svelte", testId: "strategy-explain" },
  { command: "stage list", section: "workbench", control: "Stage table", component: "ModelStagePanel.svelte", testId: "stage-table" },
  { command: "stage show", section: "workbench", control: "Stage detail view", component: "ModelStagePanel.svelte", testId: "stage-detail" },
  { command: "stage events", section: "workbench", control: "Event table and coverage", component: "ModelStagePanel.svelte", testId: "stage-events" },
  { command: "stage fetch", section: "workbench", control: "Verified artifact download", component: "ModelStagePanel.svelte", testId: "stage-fetch" },
  { command: "stage cancel", section: "workbench", control: "Cancel action", component: "ModelStagePanel.svelte", testId: "stage-cancel" },
  { command: "stage delete", section: "workbench", control: "Delete action", component: "ModelStagePanel.svelte", testId: "stage-delete" },
  { command: "research create", section: "research", control: "Create pre-registration form", component: "ResearchPanel.svelte", testId: "research-create" },
  { command: "research submit", section: "research", control: "Submit pipeline run action", component: "ResearchPanel.svelte", testId: "research-submit" },
  { command: "research list", section: "research", control: "Improvement-run table", component: "ResearchPanel.svelte", testId: "research-table" },
  { command: "research show", section: "research", control: "Improvement-run detail", component: "ResearchPanel.svelte", testId: "research-detail" },
  { command: "research compare", section: "research", control: "Comparison table", component: "ResearchPanel.svelte", testId: "research-compare" },
  { command: "research decide", section: "research", control: "Human decision form", component: "ResearchPanel.svelte", testId: "research-decide" },
  { command: "baseline list", section: "research", control: "Baseline table", component: "ResearchPanel.svelte", testId: "baseline-table" },
  { command: "baseline show", section: "research", control: "Baseline detail", component: "ResearchPanel.svelte", testId: "baseline-detail" },
  { command: "invalidation list", section: "research", control: "Invalidation tombstone list", component: "ResearchPanel.svelte", testId: "invalidation-list" },
  { command: "inspect candles", section: "inspect", control: "Candles inspection", component: "InspectPanel.svelte", testId: "inspect-candles" },
  { command: "inspect timeframes", section: "inspect", control: "Timeframe ladder inspection", component: "InspectPanel.svelte", testId: "inspect-timeframes" },
  { command: "inspect events", section: "inspect", control: "Event batch inspection", component: "InspectPanel.svelte", testId: "inspect-events" },
  { command: "verify", section: "runs", control: "Verify action", component: "RunDetail.svelte", testId: "run-verify" },
  { command: "profile list", section: "profiles", control: "Profile table", component: "ProfilesPanel.svelte", testId: "profile-table" },
  { command: "profile create", section: "profiles", control: "Create profile form", component: "ProfilesPanel.svelte", testId: "profile-create" },
  { command: "profile use", section: "profiles", control: "Profile switcher", component: "ProfileSwitcher.svelte", testId: "profile-use" },
  { command: "simulation list", section: "simulation", control: "Simulation table", component: "SimulationRunsPanel.svelte", testId: "simulation-table" },
  { command: "simulation create", section: "simulation", control: "Create simulation form", component: "SimulationRunsPanel.svelte", testId: "simulation-create" },
  { command: "simulation windows", section: "simulation", control: "Window table", component: "SimulationRunDetail.svelte", testId: "sim-windows" },
  { command: "simulation mark", section: "simulation", control: "Mark form", component: "SimulationChart.svelte", testId: "sim-mark" },
  { command: "simulation marks", section: "simulation", control: "Marks table", component: "SimulationMarksTable.svelte", testId: "sim-marks" },
  { command: "simulation oracle", section: "simulation", control: "Oracle result", component: "SimulationRunDetail.svelte", testId: "sim-oracle" },
  { command: "simulation check", section: "simulation", control: "Check action", component: "SimulationCheckPanel.svelte", testId: "sim-check" },
  { command: "simulation decide", section: "simulation", control: "Decision action", component: "SimulationDecisionPanel.svelte", testId: "sim-decision" },
  { command: "history list", section: "history", control: "History table with kind tabs", component: "HistoryPanel.svelte", testId: "history-table" },
  { command: "history archive", section: "history", control: "Archive action", component: "HistoryPanel.svelte", testId: "history-archive" },
  { command: "history erase", section: "history", control: "Typed-confirmation erase action", component: "HistoryPanel.svelte", testId: "history-erase" },
  { command: "help", section: "help", control: "Command reference table", component: "HelpPanel.svelte", testId: "help-table" },
  { command: "pack create", section: "packs", control: "Register pack file", component: "PacksPanel.svelte", testId: "pack-create" },
  { command: "pack list", section: "packs", control: "Pack table with filters", component: "PacksPanel.svelte", testId: "packs-table" },
  { command: "pack show", section: "packs", control: "Pack record detail", component: "PacksPanel.svelte", testId: "pack-detail" },
  { command: "pack validate", section: "packs", control: "Validate action", component: "PacksPanel.svelte", testId: "pack-validate" },
  { command: "pack freeze", section: "packs", control: "Freeze action", component: "PacksPanel.svelte", testId: "pack-freeze" },
  { command: "pack retire", section: "packs", control: "Retire action", component: "PacksPanel.svelte", testId: "pack-retire" },
  { command: "pack fetch", section: "packs", control: "Verified pack download", component: "PacksPanel.svelte", testId: "pack-fetch" },
  { command: "signal create", section: "packs", control: "Signal create form", component: "PacksPanel.svelte", testId: "signal-create" },
  { command: "signal list", section: "packs", control: "Signal table", component: "PacksPanel.svelte", testId: "signal-table" },
  { command: "signal show", section: "packs", control: "Signal record detail", component: "PacksPanel.svelte", testId: "signal-detail" },
  { command: "signal fetch", section: "packs", control: "Verified signal download", component: "PacksPanel.svelte", testId: "signal-fetch" },
  { command: "run lineage", section: "runs", control: "Run detail lineage block", component: "RunDetail.svelte", testId: "run-lineage" },
  { command: "simulation show", section: "simulation", control: "Simulation detail", component: "SimulationRunDetail.svelte", testId: "simulation-run" },
  { command: "version", section: "connection", control: "Version report", component: "ConnectionPanel.svelte", testId: "version-report" },
  { command: "operations", section: "operations", control: "Retention and cleanup report", component: "OperationsPanel.svelte", testId: "operations-retention" },
  { command: "simulation series", section: "simulation", control: "Simulation chart series", component: "SimulationChart.svelte", testId: "simulation-chart" },
  { command: "simulation unmark", section: "simulation", control: "Undo last mark", component: "SimulationChart.svelte", testId: "mark-undo" },
  { command: "simulation check show", section: "simulation", control: "Stored check display", component: "SimulationCheckPanel.svelte", testId: "sim-check" },
];

/**
 * The commands the shell registers that the browser does not reach.
 *
 * The parity test calls this with the fixture's command list. An empty result
 * is the parity condition; a name here is a capability gap, not a warning.
 */
export function missingCommands(
  browser: readonly string[],
  shell: readonly string[],
): string[] {
  return shell.filter((name) => !browser.includes(name));
}
