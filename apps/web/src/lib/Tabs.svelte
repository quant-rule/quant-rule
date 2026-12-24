<script lang="ts">
  /**
   * The one tab strip.
   *
   * The strip owns the WAI-ARIA tabs pattern: one tablist, one selected tab,
   * arrow-key movement, a tab id and a matching panel id per tab, and roving
   * tabindex. The screen keeps the panel, so a tab can be URL-backed without
   * the strip knowing the route.
   */
  import { nextTabIndex } from "./tabKeyboard";

  let {
    tabs,
    active,
    onSelect,
    label = "Sections",
    panelPrefix,
    tabIdPrefix = "tab",
    testId,
  }: {
    tabs: readonly { id: string; label: string }[];
    active: string;
    onSelect: (id: string) => void;
    label?: string;
    /** Prefix of each tab's panel id: `${panelPrefix}-${tab.id}`. */
    panelPrefix: string;
    /** Prefix of each tab button id: `${tabIdPrefix}-${tab.id}`. */
    tabIdPrefix?: string;
    /** Optional stable test id for each tab button. */
    testId?: (id: string) => string;
  } = $props();

  let strip = $state<HTMLDivElement | null>(null);

  function tabId(id: string): string {
    return `${tabIdPrefix}-${id}`;
  }

  function panelId(id: string): string {
    return `${panelPrefix}-${id}`;
  }

  function move(event: KeyboardEvent, index: number): void {
    const next = nextTabIndex(event.key, index, tabs.length);
    if (next === null) return;
    event.preventDefault();
    const target = tabs[next];
    if (target === undefined) return;
    onSelect(target.id);
    const buttons = strip?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
    buttons?.[next]?.focus();
  }
</script>

<div class="row tight tabs" role="tablist" aria-label={label} bind:this={strip}>
  {#each tabs as tab, index (tab.id)}
    <button
      type="button"
      role="tab"
      id={tabId(tab.id)}
      aria-selected={active === tab.id}
      aria-controls={panelId(tab.id)}
      tabindex={active === tab.id ? 0 : -1}
      class:active={active === tab.id}
      data-testid={testId?.(tab.id)}
      onclick={() => onSelect(tab.id)}
      onkeydown={(event) => move(event, index)}
    >
      {tab.label}
    </button>
  {/each}
</div>

<style>
  .tabs {
    border-bottom: 1px solid var(--line);
    gap: var(--space-1);
  }

  [role="tab"] {
    background: transparent;
    border: 1px solid transparent;
    border-bottom: 2px solid transparent;
    border-radius: var(--radius-2) var(--radius-2) 0 0;
    color: var(--muted);
    padding: var(--space-2) var(--space-3);
  }

  [role="tab"]:hover { color: var(--text); }

  [role="tab"].active {
    color: var(--accent);
    border-bottom-color: var(--accent);
    background: var(--panel);
  }
</style>
