<script lang="ts">
  /**
   * The semantic colour legend.
   *
   * The roles, tokens, meanings, and contrast rules come from the generated
   * contract. The dialog renders the same table as `help colors`; it never
   * defines a colour of its own.
   */
  import { COLOR_LEGEND } from "./docs";

  let { open, onClose }: { open: boolean; onClose: () => void } = $props();
  let dialog: HTMLDivElement | null = $state(null);
  let closeButton: HTMLButtonElement | null = $state(null);
  let opener: HTMLElement | null = null;

  $effect(() => {
    if (open) {
      opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      queueMicrotask(() => closeButton?.focus());
    } else if (opener !== null) {
      opener.focus();
      opener = null;
    }
  });

  function key(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      onClose();
      return;
    }
    if (event.key !== "Tab" || dialog === null) return;
    const focusable = [
      ...dialog.querySelectorAll<HTMLElement>(
        'button, [href], input, select, textarea, [tabindex]:not([tabindex="-1"])',
      ),
    ].filter((element) => !element.hasAttribute("disabled"));
    if (focusable.length === 0) return;
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last?.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first?.focus();
    }
  }
</script>

<svelte:window onkeydown={(event) => { if (event.key === "Escape" && open) onClose(); }} />

{#if open}
  <div
    class="scrim"
    role="presentation"
    onclick={onClose}
    onkeydown={key}
  >
    <div
      class="dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="colour-title"
      tabindex="-1"
      data-testid="color-legend"
      bind:this={dialog}
      onclick={(event) => event.stopPropagation()}
      onkeydown={(event) => {
        key(event);
        event.stopPropagation();
      }}
    >
      <div class="row">
        <h2 id="colour-title">Semantic colour</h2>
        <span class="spacer"></span>
        <button type="button" bind:this={closeButton} onclick={onClose} aria-label="Close colour legend">Close</button>
      </div>
      <p class="muted small">
        Colour is never the only signal: every status also carries a word and a glyph.
        The legend is generated from the client-surface contract.
      </p>
      <div class="table-scroll">
        <table data-testid="color-legend-table">
          <thead>
            <tr>
              <th scope="col">Role</th>
              <th scope="col">Token</th>
              <th scope="col">Meaning</th>
              <th scope="col">Use</th>
              <th scope="col">Avoid</th>
              <th scope="col">Contrast</th>
            </tr>
          </thead>
          <tbody>
            {#each COLOR_LEGEND as role (role.role)}
              <tr class="tone-{role.role}">
                <th scope="row"><span class="swatch tone-{role.role}" aria-hidden="true"></span>{role.role}</th>
                <td class="mono">{role.token}</td>
                <td>{role.meaning}</td>
                <td class="muted small">{role.use_case}</td>
                <td class="muted small">{role.avoid}</td>
                <td class="small">{role.contrast}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </div>
  </div>
{/if}

<style>
  .scrim {
    position: fixed;
    inset: 0;
    background: var(--scrim);
    z-index: 45;
    display: grid;
    place-items: center;
    padding: var(--space-5);
  }
  .dialog {
    width: min(54rem, 100%);
    max-height: 90vh;
    overflow-y: auto;
    background: var(--panel);
    border: 2px solid var(--text);
    padding: var(--space-5);
    display: grid;
    gap: var(--space-4);
  }
  .dialog h2 { text-transform: uppercase; letter-spacing: 0.06em; }
  .swatch {
    display: inline-block;
    width: 0.8rem;
    height: 0.8rem;
    border: 1px solid var(--line-strong);
    margin-right: var(--space-2);
    vertical-align: middle;
  }
  .swatch.tone-positive { background: var(--positive); }
  .swatch.tone-negative { background: var(--negative); }
  .swatch.tone-caution { background: var(--caution); }
  .swatch.tone-info { background: var(--info); }
  .swatch.tone-cost { background: var(--cost); }
  .swatch.tone-evaluation { background: var(--evaluation); }
  .swatch.tone-neutral { background: var(--muted); }
</style>
