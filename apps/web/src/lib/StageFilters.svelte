<script lang="ts">
  /**
   * The stage filters, generated from the `stage.list` command options.
   *
   * Kind, status, and limit come from the contract; the screen owns the default
   * kind of the tab that renders it and the read that follows a change.
   */
  import OptionsBar from "./OptionsBar.svelte";
  import type { FormValues } from "./optionForm";
  import { requireCommand } from "./screens";

  let {
    values = $bindable<FormValues>({}),
    busy = false,
    apply,
  }: {
    values: FormValues;
    busy: boolean;
    apply: (values: FormValues) => void;
  } = $props();
</script>

<OptionsBar
  command={requireCommand("stage.list")}
  bind:values
  {busy}
  prefix="Stage"
  onChange={(next) => apply(next)}
/>
