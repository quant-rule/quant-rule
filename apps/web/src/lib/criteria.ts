/**
 * The structured green-criteria row shape.
 *
 * The server owns the schema and evaluates it; the browser only edits the
 * documented `{ criteria: [...] }` object. The operators mirror
 * `quantrule-api::criteria`, and the metric names are the published numeric
 * fields of `RunMetrics` so a hand-typed metric cannot be pre-registered.
 */

import { VIEWS, type FieldSpec } from "./generated/contract";

export const CRITERIA_OPERATORS = ["gte", "lte", "gt", "lt", "eq"] as const;

/** The two ways a pre-registration may carry its green criteria. */
export type CriteriaMode = "structured" | "json";

export interface CriterionRow {
  metric: string;
  operator: string;
  target: string;
  unit: string;
}

/** One problem in one structured row. */
export interface CriterionIssue {
  row: number;
  field: "metric" | "target";
  message: string;
}

/** The green-criteria object the request carries, or why it cannot be built. */
export interface CriteriaInput {
  value: Record<string, unknown> | null;
  error: string | null;
}

/** The units that are not implied by a contract format. */
const NAMED_UNITS: Readonly<Record<string, string>> = {
  max_drawdown_duration_bars: "bars",
  average_hold_bars: "bars",
  trades: "count",
  wins: "count",
  losses: "count",
  profit_factor: "ratio",
};

/**
 * The published numeric metrics a structured criterion may name.
 *
 * A boolean or a monthly-returns array is published by `RunMetrics` but is not
 * a threshold target, so it is not offered as a criterion metric.
 */
export const CRITERIA_METRICS: readonly FieldSpec[] = VIEWS.RunMetrics.fields.filter(
  (field) => field.type === "number" || field.type === "integer",
);

/** The published metric names, in contract order. */
export const CRITERIA_METRIC_NAMES: readonly string[] = CRITERIA_METRICS.map(
  (field) => field.name,
);

/** The contract field for one published metric, or undefined when it is not one. */
export function metricSpec(name: string): FieldSpec | undefined {
  return CRITERIA_METRICS.find((field) => field.name === name);
}

/** The unit one published metric is measured in. */
export function metricUnit(name: string): string {
  const named = NAMED_UNITS[name];
  if (named !== undefined) {
    return named;
  }
  const field = metricSpec(name);
  if (field === undefined) {
    return "number";
  }
  switch (field.format) {
    case "percent":
      return "fraction";
    case "currency":
      return "currency";
    case "bps":
      return "basis points";
    case "r":
      return "R";
    case "duration":
      return "duration";
    default:
      break;
  }
  return field.type === "integer" ? "count" : "ratio";
}

/** One empty criterion row. */
export function emptyCriterion(): CriterionRow {
  return { metric: "", operator: "gte", target: "", unit: "" };
}

/** One row's problem for a field, or null when that field is fine. */
function fieldIssue(
  row: CriterionRow,
  index: number,
  field: "metric" | "target",
): CriterionIssue | null {
  const metric = row.metric.trim();
  const target = row.target.trim();
  const touched = metric !== "" || target !== "" || row.unit.trim() !== "";
  if (!touched) {
    return null;
  }
  if (field === "metric") {
    if (metric === "") {
      return { row: index, field, message: "Choose a published metric." };
    }
    if (metricSpec(metric) === undefined) {
      return {
        row: index,
        field,
        message: `${metric} is not a published metric.`,
      };
    }
    return null;
  }
  if (target === "") {
    return { row: index, field, message: "Enter a numeric target." };
  }
  if (!Number.isFinite(Number(target))) {
    return {
      row: index,
      field,
      message: `${target} is not a number. Use a value such as 1.2.`,
    };
  }
  return null;
}

/** Every problem that keeps the structured rows from being a valid scorecard. */
export function criterionIssues(rows: readonly CriterionRow[]): CriterionIssue[] {
  const issues: CriterionIssue[] = [];
  rows.forEach((row, index) => {
    const metric = fieldIssue(row, index, "metric");
    if (metric !== null) {
      issues.push(metric);
    }
    const target = fieldIssue(row, index, "target");
    if (target !== null) {
      issues.push(target);
    }
  });
  return issues;
}

/**
 * Turn the edited rows into the structured object, or null when incomplete.
 *
 * A metric outside the published `RunMetrics` numeric fields is refused even
 * when the rest of the row parses, so a typo cannot be pre-registered.
 */
export function criteriaObject(
  rows: readonly CriterionRow[],
): { criteria: Array<{ metric: string; operator: string; target: number; unit: string }> } | null {
  const filled = rows.filter(
    (row) => row.metric.trim() !== "" || row.target.trim() !== "",
  );
  if (filled.length === 0) {
    return null;
  }
  const criteria = [];
  for (const row of filled) {
    const metric = row.metric.trim();
    const target = Number(row.target);
    if (
      metric === "" ||
      row.target.trim() === "" ||
      !Number.isFinite(target) ||
      metricSpec(metric) === undefined
    ) {
      return null;
    }
    criteria.push({
      metric,
      operator: row.operator,
      target,
      unit: row.unit.trim(),
    });
  }
  return { criteria };
}

/** The structured result plus the first reason it cannot be used. */
export function structuredCriteria(rows: readonly CriterionRow[]): CriteriaInput {
  const issues = criterionIssues(rows);
  if (issues.length > 0) {
    return { value: null, error: issues[0]?.message ?? "Fix the green criteria." };
  }
  const value = criteriaObject(rows);
  if (value === null) {
    return { value: null, error: "Add at least one complete criterion." };
  }
  return { value, error: null };
}

/** Serialize the current rows for the JSON escape hatch. */
export function structuredCriteriaJson(rows: readonly CriterionRow[]): string {
  const criteria = rows
    .filter(
      (row) =>
        row.metric.trim() !== "" ||
        row.target.trim() !== "" ||
        row.unit.trim() !== "",
    )
    .map((row) => ({
      metric: row.metric.trim(),
      operator: row.operator,
      target:
        row.target.trim() === "" || !Number.isFinite(Number(row.target))
          ? row.target
          : Number(row.target),
      unit: row.unit.trim(),
    }));
  return JSON.stringify({ criteria }, null, 2);
}

/** Convert a structured JSON object back into editable rows, or null. */
export function rowsFromCriteria(
  value: Record<string, unknown> | null,
): CriterionRow[] | null {
  if (value === null) {
    return null;
  }
  const specs = value.criteria;
  if (!Array.isArray(specs) || specs.length === 0) {
    return null;
  }
  const rows: CriterionRow[] = [];
  for (const item of specs) {
    if (item === null || typeof item !== "object" || Array.isArray(item)) {
      return null;
    }
    const spec = item as Record<string, unknown>;
    const metric = spec.metric;
    const operator = spec.operator;
    const target = spec.target;
    if (
      typeof metric !== "string" ||
      typeof operator !== "string" ||
      !(CRITERIA_OPERATORS as readonly string[]).includes(operator) ||
      typeof target !== "number" ||
      !Number.isFinite(target)
    ) {
      return null;
    }
    rows.push({
      metric,
      operator,
      target: String(target),
      unit: typeof spec.unit === "string" ? spec.unit : "",
    });
  }
  return rows;
}

/**
 * Parse the JSON escape hatch.
 *
 * A structured `{ criteria: [...] }` object is held to the same published
 * metric names as the editor; a legacy free-form object is accepted unchanged
 * because the server records it as reproduction-only and does not score it.
 */
export function parseCriteriaJson(text: string): CriteriaInput {
  if (text.trim() === "") {
    return { value: null, error: "Paste the green-criteria JSON object." };
  }
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    return { value: null, error: "The green criteria is not valid JSON." };
  }
  if (parsed === null || typeof parsed !== "object" || Array.isArray(parsed)) {
    return { value: null, error: "The green criteria must be a JSON object." };
  }
  const object = parsed as Record<string, unknown>;
  if (Object.keys(object).length === 0) {
    return { value: null, error: "The green criteria must not be empty." };
  }
  if ("criteria" in object) {
    const specs = object.criteria;
    if (!Array.isArray(specs) || specs.length === 0) {
      return {
        value: null,
        error: "green_criteria.criteria must be a non-empty array.",
      };
    }
    for (const [index, item] of specs.entries()) {
      if (item === null || typeof item !== "object" || Array.isArray(item)) {
        return {
          value: null,
          error: `Criterion ${index + 1} must be an object.`,
        };
      }
      const spec = item as Record<string, unknown>;
      const metric = spec.metric;
      if (typeof metric !== "string" || metric.trim() === "") {
        return {
          value: null,
          error: `Criterion ${index + 1} needs a metric.`,
        };
      }
      if (metricSpec(metric) === undefined) {
        return {
          value: null,
          error: `Criterion ${index + 1}: ${metric} is not a published metric.`,
        };
      }
      if (
        typeof spec.operator !== "string" ||
        !(CRITERIA_OPERATORS as readonly string[]).includes(spec.operator)
      ) {
        return {
          value: null,
          error: `Criterion ${index + 1} needs an operator (gte, lte, gt, lt, eq).`,
        };
      }
      if (
        typeof spec.target !== "number" ||
        !Number.isFinite(spec.target)
      ) {
        return {
          value: null,
          error: `Criterion ${index + 1} needs a finite numeric target.`,
        };
      }
      if (spec.unit !== undefined && typeof spec.unit !== "string") {
        return {
          value: null,
          error: `Criterion ${index + 1} unit must be a string.`,
        };
      }
    }
  }
  return { value: object, error: null };
}

/** Read the green criteria from whichever editor mode is active. */
export function criteriaFrom(
  mode: CriteriaMode,
  rows: readonly CriterionRow[],
  json: string,
): CriteriaInput {
  return mode === "json" ? parseCriteriaJson(json) : structuredCriteria(rows);
}
