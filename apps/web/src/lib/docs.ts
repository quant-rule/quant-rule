/**
 * The in-app reference, generated from `contracts/client-surface.json`.
 *
 * The shell `help panels|metrics|charts|colors|layout` topics render the same
 * tables, so the browser and the command shell cannot drift. This module only
 * adds the browser's lookup helpers; it carries no definition of its own.
 */
import { HELP_TOPICS } from "./generated/contract";

/** Repository base for the manual documents referenced by the contract. */
export const REPOSITORY_DOCS_BASE =
  "https://github.com/quant-rule/quant-rule/blob/main/";

/** The repository URL for one command's manual document. */
export function docsHref(path: string): string {
  return `${REPOSITORY_DOCS_BASE}${path.replace(/^\/+/, "")}`;
}

/** One panel guide entry. */
export type PanelGuide = (typeof HELP_TOPICS.panels.entries)[number];

/** One metric dictionary entry. */
export type MetricDoc = (typeof HELP_TOPICS.metrics.entries)[number];

/** One chart dictionary entry. */
export type ChartDoc = (typeof HELP_TOPICS.charts.entries)[number];

/** One semantic colour role. */
export type ColorDoc = (typeof HELP_TOPICS.colors.entries)[number];

/** Every panel, including the Analysis and Charts record tabs. */
export const PANEL_GUIDES: readonly PanelGuide[] = HELP_TOPICS.panels.entries;

/** The dashboard headline metric ids, in display order. */
export const METRIC_HEADLINE: readonly string[] = HELP_TOPICS.metrics.headline;

/** The metric dictionary keyed by metric id. */
export const METRIC_DOCS: Readonly<Record<string, MetricDoc>> =
  Object.fromEntries(HELP_TOPICS.metrics.entries.map((entry) => [entry.id, entry]));

/** Every canonical chart. */
export const CHART_DOCS: readonly ChartDoc[] = HELP_TOPICS.charts.entries;

/** The semantic colour roles, in legend order. */
export const COLOR_LEGEND: readonly ColorDoc[] = HELP_TOPICS.colors.entries;

/** The metric entry for one id, with an explicit unknown fallback. */
export function metricDoc(id: string): MetricDoc {
  return (
    METRIC_DOCS[id] ?? {
      id,
      label: id.replaceAll("_", " "),
      section: "Other",
      definition: "The generated metric dictionary has no entry for this id.",
      unit: "number",
      formula: "not computed",
      direction: "neutral",
      source: "derived",
      availability: "unavailable",
    }
  );
}

/** The panel guide for one screen or record tab. */
export function panelGuide(id: string): PanelGuide | undefined {
  return PANEL_GUIDES.find((panel) => panel.id === id);
}

/**
 * The guide id for the active screen and its URL-backed record tab.
 *
 * A tab with its own panel guide wins; a report, trades, equity, or compare
 * tab falls back to the record screen's guide instead of inventing a topic.
 */
export function guideFor(section: string, tab: string | null): string {
  return tab !== null && panelGuide(tab) !== undefined ? tab : section;
}

/** The generated label for a metric, with a screen fallback for undocumented ids. */
export function metricLabel(id: string, fallback: string): string {
  return METRIC_DOCS[id]?.label ?? fallback;
}
