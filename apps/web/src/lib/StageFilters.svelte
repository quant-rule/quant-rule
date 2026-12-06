<script lang="ts">
  /**
   * The stage filters, generated from the `stage.list` command options.
   *
   * Status and limit come from the contract; the screen owns the fixed kind of
   * its tab, the options it renders, and the read that follows a change.
   */
  import OptionsBar from "./OptionsBar.svelte";
  import type { FormValues } from "./optionForm";
  import { requireCommand } from "./screens";

  let {
    values = $bindable<FormValues>({}),
    busy = false,
    apply,
    only,
  }: {
    values: FormValues;
    busy: boolean;
    apply: (values: FormValues) => void;
    /** The contract options this tab renders; the tab fixes `kind` itself. */
    only?: readonly string[];
  } = $props();
</script>

<OptionsBar
  command={requireCommand("stage.list")}
  bind:values
  {busy}
  {only}
  prefix="Stage"
  onChange={(next) => apply(next)}
/>
