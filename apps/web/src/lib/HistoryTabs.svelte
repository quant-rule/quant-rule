<script lang="ts">
  /**
   * The history kind tabs.
   *
   * The shared `Tabs` primitive owns the WAI-ARIA tab pattern, the selected
   * state, and the arrow-key movement. The history screen also carries one
   * stable test seam per kind, which the primitive does not know about; this
   * wrapper attaches that seam after the primitive renders so the ARIA behavior
   * still has exactly one implementation.
   */
  import Tabs from "./Tabs.svelte";

  let {
    tabs,
    active,
    onSelect,
    panel,
  }: {
    tabs: readonly { id: string; label: string }[];
    active: string;
    onSelect: (id: string) => void;
    panel?: string;
  } = $props();

  let host = $state<HTMLDivElement | null>(null);

  $effect(() => {
    const element = host;
    if (element === null) return;
    const buttons = element.querySelectorAll<HTMLButtonElement>('[role="tab"]');
    tabs.forEach((tab, index) => {
      const button = buttons[index];
      if (button !== undefined) {
        button.setAttribute("data-testid", `history-tab-${tab.id}`);
      }
    });
  });
</script>

<div bind:this={host} data-testid="history-tabs">
  <Tabs {tabs} {active} {onSelect} {panel} label="History kinds" />
</div>
