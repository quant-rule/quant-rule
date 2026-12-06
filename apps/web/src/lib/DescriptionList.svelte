<script lang="ts">
  /**
   * A record detail rendered from a generated `ViewSpec`.
   *
   * The detail covers every declared field path and keeps the raw value in
   * `data-value`, and it renders an array of records as a table rather than as
   * numbered key/value rows.
   */
  import DataTable from "./DataTable.svelte";
  import CopyableId from "./CopyableId.svelte";
  import { descriptionNodes, type DescriptionNode } from "./description";
  import type { ViewSpec } from "./generated/contract";
  import type { Formatters, Labels } from "./recordView";

  let {
    view,
    value,
    labels,
    formatters,
    testIds,
    hidden,
    density = "normal",
  }: {
    view: ViewSpec;
    value: unknown;
    labels?: Labels;
    formatters?: Formatters;
    testIds?: Readonly<Record<string, string>>;
    hidden?: readonly string[];
    density?: "normal" | "compact";
  } = $props();

  const nodes = $derived(descriptionNodes(view, value, { labels, formatters, testIds, hidden }));
</script>

{#snippet renderNodes(items: readonly DescriptionNode[], depth: number)}
  <dl class="description" class:nested={depth > 0}>
    {#each items as node (node.path)}
      {#if node.kind === "pair"}
        <div class="pair" data-testid={node.testId}>
          <dt>{node.label}</dt>
          <dd class:num={node.numeric} class:mono={node.mono && !node.numeric && !node.identifier}>
            {#if node.identifier && typeof node.raw === "string"}
              <CopyableId
                value={node.raw}
                display={node.display}
                label={node.label}
                field={node.path}
                dataValue={node.dataValue}
              />
            {:else}
              <span data-field={node.path} data-value={node.dataValue}>{node.display}</span>
            {/if}
          </dd>
        </div>
      {:else if node.kind === "chips"}
        <div class="pair" data-testid={node.testId}>
          <dt>{node.label}</dt>
          <dd class="chips" data-field={node.path} data-value={node.dataValue}>
            {#each node.items as item, index (index)}
              <span class="badge">{item}</span>
            {/each}
          </dd>
        </div>
      {:else if node.kind === "table"}
        <section class="group" data-field={node.path} data-value={node.dataValue} data-testid={node.testId}>
          <h4>{node.label}</h4>
          {#if node.summary}<p class="muted small">{node.summary}</p>{/if}
          <DataTable
            view={node.view}
            rows={node.rows}
            {labels}
            {formatters}
            {density}
            fieldPrefix={node.path}
            empty={`No ${node.label.toLowerCase()}.`}
          />
        </section>
      {:else}
        <section class="group" data-field={node.path} data-value={node.dataValue} data-testid={node.testId}>
          <h4>{node.label}</h4>
          {#if node.summary}<p class="muted small">{node.summary}</p>{/if}
          {@render renderNodes(node.nodes, depth + 1)}
        </section>
      {/if}
    {/each}
  </dl>
{/snippet}

{@render renderNodes(nodes, 0)}

<style>
  .description {
    display: grid;
    gap: var(--space-1);
    margin: 0;
  }

  .description.nested {
    padding-left: var(--space-3);
    border-left: 1px solid var(--line);
  }

  .pair {
    display: grid;
    grid-template-columns: minmax(8rem, 14rem) minmax(0, 1fr);
    gap: var(--space-3);
    padding: var(--space-1) 0;
    border-bottom: 1px solid var(--line);
    align-items: baseline;
  }

  .pair:last-child { border-bottom: 0; }

  dt {
    color: var(--muted);
    font-size: var(--text-sm);
  }

  dd {
    margin: 0;
    min-width: 0;
    overflow-wrap: anywhere;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
  }

  .group {
    display: grid;
    gap: var(--space-2);
    padding: var(--space-2) 0;
  }

  @media (max-width: 720px) {
    .pair { grid-template-columns: minmax(0, 1fr); gap: var(--space-1); }
  }
</style>
