import { describe, expect, it } from "bun:test";
import {
  clampOffset,
  compareRows,
  pageRows,
  readTableState,
  toggleColumn,
  writeTableState,
} from "./tableState";

const DEFAULTS = {
  sort: "submitted_at",
  pageSize: 25,
  columns: ["run_id", "status", "config_id", "submitted_at"],
};

describe("URL-backed table state", () => {
  it("reads defaults when the query is empty", () => {
    expect(readTableState(new URLSearchParams(), DEFAULTS)).toEqual({
      sort: { field: "submitted_at", direction: "desc" },
      offset: 0,
      pageSize: 25,
      columns: DEFAULTS.columns,
    });
  });

  it("restores sort, page, and columns from the query", () => {
    const query = new URLSearchParams("sort=status&dir=asc&offset=50&limit=50&columns=run_id,status");
    expect(readTableState(query, DEFAULTS)).toEqual({
      sort: { field: "status", direction: "asc" },
      offset: 50,
      pageSize: 50,
      columns: ["run_id", "status"],
    });
  });

  it("drops an unknown column and keeps unrelated filters", () => {
    const query = new URLSearchParams("status=succeeded&columns=run_id,unknown");
    const state = readTableState(query, DEFAULTS);
    expect(state.columns).toEqual(["run_id"]);
    const next = writeTableState(query, { sort: state.sort, offset: 25, pageSize: 50, columns: state.columns });
    expect(next.get("status")).toBe("succeeded");
    expect(next.get("sort")).toBe("submitted_at");
    expect(next.get("dir")).toBe("desc");
    expect(next.get("offset")).toBe("25");
    expect(next.get("limit")).toBe("50");
    expect(next.get("columns")).toBe("run_id");
  });

  it("sorts nulls last and pages within the window", () => {
    const rows = [
      { id: "a", value: 2 },
      { id: "b", value: null },
      { id: "c", value: 1 },
    ];
    expect(compareRows(rows, { field: "value", direction: "asc" }, (row) => row.value).map((row) => row.id)).toEqual(["c", "a", "b"]);
    expect(pageRows(rows, 1, 1).map((row) => row.id)).toEqual(["b"]);
    expect(pageRows(rows, 2, 2).map((row) => row.id)).toEqual(["c"]);
    expect(clampOffset(99, 3, 2)).toBe(2);
    expect(clampOffset(99, 0, 2)).toBe(0);
  });

  it("toggles a column in place", () => {
    expect(toggleColumn(["a", "b"], "b")).toEqual(["a"]);
    expect(toggleColumn(["a"], "c")).toEqual(["a", "c"]);
  });
});
