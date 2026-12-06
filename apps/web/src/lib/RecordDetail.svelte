<script lang="ts">
  /**
   * The record detail every generated screen uses.
   *
   * It is a thin binding over `DescriptionList`: the generated `ViewSpec` still
   * decides which fields appear and the raw value stays in `data-value`, while
   * an array of records renders as a table instead of numbered key/value rows.
   */
  import DescriptionList from "./DescriptionList.svelte";
  import type { ViewSpec } from "./generated/contract";
  import type { Formatters, Labels } from "./recordView";

  let {
    view,
    value,
    labels,
    formatters,
    testIds,
    hidden,
    density = "normal",
  }: {
    view: ViewSpec;
    value: unknown;
    labels?: Labels;
    formatters?: Formatters;
    testIds?: Readonly<Record<string, string>>;
    hidden?: readonly string[];
    density?: "normal" | "compact";
  } = $props();
</script>

<DescriptionList {view} {value} {labels} {formatters} {testIds} {hidden} {density} />
