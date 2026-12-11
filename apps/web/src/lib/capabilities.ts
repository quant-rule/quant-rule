/**
 * The browser's command coverage and trader-first navigation.
 *
 * The shell registry is the command surface; this table names the screen and
 * control that reaches each command's use case in the browser. The parity test
 * compares it with the shared command fixture, so a command added to the shell
 * without a browser control fails the suite instead of drifting silently.
 *
 * `help` is the one presentation-only command; the browser renders the
 * reference from this same table.
 */

/** One navigation group in the browser sidebar. */
export const GROUPS = [
  "Home",
  "Data",
  "Design",
  "Backtest",
  "Results",
  "Research",
  "System",
] as const;

/** One screen in the browser client. */
export const SECTIONS = [
  { id: "overview", label: "Overview", hint: "What to work on now", group: "Home" },
  { id: "dashboard", label: "Dashboard", hint: "Latest result, KPIs, charts", group: "Home" },
  { id: "datasets", label: "Datasets", hint: "Candles by content", group: "Data" },
  { id: "inspect", label: "Inspect", hint: "Candles, ladders, coverage, events", group: "Data" },
  { id: "configs", label: "Configs", hint: "Hypotheses and run bundles", group: "Design" },
  { id: "packs", label: "Packs", hint: "Definitions and computed alpha", group: "Design" },
  { id: "workbench", label: "Diagnostics", hint: "Model, strategy, and portfolio stages", group: "Backtest" },
  { id: "runs", label: "Backtests", hint: "Queued and finished results", group: "Results" },
  { id: "simulation", label: "Simulation", hint: "Chart-first research", group: "Results" },
  { id: "programme", label: "Programme", hint: "Premise, cells, budget, holdout", group: "Research" },
  { id: "research", label: "Research", hint: "Pre-registration and decisions", group: "Research" },
  { id: "connection", label: "Connection", hint: "Gateway and services", group: "System" },
  { id: "profile", label: "Profile", hint: "User, sessions, research profiles", group: "System" },
  { id: "account", label: "Account", hint: "Email, sessions, result emails", group: "System" },
  { id: "profiles", label: "Profiles", hint: "Research lines", group: "System" },
  { id: "operations", label: "Operations", hint: "Health, retention, verification", group: "System" },
  { id: "history", label: "History", hint: "Archive and erase", group: "System" },
  { id: "help", label: "Help", hint: "Command reference", group: "System" },
] as const;

/** The id of one browser screen. */
export type Section = (typeof SECTIONS)[number]["id"];
