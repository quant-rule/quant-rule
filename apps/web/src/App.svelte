<script lang="ts">
  import { onMount } from "svelte";
  import CommandPalette from "./lib/CommandPalette.svelte";
  import ConfigsPanel from "./lib/ConfigsPanel.svelte";
  import ConnectionPanel from "./lib/ConnectionPanel.svelte";
  import DatasetsPanel from "./lib/DatasetsPanel.svelte";
  import HelpPanel from "./lib/HelpPanel.svelte";
  import HistoryPanel from "./lib/HistoryPanel.svelte";
  import InspectPanel from "./lib/InspectPanel.svelte";
  import OperationsPanel from "./lib/OperationsPanel.svelte";
  import OverviewPanel from "./lib/OverviewPanel.svelte";
  import PacksPanel from "./lib/PacksPanel.svelte";
  import ProfilesPanel from "./lib/ProfilesPanel.svelte";
  import ProgrammePanel from "./lib/ProgrammePanel.svelte";
  import ResearchPanel from "./lib/ResearchPanel.svelte";
  import RunsPanel from "./lib/RunsPanel.svelte";
  import ProfileSwitcher from "./lib/ProfileSwitcher.svelte";
  import SimulationChartHarness from "./lib/SimulationChartHarness.svelte";
  import SimulationRunsPanel from "./lib/SimulationRunsPanel.svelte";
  import WorkbenchPanel from "./lib/WorkbenchPanel.svelte";
  import { GROUPS, SECTIONS } from "./lib/capabilities";
  import { navigate, route } from "./lib/router.svelte";
  import { initialise } from "./lib/connection.svelte";
  import { load as loadProfiles } from "./lib/profiles.svelte";
  import { transport } from "./lib/transport";

  const sections = SECTIONS;
  const grouped = GROUPS.map((group) => ({
    group,
    items: SECTIONS.filter((item) => item.group === group),
  }));

  const section = $derived(route().section);
  let openId = $state("");
  let paletteOpen = $state(false);
  const fixture = new URLSearchParams(window.location.search).get("fixture");

  function shortcut(event: KeyboardEvent): void {
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
      event.preventDefault();
      paletteOpen = !paletteOpen;
    }
  }

  onMount(() => {
    if (fixture === "simulation-chart") {
      return;
    }
    // Apply the stored token first, then load the profile list with it.
    void (async () => {
      await initialise();
      await loadProfiles();
    })();
  });
</script>

<svelte:window onkeydown={shortcut} />

{#if fixture === "simulation-chart"}
  <SimulationChartHarness />
{:else}
<div class="app">
  <aside class="sidebar">
    <div class="brand">
      <div class="mark">Q</div>
      <div>
        <strong>Quant Rule</strong>
        <div class="muted small">Trading edge research</div>
      </div>
    </div>

    <nav aria-label="Sections">
      {#each grouped as group (group.group)}
        <div class="group-label">{group.group}</div>
        {#each group.items as item (item.id)}
          <button
            class:active={section === item.id}
            aria-current={section === item.id ? "page" : undefined}
            onclick={() => navigate(item.id)}
          >
            <span>{item.label}</span>
            <small>{item.hint}</small>
          </button>
        {/each}
      {/each}
    </nav>

    <div class="foot">
      <div class="muted small">No account. One researcher.</div>
    </div>
  </aside>

  <main>
    {#if $transport.reconnecting || $transport.lastError !== null}
      <div class="reconnect" data-testid="reconnect-banner" role="status" aria-live="polite">
        <strong>{$transport.reconnecting ? "Reconnecting to the gateway" : "Gateway unavailable"}</strong>
        <span>{$transport.lastError ?? ""}</span>
      </div>
    {/if}

    <header class="topbar">
      <h1>{sections.find((item) => item.id === section)?.label}</h1>
      <form
        class="open-id"
        onsubmit={(event) => {
          event.preventDefault();
          const id = openId.trim();
          if (id !== "") navigate(section, id);
          openId = "";
        }}
      >
        <input bind:value={openId} placeholder="Open record by id" aria-label="Open record by id" spellcheck="false" class="mono" />
        <button type="submit" disabled={openId.trim() === ""}>Open</button>
      </form>
      <button type="button" data-testid="command-palette-open" aria-keyshortcuts="Control+K Meta+K" onclick={() => (paletteOpen = true)}>
        Commands
      </button>
      <ProfileSwitcher />
    </header>

    <section class="content">
      {#if section === "overview"}
        <OverviewPanel />
      {:else if section === "connection"}
        <ConnectionPanel />
      {:else if section === "profiles"}
        <ProfilesPanel />
      {:else if section === "workbench"}
        <WorkbenchPanel />
      {:else if section === "datasets"}
        <DatasetsPanel />
      {:else if section === "configs"}
        <ConfigsPanel onOpenRuns={() => navigate("runs")} />
      {:else if section === "runs"}
        <RunsPanel />
      {:else if section === "packs"}
        <PacksPanel />
      {:else if section === "programme"}
        <ProgrammePanel />
      {:else if section === "research"}
        <ResearchPanel />
      {:else if section === "operations"}
        <OperationsPanel />
      {:else if section === "simulation"}
        <SimulationRunsPanel />
      {:else if section === "history"}
        <HistoryPanel />
      {:else if section === "inspect"}
        <InspectPanel />
      {:else if section === "help"}
        <HelpPanel />
      {/if}
    </section>
  </main>
</div>
<CommandPalette open={paletteOpen} onClose={() => (paletteOpen = false)} />
{/if}

<style>
  .app {
    display: grid;
    grid-template-columns: 250px minmax(0, 1fr);
    min-height: 100vh;
  }

  .sidebar {
    background: #0b0e13;
    border-right: 1px solid var(--line);
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .brand {
    display: flex;
    gap: 0.65rem;
    align-items: center;
    padding: 0.35rem 0.2rem 0.8rem;
    border-bottom: 1px solid var(--line);
  }

  .mark {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    color: #06211d;
    display: grid;
    place-items: center;
    font-weight: 800;
  }

  nav { display: grid; gap: 0.3rem; }
  .group-label { color: var(--muted); font-size: 0.68rem; text-transform: uppercase; letter-spacing: 0.08em; margin: 0.5rem 0.2rem 0.1rem; }

  nav button {
    display: grid;
    gap: 0.1rem;
    background: transparent;
    border-color: transparent;
    text-align: left;
    padding: 0.6rem 0.7rem;
  }

  nav button small { color: var(--muted); }
  nav button.active { background: var(--panel); border-color: var(--line); }
  nav button.active span { color: var(--accent); }

  .foot {
    margin-top: auto;
    border-top: 1px solid var(--line);
    padding-top: 0.8rem;
  }

  main { min-width: 0; display: flex; flex-direction: column; }

  .topbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 1rem 1.25rem;
    border-bottom: 1px solid var(--line);
    background: #11161e;
  }

  .reconnect {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: baseline;
    padding: 0.6rem 1.25rem;
    background: #241f14;
    border-bottom: 1px solid var(--warn);
    color: var(--warn);
    font-size: 0.9rem;
  }

  .content { padding: 1.25rem; }

  .open-id { display: flex; gap: 0.35rem; align-items: center; }
  .open-id input { font: inherit; color: inherit; background: var(--panel); border: 1px solid var(--line); border-radius: 8px; padding: 0.35rem 0.5rem; width: 16rem; }

  @media (max-width: 800px) {
    .app { grid-template-columns: 1fr; }
    .sidebar { border-right: none; border-bottom: 1px solid var(--line); }
    nav { grid-template-columns: repeat(2, 1fr); }
    .foot { display: none; }
  }
</style>
