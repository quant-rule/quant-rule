<script lang="ts">
  /**
   * The six inspected config sections as labelled fields.
   *
   * The renderer walks the published JSON without choosing or deriving a
   * value: object keys become labelled rows, arrays become numbered lists, and
   * a leaf keeps its exact published text. The raw document stays behind the
   * caller's `RawJson` disclosure.
   */
  import { labelFor } from "./recordView";
  import type { ConfigDetail } from "./types";

  let { detail }: { detail: ConfigDetail } = $props();

  interface Section {
    readonly name: string;
    readonly value: unknown;
  }

  const sections = $derived<Section[]>([
    { name: "run", value: detail.run },
    { name: "data", value: detail.data },
    { name: "model", value: detail.model },
    { name: "execution", value: detail.execution },
    { name: "portfolio", value: detail.portfolio },
    { name: "strategy", value: detail.strategy },
  ]);

  function recordOf(value: unknown): Record<string, unknown> | null {
    return value !== null && typeof value === "object" && !Array.isArray(value)
      ? (value as Record<string, unknown>)
      : null;
  }

  function leaf(value: unknown): string {
    if (typeof value === "string") {
      return value;
    }
    if (typeof value === "number" || typeof value === "boolean") {
      return String(value);
    }
    return JSON.stringify(value) ?? "null";
  }

  function isMissing(value: unknown): boolean {
    return value === null || value === undefined;
  }

  // A section with a null value is an absent file; it is named rather than
  // hidden, because the absence is part of what the config record publishes.
  function sectionState(value: unknown): string {
    return isMissing(value) ? "absent" : "present";
  }
</script>

{#each sections as section (section.name)}
  <section
    class="card config-section"
    data-field={`sections.${section.name}`}
    data-value={JSON.stringify(section.value === undefined ? null : section.value)}
  >
    <header class="row">
      <h4>{labelFor(section.name)}</h4>
      <span class="badge">{sectionState(section.value)}</span>
    </header>
    {#if isMissing(section.value)}
      <p class="notice">No {section.name} section.</p>
    {:else}
      {@render renderValue(section.value, `sections.${section.name}`, 0)}
    {/if}
  </section>
{/each}

{#snippet renderValue(value: unknown, path: string, depth: number)}
  {@const record = recordOf(value)}
  {#if isMissing(value)}
    <span class="muted small">null</span>
  {:else if Array.isArray(value)}
    {#if value.length === 0}
      <span class="muted small">empty list</span>
    {:else}
      <ol class="config-array">
        {#each value as item, index (index)}
          <li>
            <span class="muted xs mono">[{index}]</span>
            {@render renderValue(item, `${path}[${index}]`, depth + 1)}
          </li>
        {/each}
      </ol>
    {/if}
  {:else if record !== null}
    {#if Object.keys(record).length === 0}
      <span class="muted small">empty object</span>
    {:else}
      <dl class="config-fields">
        {#each Object.entries(record) as [key, child] (key)}
          <div class="config-row" class:nested={depth > 0}>
            <dt>
              {labelFor(key)}
              <span class="mono faint xs">{key}</span>
            </dt>
            <dd>{@render renderValue(child, `${path}.${key}`, depth + 1)}</dd>
          </div>
        {/each}
      </dl>
    {/if}
  {:else}
    <span
      class="mono config-leaf"
      data-field={path}
      data-value={JSON.stringify(value)}
    >{leaf(value)}</span>
  {/if}
{/snippet}

<style>
  .config-section {
    gap: var(--space-2);
  }

  .config-fields {
    display: grid;
    gap: 0;
    margin: 0;
  }

  .config-row {
    display: grid;
    grid-template-columns: minmax(10rem, 16rem) minmax(0, 1fr);
    gap: var(--space-3);
    padding: var(--space-1) 0;
    border-bottom: 1px solid var(--line);
    align-items: baseline;
  }

  .config-row:last-child {
    border-bottom: 0;
  }

  .config-row.nested {
    border-left: 1px solid var(--line);
    padding-left: var(--space-3);
  }

  dt {
    color: var(--muted);
    font-size: var(--text-sm);
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: baseline;
  }

  dd {
    margin: 0;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .config-array {
    margin: 0;
    padding-left: var(--space-4);
    display: grid;
    gap: var(--space-1);
  }

  .config-leaf {
    overflow-wrap: anywhere;
  }

  @media (max-width: 720px) {
    .config-row { grid-template-columns: minmax(0, 1fr); gap: var(--space-1); }
  }
</style>
