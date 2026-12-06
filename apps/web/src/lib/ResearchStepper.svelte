<script lang="ts">
  /**
   * The three-step pre-registration workflow.
   *
   * The step id is owned by the panel and backed by `?step=`; this component
   * only renders the strip and reports a click. A step is addressable, so a
   * deep link, a reload, and Back and Forward all restore the same view.
   */

  let {
    step,
    steps,
    complete,
    onSelect,
  }: {
    step: string;
    steps: readonly { id: string; label: string; hint: string }[];
    complete?: Readonly<Record<string, boolean>>;
    onSelect: (id: string) => void;
  } = $props();
</script>

<nav class="steps" aria-label="Pre-registration steps" data-testid="research-stepper">
  {#each steps as item, index (item.id)}
    <button
      type="button"
      class="step"
      class:active={step === item.id}
      class:done={complete?.[item.id] === true}
      aria-current={step === item.id ? "step" : undefined}
      data-testid={`research-step-${item.id}`}
      onclick={() => onSelect(item.id)}
    >
      <span class="number" aria-hidden="true">
        {#if complete?.[item.id] === true}✓{:else}{index + 1}{/if}
      </span>
      <span class="copy">
        <span class="label">{item.label}</span>
        <span class="muted small">{item.hint}</span>
      </span>
    </button>
  {/each}
</nav>

<style>
  .steps {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
    gap: var(--space-2);
    border-bottom: 1px solid var(--line);
    padding-bottom: var(--space-3);
  }

  .step {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    text-align: left;
    background: transparent;
    border-color: transparent;
    padding: var(--space-2);
  }

  .step.active {
    border-color: var(--accent);
    background: var(--surface-raised);
  }

  .step.done .number {
    color: var(--ok-text);
    border-color: var(--ok);
  }

  .number {
    display: grid;
    place-items: center;
    width: 1.6rem;
    height: 1.6rem;
    border: 1px solid var(--line);
    border-radius: var(--radius-pill);
    font-family: var(--mono);
    font-size: var(--text-xs);
    flex: none;
  }

  .copy {
    display: grid;
    gap: 2px;
  }

  .label {
    font-weight: 600;
  }
</style>
