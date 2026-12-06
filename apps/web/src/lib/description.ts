/**
 * The renderable shape of a record detail.
 *
 * `recordView.detailRows` flattens a record into one numbered key/value row per
 * field path, which is what made a run record a 4,000-pixel wall. This module
 * produces the same coverage — every declared field path is still emitted —
 * but as nodes a screen can render: a pair, a chip list, a nested group, or a
 * real table for an array of records.
 */

import type { FieldSpec, ViewSpec } from "./generated/contract";
import {
  defaultDisplay,
  formatValue,
  getPath,
  jsonValue,
  labelFor,
  viewFor,
  type Formatters,
  type Labels,
} from "./recordView";

/** One label and one value. */
export interface PairNode {
  readonly kind: "pair";
  readonly path: string;
  readonly label: string;
  readonly display: string;
  readonly raw: unknown;
  readonly dataValue: string;
  readonly mono: boolean;
  readonly numeric: boolean;
  readonly identifier: boolean;
  readonly testId?: string;
}

/** A list of scalar values rendered as chips. */
export interface ChipsNode {
  readonly kind: "chips";
  readonly path: string;
  readonly label: string;
  readonly items: readonly string[];
  readonly dataValue: string;
  readonly testId?: string;
}

/** An array of records rendered as a table through its declared item view. */
export interface TableNode {
  readonly kind: "table";
  readonly path: string;
  readonly label: string;
  readonly view: ViewSpec;
  readonly rows: readonly unknown[];
  readonly dataValue: string;
  readonly summary?: string;
  readonly testId?: string;
}

/** A nested object rendered as a titled group. */
export interface GroupNode {
  readonly kind: "group";
  readonly path: string;
  readonly label: string;
  readonly nodes: readonly DescriptionNode[];
  readonly dataValue: string;
  readonly summary?: string;
  readonly testId?: string;
}

/** One renderable detail node. */
export type DescriptionNode = PairNode | ChipsNode | TableNode | GroupNode;

/**
 * The suffix the contract uses for an unavailable-reason companion field.
 *
 * A published value that may be missing carries a sibling reason field. The
 * reason is only worth a row when the value is actually missing, so the detail
 * hides it while the value is present.
 */
const UNAVAILABLE_SUFFIX = "_unavailable";

/** The options a screen passes to the detail renderer. */
export interface DescriptionOptions {
  readonly labels?: Labels;
  readonly formatters?: Formatters;
  readonly testIds?: Readonly<Record<string, string>>;
  /** Field paths a screen deliberately keeps out of the primary view. */
  readonly hidden?: readonly string[];
}

function formatterFor(
  formatters: Formatters | undefined,
  path: string,
  name: string,
): ((value: unknown, field: FieldSpec, path: string) => string) | undefined {
  if (formatters === undefined) return undefined;
  return formatters[path] ?? formatters[name];
}

function isIdentifier(field: FieldSpec): boolean {
  return field.type === "digest" || field.type === "id";
}

function isNumeric(field: FieldSpec): boolean {
  return field.type === "integer" || field.type === "number";
}

/**
 * Build the nodes for one view and one record.
 *
 * Every declared field of the view becomes a node, and a nested object or an
 * array of records keeps its own declared fields, so the rendered detail still
 * covers the whole contract.
 */
export function descriptionNodes(
  view: ViewSpec,
  value: unknown,
  options: DescriptionOptions = {},
  prefix = "",
): DescriptionNode[] {
  const nodes: DescriptionNode[] = [];
  for (const field of view.fields) {
    const path = prefix === "" ? field.name : `${prefix}.${field.name}`;
    if (options.hidden?.includes(path) || options.hidden?.includes(field.name)) continue;
    const raw = getPath(value, field.name);

    if (field.name.endsWith(UNAVAILABLE_SUFFIX)) {
      const sibling = field.name.slice(0, -UNAVAILABLE_SUFFIX.length);
      const siblingValue = getPath(value, sibling);
      if (siblingValue !== null && siblingValue !== undefined) continue;
    }

    const label = options.labels?.[path] ?? options.labels?.[field.name] ?? labelFor(field.name);
    const testId = options.testIds?.[path];
    const nestedView =
      field.type === "object" && field.view !== null ? viewFor(field.view) : null;
    const itemView =
      field.type === "array" && field.item_view !== null ? viewFor(field.item_view) : null;
    const isObject = raw !== null && typeof raw === "object" && !Array.isArray(raw);
    // A screen that formats a container asked for a summary line; the expanded
    // children alone would lose it.
    const containerFormatter = formatterFor(options.formatters, path, field.name);
    const summary = containerFormatter?.(raw, field, path);

    if (nestedView !== null && isObject) {
      nodes.push({
        kind: "group",
        path,
        label,
        nodes: descriptionNodes(nestedView, raw, options, path),
        dataValue: jsonValue(raw),
        summary,
        testId,
      });
      continue;
    }

    if (itemView !== null && Array.isArray(raw)) {
      nodes.push({
        kind: "table",
        path,
        label,
        view: itemView,
        rows: raw,
        dataValue: jsonValue(raw),
        summary,
        testId,
      });
      continue;
    }

    if (Array.isArray(raw) && raw.every((item) => item === null || typeof item !== "object")) {
      nodes.push({
        kind: "chips",
        path,
        label,
        items: raw.map((item) => defaultDisplay(item)),
        dataValue: jsonValue(raw),
        testId,
      });
      continue;
    }

    const formatter = formatterFor(options.formatters, path, field.name);
    nodes.push({
      kind: "pair",
      path,
      label,
      display: formatter?.(raw, field, path) ?? formatValue(raw, field) ?? defaultDisplay(raw),
      raw,
      dataValue: jsonValue(raw),
      mono:
        field.type === "digest" ||
        field.type === "integer" ||
        field.type === "number" ||
        field.format !== null,
      numeric: isNumeric(field),
      identifier: isIdentifier(field),
      testId,
    });
  }
  return nodes;
}
