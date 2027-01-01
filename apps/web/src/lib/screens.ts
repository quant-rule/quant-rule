/**
 * The browser binding for every generated command.
 *
 * The record is explicit, not derived from `COMMANDS`: a new command id in the
 * generated contract then fails `svelte-check` until a screen names the
 * section, component, control, and test id that reaches it. The contract stays
 * the only source of command names, options, and routes;
 * `contractBinding.test.ts` proves every entry matches the generated `browser`
 * block and names a component that carries the test id.
 */

import type { Section } from "./capabilities";
import { commandById } from "./generated/contract";
import type { CommandId, CommandSpec } from "./generated/contract";

/** One screen binding for one generated command. */
export interface ScreenBinding<K extends CommandId = CommandId> {
  /** The generated command id this binding reaches. */
  readonly command: K;
  /** The browser section that owns the use case. */
  readonly section: Section;
  /** The component that owns the control. */
  readonly component: string;
  /** The human-readable control name from the contract. */
  readonly control: string;
  /** The stable test id the component carries. */
  readonly testId: string;
  /** Query parameters that reveal a control behind a screen tab or mode. */
  readonly query?: Readonly<Record<string, string>>;
  /** Whether the control lives in the screen's opened-record view. */
  readonly record?: boolean;
}

type ScreenBindingMap = { readonly [K in CommandId]: ScreenBinding<K> };

/** Every command id mapped to the browser screen that reaches it. */
export const SCREEN_BINDINGS: ScreenBindingMap = {
  "auth.status": { command: "auth.status", section: "profile", component: "AccountPanel.svelte", control: "Account mode and registration", testId: "auth-status" },
  "auth.login": { command: "auth.login", section: "profile", component: "LoginPanel.svelte", control: "Email sign-in form", testId: "auth-login" },
  "auth.verify": { command: "auth.verify", section: "profile", component: "LoginPanel.svelte", control: "Code verification form", testId: "auth-verify" },
  "auth.logout": { command: "auth.logout", section: "profile", component: "AccountPanel.svelte", control: "Sign out", testId: "auth-logout" },
  "auth.whoami": { command: "auth.whoami", section: "profile", component: "AccountPanel.svelte", control: "Signed-in account", testId: "auth-whoami" },
  "auth.session.list": { command: "auth.session.list", section: "profile", component: "AccountPanel.svelte", control: "Session table", testId: "auth-session-list" },
  "auth.session.revoke": { command: "auth.session.revoke", section: "profile", component: "AccountPanel.svelte", control: "Revoke session", testId: "auth-session-revoke" },
  "auth.token.create": { command: "auth.token.create", section: "profile", component: "AccountPanel.svelte", control: "Create agent token form", testId: "auth-token-create" },
  "auth.token.list": { command: "auth.token.list", section: "profile", component: "AccountPanel.svelte", control: "Agent token list", testId: "auth-token-list" },
  "auth.token.revoke": { command: "auth.token.revoke", section: "profile", component: "AccountPanel.svelte", control: "Revoke agent token", testId: "auth-token-revoke" },
  "account.show": { command: "account.show", section: "profile", component: "AccountPanel.svelte", control: "Account detail", testId: "account-show" },
  "account.notify": { command: "account.notify", section: "profile", component: "AccountPanel.svelte", control: "Result email preferences", testId: "account-notify" },
  "overview": { command: "overview", section: "overview", component: "OverviewPanel.svelte", control: "Trader overview", testId: "overview" },
  "programme": { command: "programme", section: "programme", component: "ProgrammePanel.svelte", control: "Programme and charter context", testId: "programme" },
  "models": { command: "models", section: "programme", component: "ModelPortfolioPanel.svelte", control: "Model roster and claim grades", testId: "model-roster" },
  "model.selection": { command: "model.selection", section: "programme", component: "ModelPortfolioPanel.svelte", control: "Selected models and baselines", testId: "model-selection" },
  "model.elpm": { command: "model.elpm", section: "programme", component: "ElpmReportPanel.svelte", control: "ELPM diagnostic report", testId: "elpm-report" },
  "health": { command: "health", section: "connection", component: "ConnectionPanel.svelte", control: "Health report and service table", testId: "health-report" },
  "dataset.list": { command: "dataset.list", section: "datasets", component: "DatasetsPanel.svelte", control: "Dataset table", testId: "dataset-table" },
  "dataset.show": { command: "dataset.show", section: "datasets", component: "DatasetsPanel.svelte", control: "Dataset record detail", testId: "dataset-detail" },
  "dataset.upload": { command: "dataset.upload", section: "datasets", component: "DatasetsPanel.svelte", control: "Upload form", testId: "dataset-upload" },
  "config.list": { command: "config.list", section: "configs", component: "ConfigsPanel.svelte", control: "Config table", testId: "config-table" },
  "config.show": { command: "config.show", section: "configs", component: "ConfigsPanel.svelte", control: "Config record detail", testId: "config-detail" },
  "config.inspect": { command: "config.inspect", section: "configs", component: "ConfigsPanel.svelte", control: "Config record detail", testId: "config-inspect" },
  "config.upload": { command: "config.upload", section: "configs", component: "ConfigsPanel.svelte", control: "Config upload", testId: "config-upload" },
  "run.submit": { command: "run.submit", section: "configs", component: "ConfigsPanel.svelte", control: "Submit action", testId: "run-submit" },
  "run.status": { command: "run.status", section: "runs", component: "RunDetail.svelte", control: "Run detail view", testId: "run-status", record: true },
  "run.annotate": { command: "run.annotate", section: "runs", component: "RunAnnotations.svelte", control: "Run notes and tags form", testId: "run-annotations", record: true },
  "run.annotations": { command: "run.annotations", section: "runs", component: "RunAnnotations.svelte", control: "Run annotation history", testId: "run-annotation-history", record: true },
  "run.watch": { command: "run.watch", section: "runs", component: "RunsPanel.svelte", control: "Live poll controls", testId: "run-poll" },
  "run.report": { command: "run.report", section: "runs", component: "RunReport.svelte", control: "Run report", testId: "run-report", query: { tab: "report" }, record: true },
  "run.analysis": { command: "run.analysis", section: "runs", component: "RunAnalysisPanel.svelte", control: "Run analysis", testId: "run-analysis", query: { tab: "analysis" }, record: true },
  "run.charts": { command: "run.charts", section: "runs", component: "RunChartsPanel.svelte", control: "Run chart export", testId: "run-charts", query: { tab: "charts" }, record: true },
  "run.email": { command: "run.email", section: "runs", component: "DocumentEmailAction.svelte", control: "Report email action", testId: "report-email", query: { tab: "report" }, record: true },
  "run.email.preview": { command: "run.email.preview", section: "runs", component: "DocumentEmailAction.svelte", control: "Report email preview", testId: "run-email-preview", query: { tab: "report" }, record: true },
  "run.export": { command: "run.export", section: "runs", component: "RunReport.svelte", control: "Report export", testId: "run-report-export", query: { tab: "report" }, record: true },
  "run.trades": { command: "run.trades", section: "runs", component: "RunTrades.svelte", control: "Run trades", testId: "run-trades", query: { tab: "trades" }, record: true },
  "run.equity": { command: "run.equity", section: "runs", component: "RunEquity.svelte", control: "Run equity", testId: "run-equity", query: { tab: "equity" }, record: true },
  "run.compare": { command: "run.compare", section: "runs", component: "RunCompare.svelte", control: "Run comparison", testId: "run-compare", query: { tab: "compare" }, record: true },
  "run.list": { command: "run.list", section: "runs", component: "RunsPanel.svelte", control: "Runs table", testId: "run-table" },
  "run.fetch": { command: "run.fetch", section: "runs", component: "RunDetail.svelte", control: "Verified artifact download", testId: "run-fetch", record: true },
  "run.cancel": { command: "run.cancel", section: "runs", component: "RunsPanel.svelte", control: "Cancel action", testId: "run-cancel" },
  "stage.run.model": { command: "stage.run.model", section: "workbench", component: "ModelStagePanel.svelte", control: "Model stage submit form", testId: "stage-submit", query: { tab: "model" } },
  "stage.run.strategy": { command: "stage.run.strategy", section: "workbench", component: "StrategyStagePanel.svelte", control: "Strategy stage submit form", testId: "strategy-submit", query: { tab: "strategy" } },
  "stage.run.portfolio": { command: "stage.run.portfolio", section: "workbench", component: "PortfolioStagePanel.svelte", control: "Portfolio stage submit form", testId: "portfolio-submit", query: { tab: "portfolio" } },
  "stage.explain": { command: "stage.explain", section: "workbench", component: "StrategyStagePanel.svelte", control: "Strategy decision explain control", testId: "strategy-explain", query: { tab: "strategy" }, record: true },
  "stage.list": { command: "stage.list", section: "workbench", component: "ModelStagePanel.svelte", control: "Stage table", testId: "stage-table", query: { tab: "model" } },
  "stage.show": { command: "stage.show", section: "workbench", component: "ModelStagePanel.svelte", control: "Stage detail view", testId: "stage-detail", query: { tab: "model" }, record: true },
  "stage.events": { command: "stage.events", section: "workbench", component: "ModelStagePanel.svelte", control: "Event table and coverage", testId: "stage-events", query: { tab: "model" }, record: true },
  "stage.fetch": { command: "stage.fetch", section: "workbench", component: "ModelStagePanel.svelte", control: "Verified artifact download", testId: "stage-fetch", query: { tab: "model" }, record: true },
  "stage.cancel": { command: "stage.cancel", section: "workbench", component: "ModelStagePanel.svelte", control: "Cancel action", testId: "stage-cancel", query: { tab: "model" }, record: true },
  "stage.delete": { command: "stage.delete", section: "workbench", component: "ModelStagePanel.svelte", control: "Delete action", testId: "stage-delete", query: { tab: "model" }, record: true },
  "research.create": { command: "research.create", section: "research", component: "ResearchPanel.svelte", control: "Create pre-registration form", testId: "research-create" },
  "research.validate": { command: "research.validate", section: "research", component: "ResearchPanel.svelte", control: "Research preflight", testId: "research-preflight" },
  "research.submit": { command: "research.submit", section: "research", component: "ResearchPanel.svelte", control: "Submit pipeline run action", testId: "research-submit" },
  "research.list": { command: "research.list", section: "research", component: "ResearchPanel.svelte", control: "Improvement-run table", testId: "research-table" },
  "research.show": { command: "research.show", section: "research", component: "ResearchPanel.svelte", control: "Improvement-run detail", testId: "research-detail", record: true },
  "research.compare": { command: "research.compare", section: "research", component: "ResearchPanel.svelte", control: "Comparison table", testId: "research-compare", record: true },
  "research.export": { command: "research.export", section: "research", component: "DocumentExportAction.svelte", control: "Comparison PDF export", testId: "research-export-pdf", record: true },
  "research.email": { command: "research.email", section: "research", component: "DocumentEmailAction.svelte", control: "Comparison email action", testId: "research-email", record: true },
  "research.email.preview": { command: "research.email.preview", section: "research", component: "DocumentEmailAction.svelte", control: "Comparison email preview", testId: "research-email-preview", record: true },
  "research.decide": { command: "research.decide", section: "research", component: "ResearchPanel.svelte", control: "Human decision form", testId: "research-decide", record: true },
  "baseline.list": { command: "baseline.list", section: "research", component: "ResearchPanel.svelte", control: "Baseline table", testId: "baseline-table" },
  "baseline.show": { command: "baseline.show", section: "research", component: "ResearchPanel.svelte", control: "Baseline detail", testId: "baseline-detail" },
  "invalidation.list": { command: "invalidation.list", section: "research", component: "ResearchPanel.svelte", control: "Invalidation tombstone list", testId: "invalidation-list" },
  "inspect.candles": { command: "inspect.candles", section: "inspect", component: "InspectPanel.svelte", control: "Candles inspection", testId: "inspect-candles", query: { mode: "candles" } },
  "inspect.timeframes": { command: "inspect.timeframes", section: "inspect", component: "InspectPanel.svelte", control: "Timeframe ladder inspection", testId: "inspect-timeframes", query: { mode: "timeframes" } },
  "inspect.coverage": { command: "inspect.coverage", section: "inspect", component: "InspectPanel.svelte", control: "Coverage and partition inspection", testId: "inspect-coverage", query: { mode: "coverage" } },
  "inspect.events": { command: "inspect.events", section: "inspect", component: "InspectPanel.svelte", control: "Event batch inspection", testId: "inspect-events", query: { mode: "events" } },
  "verify": { command: "verify", section: "runs", component: "RunDetail.svelte", control: "Verify action", testId: "run-verify", record: true },
  "profile.list": { command: "profile.list", section: "profile", component: "ProfilesPanel.svelte", control: "Profile table", testId: "profile-table", query: { tab: "profiles" } },
  "profile.create": { command: "profile.create", section: "profile", component: "ProfilesPanel.svelte", control: "Create profile form", testId: "profile-create", query: { tab: "profiles" } },
  "profile.use": { command: "profile.use", section: "profile", component: "ProfileSwitcher.svelte", control: "Profile switcher", testId: "profile-use" },
  "simulation.list": { command: "simulation.list", section: "simulation", component: "SimulationRunsPanel.svelte", control: "Simulation table", testId: "simulation-table" },
  "simulation.create": { command: "simulation.create", section: "simulation", component: "SimulationRunsPanel.svelte", control: "Create simulation form", testId: "simulation-create" },
  "simulation.windows": { command: "simulation.windows", section: "simulation", component: "SimulationRunDetail.svelte", control: "Window table", testId: "sim-windows" },
  "simulation.mark": { command: "simulation.mark", section: "simulation", component: "SimulationChart.svelte", control: "Mark form", testId: "sim-mark" },
  "simulation.marks": { command: "simulation.marks", section: "simulation", component: "SimulationMarksTable.svelte", control: "Marks table", testId: "sim-marks" },
  "simulation.review": { command: "simulation.review", section: "simulation", component: "SimulationReviewPanel.svelte", control: "Review matrix", testId: "sim-review-detail" },
  "simulation.export": { command: "simulation.export", section: "simulation", component: "DocumentExportAction.svelte", control: "Review PDF export", testId: "simulation-export-pdf" },
  "simulation.email": { command: "simulation.email", section: "simulation", component: "DocumentEmailAction.svelte", control: "Review email action", testId: "simulation-email" },
  "simulation.email.preview": { command: "simulation.email.preview", section: "simulation", component: "DocumentEmailAction.svelte", control: "Review email preview", testId: "simulation-email-preview" },
  "simulation.oracle": { command: "simulation.oracle", section: "simulation", component: "SimulationRunDetail.svelte", control: "Oracle result", testId: "sim-oracle" },
  "simulation.check": { command: "simulation.check", section: "simulation", component: "SimulationCheckPanel.svelte", control: "Check action", testId: "sim-check" },
  "simulation.exit-lab": { command: "simulation.exit-lab", section: "simulation", component: "SimulationExitLab.svelte", control: "Exit lab result", testId: "simulation-exit-lab" },
  "simulation.decide": { command: "simulation.decide", section: "simulation", component: "SimulationDecisionPanel.svelte", control: "Decision action", testId: "sim-decision" },
  "history.list": { command: "history.list", section: "history", component: "HistoryPanel.svelte", control: "History table with kind tabs", testId: "history-table" },
  "history.archive": { command: "history.archive", section: "history", component: "HistoryPanel.svelte", control: "Archive action", testId: "history-archive" },
  "history.erase": { command: "history.erase", section: "history", component: "HistoryPanel.svelte", control: "Typed-confirmation erase action", testId: "history-erase" },
  "help": { command: "help", section: "help", component: "HelpPanel.svelte", control: "Command reference table", testId: "help-table" },
  "completion": { command: "completion", section: "help", component: "CommandPalette.svelte", control: "Command palette", testId: "command-palette" },
  "pack.create": { command: "pack.create", section: "packs", component: "PacksPanel.svelte", control: "Register pack file", testId: "pack-create" },
  "pack.list": { command: "pack.list", section: "packs", component: "PacksPanel.svelte", control: "Pack table with filters", testId: "packs-table" },
  "pack.show": { command: "pack.show", section: "packs", component: "PacksPanel.svelte", control: "Pack record detail", testId: "pack-detail" },
  "pack.validate": { command: "pack.validate", section: "packs", component: "PacksPanel.svelte", control: "Validate action", testId: "pack-validate" },
  "pack.freeze": { command: "pack.freeze", section: "packs", component: "PacksPanel.svelte", control: "Freeze action", testId: "pack-freeze" },
  "pack.retire": { command: "pack.retire", section: "packs", component: "PacksPanel.svelte", control: "Retire action", testId: "pack-retire" },
  "pack.fetch": { command: "pack.fetch", section: "packs", component: "PacksPanel.svelte", control: "Verified pack download", testId: "pack-fetch" },
  "signal.create": { command: "signal.create", section: "packs", component: "PacksPanel.svelte", control: "Signal create form", testId: "signal-create" },
  "signal.list": { command: "signal.list", section: "packs", component: "PacksPanel.svelte", control: "Signal table", testId: "signal-table" },
  "signal.show": { command: "signal.show", section: "packs", component: "PacksPanel.svelte", control: "Signal record detail", testId: "signal-detail" },
  "signal.fetch": { command: "signal.fetch", section: "packs", component: "PacksPanel.svelte", control: "Verified signal download", testId: "signal-fetch" },
  "run.lineage": { command: "run.lineage", section: "runs", component: "RunDetail.svelte", control: "Run detail lineage block", testId: "run-lineage", record: true },
  "simulation.show": { command: "simulation.show", section: "simulation", component: "SimulationRunDetail.svelte", control: "Simulation detail", testId: "simulation-run", record: true },
  "version": { command: "version", section: "connection", component: "ConnectionPanel.svelte", control: "Version report", testId: "version-report" },
  "operations": { command: "operations", section: "operations", component: "OperationsPanel.svelte", control: "Retention and cleanup report", testId: "operations-retention" },
  "simulation.series": { command: "simulation.series", section: "simulation", component: "SimulationChart.svelte", control: "Simulation chart series", testId: "simulation-chart", record: true },
  "simulation.chart": { command: "simulation.chart", section: "simulation", component: "SimulationChart.svelte", control: "Numbered chart download", testId: "simulation-chart-download", record: true },
  "simulation.meta": { command: "simulation.meta", section: "simulation", component: "SimulationMetaPanel.svelte", control: "Indicator-at-marks meta panel", testId: "simulation-meta", record: true },
  "simulation.unmark": { command: "simulation.unmark", section: "simulation", component: "SimulationChart.svelte", control: "Undo last mark", testId: "mark-undo", record: true },
  "simulation.check.show": { command: "simulation.check.show", section: "simulation", component: "SimulationCheckPanel.svelte", control: "Stored check display", testId: "sim-check-stored", record: true },
};

/** The screen binding for one generated command. */
export function bindingFor(id: CommandId): ScreenBinding {
  return SCREEN_BINDINGS[id];
}

/** The generated command spec a screen renders, or a loud failure. */
export function requireCommand(id: CommandId): CommandSpec {
  const command = commandById(id);
  if (command === undefined) {
    throw new Error(`the contract carries no command ${id}`);
  }
  return command;
}
