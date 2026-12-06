<script lang="ts">
  /**
   * The signal list with its published inputs.
   *
   * The four metadata cells come from the generated `ArtifactSummary` view, so
   * every declared field and its raw `data-value` survives. The inputs are the
   * references the record or the verified document publishes; a missing config
   * id is shown as unpublished, never guessed from the artifact.
   */
  import { VIEWS } from "./generated/contract";
  import { tableCells, type Formatters, type Labels } from "./recordView";
  import type { ArtifactRecord } from "./signals";
  import SignalInputs, {
    type SignalInputValues,
  } from "./SignalInputs.svelte";

  let {
    items,
    labels,
    formatters,
    inputFor,
    selected = null,
    loading = false,
    loadingFor,
    onOpen,
    onReadInputs,
    empty = "No signals. Create one above.",
  }: {
    items: readonly ArtifactRecord[];
    labels: Labels;
    formatters: Formatters;
    inputFor: (record: ArtifactRecord) => SignalInputValues;
    selected?: string | null;
    loading?: boolean;
    loadingFor?: (record: ArtifactRecord) => boolean;
    onOpen: (id: string) => void;
    onReadInputs?: (record: ArtifactRecord) => void;
    empty?: string;
  } = $props();

  const columns = VIEWS.ArtifactSummary.fields;
  const columnCount = columns.length + 2;
</script>

<div class="table-scroll">
  <table aria-busy={loading}>
    <thead>
      <tr>
        {#each columns as field (field.name)}
          <th>{labels[field.name] ?? field.name}</th>
        {/each}
        <th>Inputs</th>
        <th class="right">Actions</th>
      </tr>
    </thead>
    <tbody>
      {#if items.length === 0}
        <tr>
          <td colspan={columnCount} class="muted">{empty}</td>
        </tr>
      {:else}
        {#each items as item (item.summary.artifact_id)}
          {@const id = item.summary.artifact_id}
          <tr class:selected={selected === id}>
            {#each tableCells(VIEWS.ArtifactSummary, item.summary, formatters) as cell (cell.field)}
              <td
                data-field={cell.field}
                data-value={cell.dataValue}
                class:mono={cell.mono}
                class:num={cell.field === "bytes"}
              >
                {cell.display}
              </td>
            {/each}
            <td class="inputs-cell">
              <SignalInputs
                inputs={inputFor(item)}
                loading={loadingFor?.(item) ?? false}
                onLoad={onReadInputs === undefined ? undefined : () => onReadInputs(item)}
                compact
              />
            </td>
            <td class="actions">
              <button
                type="button"
                class="link"
                aria-label={`Open signal ${id}`}
                onclick={() => onOpen(id)}
              >
                Open
              </button>
            </td>
          </tr>
        {/each}
      {/if}
    </tbody>
  </table>
</div>

<style>
  tr.selected {
    background: var(--surface-raised);
  }

  .inputs-cell {
    min-width: 16rem;
  }

  .actions {
    text-align: right;
    white-space: nowrap;
  }

  button.link {
    background: transparent;
    border: 0;
    padding: 0;
    color: var(--accent);
    cursor: pointer;
    font: inherit;
  }

  @media (max-width: 1000px) {
    .inputs-cell {
      min-width: 12rem;
    }
  }
</style>
