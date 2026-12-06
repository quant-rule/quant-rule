<script lang="ts">
  /**
   * The browser command palette.
   *
   * The command list is the generated contract; the palette adds presentation
   * and a small recently-opened list. It never runs a command locally: a
   * selection navigates to the screen that owns the use case and focuses the
   * exact control the generated binding names.
   */
  import { SECTIONS, type Section } from "./capabilities";
  import { COMMANDS, type CommandSpec } from "./generated/contract";
  import type { RecentRecord } from "./router.svelte";
  import { navigate, recentRecords } from "./router.svelte";
  import { SCREEN_BINDINGS } from "./screens";

  type PaletteItem =
    | { kind: "command"; command: CommandSpec }
    | { kind: "recent"; record: RecentRecord };

  const SECTION_LABELS = new Map(
    SECTIONS.map((section) => [section.id, section.label]),
  );

  function sectionLabel(section: Section): string {
    return SECTION_LABELS.get(section) ?? section;
  }

  function searchText(command: CommandSpec): string {
    const binding = SCREEN_BINDINGS[command.id];
    return [
      command.name,
      command.usage,
      command.summary,
      command.output,
      command.family,
      command.notes.join(" "),
      command.options.map((option) => option.name).join(" "),
      command.positionals.map((positional) => positional.name).join(" "),
      sectionLabel(binding.section),
      binding.control,
      binding.component,
      binding.testId,
    ]
      .join(" ")
      .toLowerCase();
  }

  const SEARCH_INDEX = new Map(
    COMMANDS.map((command) => [command.id, searchText(command)]),
  );

  let {
    open,
    onClose,
  }: { open: boolean; onClose: () => void } = $props();

  let query = $state("");
  let cursor = $state(0);
  let input = $state<HTMLInputElement | null>(null);
  let opener = $state<HTMLElement | null>(null);
  let choosing = $state(false);

  const commands = $derived.by<CommandSpec[]>(() => {
    const needle = query.trim().toLowerCase();
    return COMMANDS.filter(
      (command) =>
        needle === "" || (SEARCH_INDEX.get(command.id) ?? "").includes(needle),
    );
  });

  const recent = $derived.by<RecentRecord[]>(() => {
    if (!open) return [];
    const needle = query.trim().toLowerCase();
    return recentRecords().filter(
      (record) =>
        needle === "" ||
        record.id.toLowerCase().includes(needle) ||
        sectionLabel(record.section).toLowerCase().includes(needle),
    );
  });

  const items = $derived.by<PaletteItem[]>(() => [
    ...commands.map((command): PaletteItem => ({ kind: "command", command })),
    ...recent.map((record): PaletteItem => ({ kind: "recent", record })),
  ]);

  const activeIndex = $derived(
    items.length === 0 ? -1 : Math.min(cursor, items.length - 1),
  );
  const activeId = $derived(
    activeIndex < 0 ? undefined : `palette-option-${activeIndex}`,
  );
  const count = $derived.by(() => {
    const noun = commands.length === 1 ? "command" : "commands";
    const commandCount =
      query.trim() === ""
        ? `${commands.length} ${noun}`
        : `${commands.length} of ${COMMANDS.length} commands`;
    if (recent.length === 0) return commandCount;
    return `${commandCount} · ${recent.length} recent ${recent.length === 1 ? "record" : "records"}`;
  });

  $effect(() => {
    if (open) {
      const active = document.activeElement;
      opener = active instanceof HTMLElement ? active : null;
      choosing = false;
      query = "";
      cursor = 0;
      input?.focus();
    } else if (!choosing) {
      opener?.focus();
      opener = null;
    }
  });

  $effect(() => {
    if (!open || activeId === undefined) return;
    document.getElementById(activeId)?.scrollIntoView({ block: "nearest" });
  });

  function focusControl(testId: string): void {
    const selector = `[data-testid="${testId}"]`;
    let remaining = 60;
    const attempt = (): void => {
      const target = document.querySelector<HTMLElement>(selector);
      if (target !== null && target.getClientRects().length > 0) {
        // A panel's stable test id often sits on its table or region wrapper.
        // A negative tab index makes that exact control programmatically
        // focusable without inserting it into the page's tab order.
        if (!target.hasAttribute("tabindex")) {
          target.setAttribute("tabindex", "-1");
        }
        target.focus({ preventScroll: true });
        target.scrollIntoView({ block: "center", inline: "nearest" });
        return;
      }
      remaining -= 1;
      if (remaining > 0) {
        window.setTimeout(attempt, 50);
      }
    };
    window.setTimeout(attempt, 0);
  }

  function choose(index: number): void {
    const item = items[index];
    if (item === undefined) {
      return;
    }
    choosing = true;
    if (item.kind === "command") {
      const binding = SCREEN_BINDINGS[item.command.id];
      navigate(binding.section);
      onClose();
      focusControl(binding.testId);
    } else {
      navigate(item.record.section, item.record.id);
      onClose();
    }
  }

  function keydown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
      return;
    }
    if (event.key === "Tab") {
      // The search box is the palette's only tab stop. Keeping focus there is
      // the trap; the active option is announced with aria-activedescendant.
      event.preventDefault();
      input?.focus();
      return;
    }
    if (event.key === "ArrowDown") {
      event.preventDefault();
      cursor = Math.min(activeIndex + 1, Math.max(items.length - 1, 0));
      return;
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      cursor = Math.max(activeIndex - 1, 0);
      return;
    }
    if (event.key === "Home") {
      event.preventDefault();
      cursor = 0;
      return;
    }
    if (event.key === "End") {
      event.preventDefault();
      cursor = Math.max(items.length - 1, 0);
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      choose(activeIndex);
    }
  }
</script>

{#if open}
  <div class="backdrop" role="presentation" onclick={onClose}>
    <div
      class="palette"
      role="dialog"
      aria-modal="true"
      aria-label="Command palette"
      tabindex="-1"
      data-testid="command-palette"
      onclick={(event) => event.stopPropagation()}
      onkeydown={keydown}
    >
      <input
        bind:this={input}
        bind:value={query}
        oninput={() => (cursor = 0)}
        role="combobox"
        aria-label="Search commands"
        aria-controls="palette-results"
        aria-expanded="true"
        aria-haspopup="listbox"
        aria-autocomplete="list"
        aria-activedescendant={activeId}
        data-testid="command-palette-search"
        placeholder="Search by usage, family, or screen…"
        spellcheck="false"
        autocomplete="off"
      />
      <p class="muted small count" data-testid="command-palette-count" role="status" aria-live="polite">
        {count}
      </p>
      <div id="palette-results" class="list" role="listbox" aria-label="Commands and recent records">
        {#each items as item, index (item.kind === "command" ? item.command.id : `${item.record.section}:${item.record.id}`)}
          <button
            type="button"
            role="option"
            id={`palette-option-${index}`}
            aria-selected={index === activeIndex}
            tabindex="-1"
            class:active={index === activeIndex}
            data-testid="command-palette-item"
            onclick={() => choose(index)}
          >
            {#if item.kind === "command"}
              <span class="mono">{item.command.name}</span>
              <span class="muted small">{item.command.summary}</span>
              <span class="muted small">
                {item.command.family} · {sectionLabel(SCREEN_BINDINGS[item.command.id].section)}
              </span>
            {:else}
              <span class="mono">{item.record.id}</span>
              <span class="muted small">Recent record · {sectionLabel(item.record.section)}</span>
            {/if}
          </button>
        {/each}
        {#if items.length === 0}
          <p class="muted">No matching command. Search by name, usage, family, or screen label.</p>
        {/if}
      </div>
      <p class="muted small">↑↓ move · Enter open · Esc close · Cmd/Ctrl+K toggles</p>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: var(--scrim);
    display: grid;
    place-items: start center;
    padding-top: 8vh;
    z-index: 20;
  }
  .palette {
    width: min(44rem, calc(100vw - 2rem));
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 14px;
    padding: 0.9rem;
    display: grid;
    gap: 0.6rem;
    box-shadow: var(--shadow-3);
  }
  input {
    font: inherit;
    color: inherit;
    background: var(--field);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.55rem 0.65rem;
  }
  .count { margin: 0; }
  .list { max-height: 50vh; overflow: auto; display: grid; gap: 0.15rem; }
  button {
    display: grid;
    gap: 0.1rem;
    text-align: left;
    background: transparent;
    border-color: transparent;
    padding: 0.45rem 0.55rem;
  }
  button.active { background: var(--surface-raised); border-color: var(--line); }
</style>
