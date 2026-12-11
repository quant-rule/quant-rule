<script lang="ts">
  import { panelGuide } from "./docs";
  import { navigate } from "./router.svelte";
  import type { Section } from "./capabilities";

  let {
    section,
    open,
    onClose,
  }: { section: Section; open: boolean; onClose: () => void } = $props();

  const guide = $derived(panelGuide(section));
</script>

{#if open && guide}
  <div class="scrim" role="presentation" onclick={onClose}>
    <div class="drawer" role="dialog" aria-modal="true" aria-labelledby="guide-title" tabindex="-1" onclick={(event) => event.stopPropagation()} onkeydown={(event) => event.stopPropagation()}>
      <div class="row">
        <span class="badge info">{guide.group}</span>
        <span class="spacer"></span>
        <button type="button" onclick={onClose} aria-label="Close panel guide">Close</button>
      </div>
      <h2 id="guide-title">{guide.title}</h2>
      <p>{guide.purpose}</p>
      <section>
        <h4>How to read it</h4>
        <p class="small">{guide.reading}</p>
      </section>
      <section>
        <h4>Actions</h4>
        <p class="small">{guide.actions}</p>
      </section>
      <section>
        <h4>Evidence</h4>
        <p class="small">{guide.evidence}</p>
      </section>
      <div class="row">
        <button type="button" onclick={() => navigate("help")}>Open the full guide</button>
        <button type="button" class="ghost" onclick={onClose}>Close</button>
      </div>
      <p class="muted xs">Press ? outside an input to reopen this panel’s guide.</p>
    </div>
  </div>
{/if}

<style>
  .scrim {
    position: fixed;
    inset: 0;
    background: var(--scrim);
    z-index: 40;
    display: flex;
    justify-content: flex-end;
  }
  .drawer {
    width: min(28rem, 100%);
    height: 100%;
    overflow-y: auto;
    background: var(--panel);
    border-left: 2px solid var(--text);
    padding: var(--space-5);
    display: grid;
    gap: var(--space-4);
    align-content: start;
  }
  .drawer h2 { text-transform: uppercase; letter-spacing: 0.06em; }
  .drawer section { display: grid; gap: var(--space-1); border-top: 1px solid var(--line); padding-top: var(--space-3); }
</style>
