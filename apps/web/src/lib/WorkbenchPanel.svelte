<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import DatasetsPanel from "./DatasetsPanel.svelte";
  import ModelStagePanel from "./ModelStagePanel.svelte";
  import PortfolioStagePanel from "./PortfolioStagePanel.svelte";
  import StrategyStagePanel from "./StrategyStagePanel.svelte";
  import { navigate, recordId, route } from "./router.svelte";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { clearSelection, select, stages } from "./stages.svelte";
  import { nextTabIndex } from "./tabKeyboard";

  type WorkbenchTab = "data" | "model" | "strategy" | "portfolio";
  const TAB_IDS: readonly WorkbenchTab[] = ["data", "model", "strategy", "portfolio"];
  const initialTab = (route().query.get("tab") ?? "") as WorkbenchTab;
  let tab = $state<WorkbenchTab>(TAB_IDS.includes(initialTab) ? initialTab : "data");
  $effect(() => {
    const fromUrl = (route().query.get("tab") ?? "") as WorkbenchTab;
    const wanted = TAB_IDS.includes(fromUrl) ? fromUrl : "data";
    if (wanted !== tab) {
      tab = wanted;
    }
  });
  let stageId = $state("");
  let tablist = $state<HTMLDivElement | null>(null);

  function moveTab(event: KeyboardEvent, index: number): void {
    const next = nextTabIndex(event.key, index, TAB_IDS.length);
    if (next === null) return;
    event.preventDefault();
    const target = TAB_IDS[next];
    if (target === undefined) return;
    switchTab(target);
    const buttons = tablist?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
    buttons?.[next]?.focus();
  }

  async function openStage(explicit?: string): Promise<void> {
    const id = explicit ?? (stageId.trim() === "" ? recordId() : stageId.trim());
    if (id === null || id === "") return;
    await select(id);
    const kind = stages().detail?.kind;
    tab = kind === "strategy" || kind === "portfolio" || kind === "model" ? kind : "model";
    stageId = "";
  }

  useRecordRoute("workbench", (id) => void openStage(id), clearSelection);

  function switchTab(next: WorkbenchTab): void {
    if (next === tab) {
      return;
    }
    clearSelection();
    tab = next;
    const query = new URLSearchParams(route().query);
    if (next === "data") query.delete("tab");
    else query.set("tab", next);
    navigate("workbench", undefined, query);
  }
</script>

<section class="stack">
  <div class="row"><h2>Diagnostics</h2><span class="spacer"></span><PanelGuide panel="workbench" /></div>
  <div class="row" role="tablist" aria-label="Diagnostic stage tabs" bind:this={tablist}>
    <button
      type="button"
      role="tab"
      id="tab-data"
      aria-selected={tab === "data"}
      aria-controls="workbench-data"
      tabindex={tab === "data" ? 0 : -1}
      class:active={tab === "data"}
      onclick={() => switchTab("data")}
      onkeydown={(event) => moveTab(event, 0)}
    >
      Data
    </button>
    <button
      type="button"
      role="tab"
      id="tab-model"
      aria-selected={tab === "model"}
      aria-controls="workbench-model"
      tabindex={tab === "model" ? 0 : -1}
      class:active={tab === "model"}
      onclick={() => switchTab("model")}
      onkeydown={(event) => moveTab(event, 1)}
    >
      Model
    </button>
    <button
      type="button"
      role="tab"
      id="tab-strategy"
      aria-selected={tab === "strategy"}
      aria-controls="workbench-strategy"
      tabindex={tab === "strategy" ? 0 : -1}
      class:active={tab === "strategy"}
      onclick={() => switchTab("strategy")}
      onkeydown={(event) => moveTab(event, 2)}
    >
      Strategy
    </button>
    <button
      type="button"
      role="tab"
      id="tab-portfolio"
      aria-selected={tab === "portfolio"}
      aria-controls="workbench-portfolio"
      tabindex={tab === "portfolio" ? 0 : -1}
      class:active={tab === "portfolio"}
      onclick={() => switchTab("portfolio")}
      onkeydown={(event) => moveTab(event, 3)}
    >
      Portfolio
    </button>
  </div>

  <nav class="stage-pipeline" aria-label="Diagnostic stage flow" data-testid="stage-pipeline">
    <span class="badge neutral">diagnostic · not evidence</span>
    {#each ["data", "model", "strategy", "portfolio"] as stage, index (stage)}
      {#if index > 0}<span class="pipeline-arrow" aria-hidden="true">→</span>{/if}
      <button
        type="button"
        class="pipeline-step"
        class:current={tab === stage}
        aria-current={tab === stage ? "step" : undefined}
        onclick={() => switchTab(stage as WorkbenchTab)}
      >
        {stage[0]?.toUpperCase()}{stage.slice(1)}
      </button>
    {/each}
  </nav>

  <form class="row" onsubmit={(event) => { event.preventDefault(); void openStage(); }}>
    <input bind:value={stageId} placeholder="Open stage by id" aria-label="Open stage by id" spellcheck="false" class="mono" />
    <button type="submit" disabled={stageId.trim() === ""}>Open stage</button>
  </form>

  <div id={`workbench-${tab}`} role="tabpanel" aria-labelledby={`tab-${tab}`} class="tab-panel">
    {#if tab === "data"}
      <DatasetsPanel />
    {:else if tab === "model"}
      <ModelStagePanel />
    {:else if tab === "strategy"}
      <StrategyStagePanel />
    {:else}
      <PortfolioStagePanel />
    {/if}
  </div>
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }

  button.active {
    background: var(--panel);
    border-color: var(--accent);
    color: var(--accent);
  }

  .tab-panel {
    display: grid;
    gap: 0.8rem;
  }

  .stage-pipeline {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--space-2);
    border: 1px solid var(--line);
    background: var(--surface-sunken);
    padding: var(--space-2) var(--space-3);
  }

  .pipeline-step {
    padding: var(--space-1) var(--space-2);
    font-size: var(--text-xs);
  }

  .pipeline-step.current {
    border-color: var(--accent);
    background: var(--surface-raised);
  }

  .pipeline-arrow {
    color: var(--muted);
    font-family: var(--mono);
  }
</style>
