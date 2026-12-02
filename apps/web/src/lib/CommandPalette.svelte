<script lang="ts">
  /**
   * The browser command palette.
   *
   * The command list is the generated contract; the palette adds presentation
   * and a small recently-opened list. It never runs a command locally: a
   * selection navigates to the screen that owns the use case.
   */
  import { COMMANDS } from "./generated/contract";
  import { navigate, recentRecords } from "./router.svelte";
  import { SCREEN_BINDINGS } from "./screens";

  let {
    open,
    onClose,
  }: { open: boolean; onClose: () => void } = $props();

  let query = $state("");
  let cursor = $state(0);
  let input = $state<HTMLInputElement | null>(null);
  const recent = $derived(open ? recentRecords() : []);
  const commands = $derived(
    COMMANDS.filter((command) => {
      const text = query.trim().toLowerCase();
      return (
        text === "" ||
        command.name.toLowerCase().includes(text) ||
        command.summary.toLowerCase().includes(text)
      );
    }).slice(0, 20),
  );
  const items = $derived([...commands.map((command) => ({ kind: "command" as const, command })), ...recent.map((record) => ({ kind: "recent" as const, record }))]);

  $effect(() => {
    if (open) {
      query = "";
      cursor = 0;
      input?.focus();
    }
  });

  function choose(index: number): void {
    const item = items[index];
    if (item === undefined) {
      return;
    }
    if (item.kind === "command") {
      navigate(SCREEN_BINDINGS[item.command.id].section);
    } else {
      navigate(item.record.section, item.record.id);
    }
    onClose();
  }

  function keydown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.preventDefault();
      onClose();
      return;
    }
    if (event.key === "ArrowDown") {
      event.preventDefault();
      cursor = Math.min(cursor + 1, items.length - 1);
      return;
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      cursor = Math.max(cursor - 1, 0);
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      choose(cursor);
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
        aria-label="Search commands"
        data-testid="command-palette-search"
        placeholder="Search commands or screens…"
        spellcheck="false"
      />
      <div class="list" role="listbox" aria-label="Commands and recent records">
        {#each items as item, index (item.kind === "command" ? item.command.id : `${item.record.section}:${item.record.id}`)}
          <button
            type="button"
            role="option"
            aria-selected={index === cursor}
            class:active={index === cursor}
            data-testid="command-palette-item"
            onclick={() => choose(index)}
          >
            {#if item.kind === "command"}
              <span class="mono">{item.command.name}</span>
              <span class="muted small">{item.command.summary}</span>
            {:else}
              <span class="mono">{item.record.id}</span>
              <span class="muted small">Recent record · {item.record.section}</span>
            {/if}
          </button>
        {/each}
        {#if items.length === 0}
          <p class="muted">No matching command.</p>
        {/if}
      </div>
      <p class="muted small">↑↓ move · Enter open · Esc close</p>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(4, 7, 12, 0.72);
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
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.45);
  }
  input {
    font: inherit;
    color: inherit;
    background: #0d1219;
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.55rem 0.65rem;
  }
  .list { max-height: 50vh; overflow: auto; display: grid; gap: 0.15rem; }
  button {
    display: grid;
    gap: 0.1rem;
    text-align: left;
    background: transparent;
    border-color: transparent;
    padding: 0.45rem 0.55rem;
  }
  button.active { background: #17202b; border-color: var(--line); }
  .mono { font-family: ui-monospace, SFMono-Regular, monospace; }
  .muted { color: var(--muted); }
  .small { font-size: 0.78rem; }
</style>
