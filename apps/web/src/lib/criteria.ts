/**
 * The structured green-criteria row shape.
 *
 * The server owns the schema and evaluates it; the browser only edits the
 * documented `{ criteria: [...] }` object. The operators mirror
 * `quantrule-api::criteria`.
 */

export const CRITERIA_OPERATORS = ["gte", "lte", "gt", "lt", "eq"] as const;

export interface CriterionRow {
  metric: string;
  operator: string;
  target: string;
  unit: string;
}

/** One empty criterion row. */
export function emptyCriterion(): CriterionRow {
  return { metric: "", operator: "gte", target: "", unit: "" };
}

/** Turn the edited rows into the structured object, or null when incomplete. */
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
    if (metric === "" || row.target.trim() === "" || !Number.isFinite(target)) {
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
