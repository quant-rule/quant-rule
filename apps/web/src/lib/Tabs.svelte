<script lang="ts">
  /**
   * The one tab strip.
   *
   * The strip owns the WAI-ARIA tabs pattern: one tablist, one selected tab,
   * arrow-key movement, and a panel id the screen points at. The screen keeps
   * the panel, so a tab can be URL-backed without the strip knowing the route.
   */
  let {
    tabs,
    active,
    onSelect,
    label = "Sections",
    panel,
  }: {
    tabs: readonly { id: string; label: string }[];
    active: string;
    onSelect: (id: string) => void;
    label?: string;
    panel?: string;
  } = $props();

  let strip = $state<HTMLDivElement | null>(null);

  function move(event: KeyboardEvent, index: number): void {
    const keys = ["ArrowRight", "ArrowLeft", "Home", "End"];
    if (!keys.includes(event.key)) return;
    event.preventDefault();
    const last = tabs.length - 1;
    const next =
      event.key === "Home"
        ? 0
        : event.key === "End"
          ? last
          : event.key === "ArrowRight"
            ? (index + 1) % tabs.length
            : (index - 1 + tabs.length) % tabs.length;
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
      id={`tab-${tab.id}`}
      aria-selected={active === tab.id}
      aria-controls={panel}
      tabindex={active === tab.id ? 0 : -1}
      class:active={active === tab.id}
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
