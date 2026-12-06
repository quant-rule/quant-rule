<script lang="ts">
  /**
   * The record table every generated screen uses.
   *
   * It is a thin binding over `DataTable`: the generated `ViewSpec` still
   * decides the columns, and the presentation — scroll container, sticky
   * header, non-wrapping identifiers, right-aligned numbers, empty state — is
   * owned by one component.
   */
  import type { Snippet } from "svelte";
  import DataTable from "./DataTable.svelte";
  import type { ViewSpec } from "./generated/contract";
  import type { Formatters, Labels } from "./recordView";
  import type { TableSort } from "./tableState";

  let {
    view,
    rows,
    labels,
    formatters,
    rowKey,
    actions,
    caption,
    sort = null,
    onSort,
    sortable = [],
    selectable = false,
    selected = new Set<string>(),
    onSelect,
    onSelectAll,
    visibleColumns = null,
    empty = "No rows.",
    density = "normal",
  }: {
    view: ViewSpec;
    rows: readonly unknown[];
    labels?: Labels;
    formatters?: Formatters;
    rowKey?: (row: unknown, index: number) => string;
    actions?: Snippet<[unknown, number]>;
    caption?: string;
    sort?: TableSort | null;
    onSort?: (field: string) => void;
    sortable?: readonly string[];
    selectable?: boolean;
    selected?: ReadonlySet<string>;
    onSelect?: (key: string, checked: boolean) => void;
    onSelectAll?: (checked: boolean) => void;
    visibleColumns?: readonly string[] | null;
    empty?: string;
    density?: "normal" | "compact";
  } = $props();
</script>

<DataTable
  {view}
  {rows}
  {labels}
  {formatters}
  {rowKey}
  {actions}
  {caption}
  {sort}
  {onSort}
  {sortable}
  {selectable}
  {selected}
  {onSelect}
  {onSelectAll}
  {visibleColumns}
  {empty}
  {density}
/>
