<script lang="ts">
  /**
   * The charter reference, the frozen-input contract, and the method facts the
   * charter declares.
   *
   * The programme record carries the paths and the frozen list. Cost and
   * correction fields are rendered only when the record publishes them; the
   * fallback names the charter as the authority instead of inventing values.
   */
  import CopyableId from "./CopyableId.svelte";
  import { labelFor } from "./recordView";

  let {
    tier,
    frozen,
    charter,
    adr,
    costs = null,
    correction = null,
  }: {
    tier: string;
    frozen: readonly string[];
    charter: string;
    adr: string;
    costs?: unknown;
    correction?: unknown;
  } = $props();

  function entries(value: unknown): [string, unknown][] {
    if (value === null || typeof value !== "object" || Array.isArray(value)) {
      return [];
    }
    return Object.entries(value as Record<string, unknown>);
  }

  function display(value: unknown): string {
    if (value === null || value === undefined) {
      return "—";
    }
    if (typeof value === "object") {
      return JSON.stringify(value);
    }
    return String(value);
  }

  function isRecord(value: unknown): boolean {
    return value !== null && typeof value === "object" && !Array.isArray(value);
  }
</script>

<section class="card" data-testid="programme-charter">
  <h3>Charter and decision</h3>

  <div class="reference" data-testid="programme-charter-reference">
    <span class="reference-label">Charter</span>
    <CopyableId
      value={charter}
      display={charter}
      label="charter path"
      field="charter"
      dataValue={JSON.stringify(charter)}
    />
  </div>
  <div class="reference" data-testid="programme-adr-reference">
    <span class="reference-label">ADR</span>
    <CopyableId
      value={adr}
      display={adr}
      label="ADR path"
      field="adr"
      dataValue={JSON.stringify(adr)}
    />
  </div>
  <p class="muted xs" data-testid="programme-reference-note">
    These are repository paths, not browser routes. The client cannot open a
    repository file; copy a path into the repository or an editor to read the
    human-owned document.
  </p>

  <div class="section" data-testid="programme-frozen">
    <h4>Frozen inputs</h4>
    <p class="small">
      The frozen inputs are the tiers held fixed while the <span class="mono">{tier}</span>
      tier changes. A frozen input that needs to change is a new programme, not
      an edit to this one.
    </p>
    {#if frozen.length === 0}
      <p class="muted small">No frozen input is declared.</p>
    {:else}
      <div class="chips">
        {#each frozen as name (name)}
          <span class="badge">{name}</span>
        {/each}
      </div>
    {/if}
  </div>

  <div class="section" data-testid="programme-costs">
    <h4>Cost assumptions</h4>
    {#if costs !== null && costs !== undefined}
      {#if isRecord(costs)}
        <dl class="facts">
          {#each entries(costs) as [key, value] (key)}
            <div>
              <dt>{labelFor(key)}</dt>
              <dd class="mono small">{display(value)}</dd>
            </div>
          {/each}
        </dl>
      {:else}
        <p class="mono small">{display(costs)}</p>
      {/if}
    {:else}
      <p class="muted small">
        The charter declares the commission, slippage, and funding assumptions.
        This machine-readable record does not publish them, so the charter path
        above is the authority.
      </p>
    {/if}
  </div>

  <div class="section" data-testid="programme-correction">
    <h4>Multiple-testing correction</h4>
    {#if correction !== null && correction !== undefined}
      {#if isRecord(correction)}
        <dl class="facts">
          {#each entries(correction) as [key, value] (key)}
            <div>
              <dt>{labelFor(key)}</dt>
              <dd class="mono small">{display(value)}</dd>
            </div>
          {/each}
        </dl>
      {:else}
        <p class="mono small">{display(correction)}</p>
      {/if}
    {:else}
      <p class="muted small">
        The charter declares the correction method, primary-cell count, and
        family-wise alpha. This record does not publish those method fields; the
        primary cells are marked in the cell table, and the charter path above is
        the authority for the correction.
      </p>
    {/if}
  </div>
</section>

<style>
  .reference {
    display: grid;
    grid-template-columns: minmax(5rem, 7rem) minmax(0, 1fr);
    gap: var(--space-2);
    align-items: baseline;
  }

  .reference-label {
    color: var(--muted);
    font-size: var(--text-sm);
  }

  .section {
    display: grid;
    gap: var(--space-2);
    padding-top: var(--space-2);
    border-top: 1px solid var(--line);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .facts {
    display: grid;
    gap: var(--space-1);
    margin: 0;
  }

  .facts div {
    display: grid;
    grid-template-columns: minmax(8rem, 14rem) minmax(0, 1fr);
    gap: var(--space-3);
    border-bottom: 1px solid var(--line);
    padding-bottom: var(--space-1);
  }

  dt {
    color: var(--muted);
    font-size: var(--text-sm);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  @media (max-width: 720px) {
    .reference,
    .facts div {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-1);
    }
  }
</style>
