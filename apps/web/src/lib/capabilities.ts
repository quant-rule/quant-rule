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

