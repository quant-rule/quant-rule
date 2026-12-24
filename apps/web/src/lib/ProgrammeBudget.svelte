<script lang="ts">
  /**
   * The programme budget, the iteration counter, and the one-shot holdout.
   *
   * The holdout is a research-risk state, never a success state: an open or
   * final holdout is a warning. The iteration bar counts the improvement runs
   * the evidence service links to this programme tier against the declared cap;
   * the client never invents an iteration count.
   */
  import { formatInteger } from "./format";
  import type { ProgrammeBudget } from "./programme";

  let {
    budget,
    iterationsUsed,
  }: {
    budget: ProgrammeBudget;
    iterationsUsed: number | null;
  } = $props();

  const cap = $derived(
    Number.isFinite(Number(budget.iteration_cap))
      ? Math.max(0, Math.trunc(Number(budget.iteration_cap)))
      : 0,
  );
  const used = $derived(
    iterationsUsed === null ? null : Math.max(0, Math.trunc(iterationsUsed)),
  );
  const over = $derived(used !== null && cap > 0 && used > cap);
  const open = $derived(budget.holdout !== "closed");
  const progressMax = $derived(cap === 0 ? 1 : Math.max(cap, used ?? 0));
  const progressValue = $derived(cap === 0 || used === null ? 0 : used);
</script>

<section class="card" data-testid="programme-budget">
  <div class="row">
    <h3>Budget and holdout</h3>
    <span class="spacer"></span>
    <span class="muted small">Holdout</span>
    <span class="badge" class:warn={open} data-testid="programme-holdout">
      {budget.holdout}
    </span>
  </div>

  <dl class="counters">
    <div>
      <dt>Parallel cells</dt>
      <dd class="mono">{formatInteger(budget.max_parallel_cells)}</dd>
    </div>
    <div>
      <dt>Iteration cap</dt>
      <dd class="mono" data-testid="programme-iteration-cap">
        {formatInteger(cap)}
      </dd>
    </div>
    <div>
      <dt>Iterations used</dt>
      <dd class="mono" class:warn={over} data-testid="programme-iteration-count">
        {used === null ? "unavailable" : formatInteger(used)} / {formatInteger(cap)}
      </dd>
    </div>
  </dl>

  {#if over}
    <p class="notice error" role="alert" data-testid="programme-over-cap">
      The programme has used {formatInteger(used)} iterations against a cap of
      {formatInteger(cap)}. The budget is overrun; no further iteration is
      within the pre-registered protocol.
    </p>
  {/if}

  <div class="progress-block">
    <progress
      data-testid="programme-iteration-progress"
      aria-label="Iterations used against the declared cap"
      max={progressMax}
      value={progressValue}
    >
      {used === null ? "unavailable" : used} of {cap}
    </progress>
    <p class="muted xs">
      {#if used === null}
        The server did not publish an iteration count. The client does not infer
        one from the capped linked-run list.
      {:else}
        {formatInteger(used)} of {formatInteger(cap)} iterations used. The count
        comes from the server-published `iterations_used` field, never from the
        capped linked-run list.
      {/if}
    </p>
  </div>

  <div class="notice" class:warn={open} class:lock={!open}>
    {#if open}
      <strong>The one-shot holdout is open.</strong>
      Opening it consumes the final validation sample; that is a research risk,
      not a success state. Do not read this badge as a pass.
    {:else}
      <strong>The one-shot holdout remains closed.</strong>
      It is spent only by an approved final validation; until then it stays a
      reserved sample.
    {/if}
  </div>
</section>

<style>
  .counters {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(9rem, 1fr));
    gap: var(--space-3);
    margin: 0;
  }

  .counters div {
    display: grid;
    gap: var(--space-1);
    padding: var(--space-2);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    background: var(--surface-sunken);
  }

  dt {
    color: var(--muted);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  dd {
    margin: 0;
    font-size: var(--text-lg);
    font-weight: 650;
  }

  .progress-block {
    display: grid;
    gap: var(--space-2);
  }

  progress {
    width: 100%;
    height: 0.75rem;
    accent-color: var(--accent-2);
  }
</style>
