<script lang="ts">
  /**
   * The history kind tabs.
   *
   * The shared `Tabs` primitive owns the WAI-ARIA tab pattern, the selected
   * state, and the arrow-key movement. The history screen also carries one
   * stable test seam per kind, which the primitive takes as a callback.
   */
  import Tabs from "./Tabs.svelte";

  let {
    tabs,
    active,
    onSelect,
    panelPrefix,
  }: {
    tabs: readonly { id: string; label: string }[];
    active: string;
    onSelect: (id: string) => void;
    panelPrefix: string;
  } = $props();
</script>

<div data-testid="history-tabs">
  <Tabs
    {tabs}
    {active}
    {onSelect}
    {panelPrefix}
    label="History kinds"
    testId={(id) => `history-tab-${id}`}
  />
</div>
