/**
 * Field access and display for the generated views.
 *
 * One place resolves a `ViewSpec` against a record: the table, the detail, and
 * the tests read the same rows, so a field the contract declares cannot be
 * dropped by a screen. Values stay raw in `data-value`; only the visible text
 * is formatted.
 */

import { VIEWS, type FieldSpec, type ViewSpec } from "./generated/contract";

/** One record as the gateway serializes it. */
export type Row = Record<string, unknown>;

/** The visible text for one raw value. */
export type Formatter = (value: unknown, field: FieldSpec, path: string) => string;

/** Formatters keyed by a field name or a full field path. */
export type Formatters = Readonly<Record<string, Formatter>>;

/** Column and row labels keyed by a field name or a full field path. */
export type Labels = Readonly<Record<string, string>>;

/** One table column derived from a `ViewSpec` field. */
export interface TableColumn {
  readonly field: FieldSpec;
  readonly label: string;
}

/** One table cell derived from a `ViewSpec` field and one record. */
export interface TableCell {
  readonly field: string;
  readonly value: unknown;
  readonly dataValue: string;
  readonly display: string;
  readonly mono: boolean;
}

/** One label/value row in a record detail. */
export interface DetailRow {
  readonly path: string;
  readonly label: string;
  readonly depth: number;
  readonly value: unknown;
  readonly dataValue: string;
  readonly display: string;
  readonly mono: boolean;
  readonly container: boolean;
  readonly testId?: string;
}

/** Options shared by the table and the detail. */
export interface DetailOptions {
  readonly labels?: Labels;
  readonly formatters?: Formatters;
  readonly testIds?: Readonly<Record<string, string>>;
}

/** Resolve a view name from the generated contract, or null when it is absent. */
export function viewFor(name: string): ViewSpec | null {
  return VIEWS[name] ?? null;
}

/** Read a record as an object without trusting the wire shape. */
export function asRow(value: unknown): Row {
  if (value !== null && typeof value === "object" && !Array.isArray(value)) {
    return value as Row;
  }
  return {};
}

/**
 * Read a field path from a record.
 *
 * A field name is normally flat; dotted and indexed paths are accepted so a
 * nested field can be addressed by the same string the detail emits.
 */
export function getPath(value: unknown, path: string): unknown {
  const parts = path
    .replace(/\[(\d+)\]/g, ".$1")
    .split(".")
    .filter((part) => part !== "");
  let current: unknown = value;
  for (const part of parts) {
    if (current === null || current === undefined) {
      return undefined;
    }
    if (Array.isArray(current)) {
      current = current[Number(part)];
    } else if (typeof current === "object") {
      current = (current as Row)[part];
    } else {
      return undefined;
    }
  }
  return current;
}

/** JSON-encode one raw value for `data-value`; a missing value is `null`. */
export function jsonValue(value: unknown): string {
  const encoded = JSON.stringify(value === undefined ? null : value);
  return encoded === undefined ? "null" : encoded;
}

/** A stable label for a field name. */
export function labelFor(name: string): string {
  const leaf = name.split(".").pop() ?? name;
  const spaced = leaf.replace(/[-_]/g, " ");
  return spaced.length === 0 ? leaf : spaced[0]!.toUpperCase() + spaced.slice(1);
}

/** Whether a value is rendered in the monospace style. */
export function isMono(field: FieldSpec): boolean {
  return (
    field.type === "digest" ||
    field.type === "integer" ||
    field.type === "number" ||
    field.format === "rfc3339" ||
    field.format === "date" ||
    field.format !== null
  );
}

/**
 * Format a numeric value from the contract's `format` metadata.
 *
 * This is the one formatter the generated views share; a screen can override a
 * label, but it cannot invent a second scale. A null value is an em dash for a
 * numeric format and `none` for an unformatted field. No metric is computed.
 */
export function formatNumber(
  format: string | null,
  value: unknown,
): string | null {
  if (format === null) {
    return null;
  }
  if (value === null || value === undefined) {
    return "—";
  }
  if (typeof value !== "number" || !Number.isFinite(value)) {
    return String(value);
  }
  switch (format) {
    case "percent":
      return `${(value * 100).toFixed(2)}%`;
    case "currency":
      return fixed(value, 2);
    case "bps":
      return `${value.toFixed(2)} bps`;
    case "r":
      return `${value.toFixed(2)}R`;
    case "duration":
      return duration(value);
    case "signed":
      return `${value >= 0 ? "+" : ""}${fixed(value, 2)}`;
    default:
      return null;
  }
}

/** Format one field from its generated `format`, or fall back to the screen. */
export function formatValue(value: unknown, field: FieldSpec): string | null {
  return formatNumber(field.format, value);
}

/** The better direction the contract declares for a numeric field. */
export function directionOf(field: FieldSpec): string | null {
  return field.direction;
}

function fixed(value: number, digits: number): string {
  const text = Math.abs(value).toFixed(digits);
  const grouped = text.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  return value < 0 ? `-${grouped}` : grouped;
}

function duration(milliseconds: number): string {
  const seconds = milliseconds / 1_000;
  if (seconds < 60) {
    return `${seconds.toFixed(1)}s`;
  }
  const minutes = Math.floor(seconds / 60);
  const rest = Math.round(seconds % 60);
  return `${minutes}m ${rest}s`;
}

/** The visible text for one value when the screen supplies no formatter. */
export function defaultDisplay(value: unknown): string {
  if (value === null || value === undefined) {
    return "none";
  }
  if (typeof value === "boolean") {
    return value ? "true" : "false";
  }
  if (Array.isArray(value)) {
    if (value.length === 0) {
      return "none";
    }
    if (value.every((item) => item === null || typeof item !== "object")) {
      return value.map((item) => String(item)).join(", ");
    }
    return `${value.length} items`;
  }
  if (typeof value === "object") {
    const keys = Object.keys(value as Row);
    return keys.length === 0 ? "none" : `${keys.length} fields`;
  }
  return String(value);
}

/** The columns a table renders, in contract order. */
export function tableColumns(view: ViewSpec, labels?: Labels): TableColumn[] {
  return view.fields.map((field) => ({
    field,
    label: labels?.[field.name] ?? labelFor(field.name),
  }));
}

/** The cells a table renders for one record, in contract order. */
export function tableCells(
  view: ViewSpec,
  value: unknown,
  formatters?: Formatters,
): TableCell[] {
  const row = asRow(value);
  return view.fields.map((field) => {
    const raw = getPath(row, field.name);
    const formatter = formatters?.[field.name];
    return {
      field: field.name,
      value: raw,
      dataValue: jsonValue(raw),
      display:
        formatter?.(raw, field, field.name) ??
        formatValue(raw, field) ??
        defaultDisplay(raw),
      mono: isMono(field),
    };
  });
}

/**
 * Flatten a `ViewSpec` and one record into label/value rows.
 *
 * A nested object expands through its `view`; an array expands through its
 * `item_view`, one group per item. Every declared field appears as a path, so a
 * test can assert that the renderer emits the whole contract.
 */
export function detailRows(
  view: ViewSpec,
  value: unknown,
  options: DetailOptions = {},
  prefix = "",
  depth = 0,
  labelPrefix = "",
): DetailRow[] {
  const rows: DetailRow[] = [];
  for (const field of view.fields) {
    const path = prefix === "" ? field.name : `${prefix}.${field.name}`;
    const raw = getPath(value, field.name);
    const nestedView =
      field.type === "object" && field.view !== null ? viewFor(field.view) : null;
    const itemView =
      field.type === "array" && field.item_view !== null
        ? viewFor(field.item_view)
        : null;
    const isObject = raw !== null && typeof raw === "object" && !Array.isArray(raw);
    const container =
      (nestedView !== null && isObject) || (itemView !== null && Array.isArray(raw));
    const formatter = formattersFor(options.formatters, path, field.name);
    rows.push({
      path,
      label: `${labelPrefix}${options.labels?.[path] ?? options.labels?.[field.name] ?? labelFor(field.name)}`,
      depth,
      value: raw,
      dataValue: jsonValue(raw),
      display:
        formatter?.(raw, field, path) ?? formatValue(raw, field) ?? defaultDisplay(raw),
      mono: isMono(field),
      container,
      testId: options.testIds?.[path],
    });
    if (nestedView !== null && isObject) {
      rows.push(...detailRows(nestedView, raw, options, path, depth + 1, labelPrefix));
    } else if (itemView !== null && Array.isArray(raw)) {
      raw.forEach((item, index) => {
        const itemPath = `${path}[${index}]`;
        if (item !== null && typeof item === "object" && !Array.isArray(item)) {
          rows.push(
            ...detailRows(itemView, item, options, itemPath, depth + 1, `${index + 1} · `),
          );
        } else {
          rows.push({
            path: itemPath,
            label: `${index + 1}`,
            depth: depth + 1,
            value: item,
            dataValue: jsonValue(item),
            display: defaultDisplay(item),
            mono: false,
            container: false,
          });
        }
      });
    }
  }
  return rows;
}

function formattersFor(
  formatters: Formatters | undefined,
  path: string,
  name: string,
): Formatter | undefined {
  if (formatters === undefined) {
    return undefined;
  }
  return formatters[path] ?? formatters[name];
}
