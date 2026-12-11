<script lang="ts">
  import { openGuide } from "./guide.svelte";

  let { panel }: { panel: string } = $props();
</script>

<button
  type="button"
  class="ghost small"
  data-testid={`panel-guide-${panel}`}
  title={`Open the ${panel} guide`}
  onclick={() => openGuide(panel)}
>
  Guide
</button>

<style>
  button {
    justify-self: end;
  }
</style>
