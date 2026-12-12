/**
 * URL-backed table state.
 *
 * Sort, page offset, page size, and visible columns live in the fragment query
 * so a reload or a shared link restores the same table. The state is
 * presentation only: sorting and paging operate on rows the server already
 * returned, and a column name never changes a payload.
 */

export type SortDirection = "asc" | "desc";

export interface TableSort {
  field: string;
  direction: SortDirection;
}

export interface TableState {
  sort: TableSort;
  offset: number;
  pageSize: number;
  columns: string[];
}

/** Read a positive integer from a query value, or the fallback. */
function integer(value: string | null, fallback: number, min: number, max: number): number {
  if (value === null || value === "") {
    return fallback;
  }
  const parsed = Number(value);
  if (!Number.isInteger(parsed) || parsed < min || parsed > max) {
    return fallback;
  }
  return parsed;
}

/** Read the table state from a fragment query. */
export function readTableState(
  query: URLSearchParams,
  defaults: { sort: string; direction?: SortDirection; pageSize: number; columns: readonly string[] },
): TableState {
  const direction = query.get("dir") === "asc" ? "asc" : query.get("dir") === "desc" ? "desc" : defaults.direction ?? "desc";
  const sort = query.get("sort") ?? defaults.sort;
  const offset = integer(query.get("offset"), 0, 0, 1_000_000);
  const pageSize = integer(query.get("limit"), defaults.pageSize, 1, 200);
  const rawColumns = query.get("columns");
  const columns =
    rawColumns === null || rawColumns === ""
      ? [...defaults.columns]
      : rawColumns.split(",").filter((name) => defaults.columns.includes(name));
  return {
    sort: { field: sort, direction },
    offset,
    pageSize,
    columns: columns.length === 0 ? [...defaults.columns] : columns,
  };
}

/** Write the table state into a query, preserving unrelated filters. */
export function writeTableState(
  query: URLSearchParams,
  state: Partial<TableState> & { sort?: TableSort },
): URLSearchParams {
  const next = new URLSearchParams(query);
  if (state.sort !== undefined) {
    next.set("sort", state.sort.field);
    next.set("dir", state.sort.direction);
  }
  if (state.offset !== undefined) {
    next.set("offset", String(state.offset));
  }
  if (state.pageSize !== undefined) {
    next.set("limit", String(state.pageSize));
  }
  if (state.columns !== undefined) {
    next.set("columns", state.columns.join(","));
  }
  return next;
}

/** A stable, null-last comparison for one row field. */
export function compareRows<T>(
  rows: readonly T[],
  sort: TableSort,
  value: (row: T, field: string) => unknown,
): T[] {
  const factor = sort.direction === "asc" ? 1 : -1;
  return [...rows].sort((left, right) => {
    const a = value(left, sort.field);
    const b = value(right, sort.field);
    if (a === b) {
      return 0;
    }
    if (a === null || a === undefined) {
      return 1;
    }
    if (b === null || b === undefined) {
      return -1;
    }
    if (typeof a === "number" && typeof b === "number") {
      return (a - b) * factor;
    }
    // Code-unit order is independent of the browser locale, so the same rows
    // sort the same way on every operator machine.
    const leftText = String(a);
    const rightText = String(b);
    return leftText < rightText ? -factor : leftText > rightText ? factor : 0;
  });
}

/** One page of rows, clamped to the available window. */
export function pageRows<T>(rows: readonly T[], offset: number, pageSize: number): T[] {
  const start = Math.min(Math.max(offset, 0), Math.max(rows.length - 1, 0));
  return rows.slice(start, start + pageSize);
}

/** The safe offset for a page after the row count changes. */
export function clampOffset(offset: number, rows: number, pageSize: number): number {
  if (rows === 0) {
    return 0;
  }
  return Math.min(Math.max(offset, 0), Math.floor((rows - 1) / pageSize) * pageSize);
}

/** Toggle one column in a visible-column list. */
export function toggleColumn(columns: readonly string[], name: string): string[] {
  return columns.includes(name)
    ? columns.filter((column) => column !== name)
    : [...columns, name];
}
