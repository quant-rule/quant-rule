<script lang="ts">
  // The run stage timeline. It renders the server's stage states and elapsed
  // control-plane values; it never estimates a percentage or a remaining time.
  // The `data-field` paths match the generated `RunDetail.stages` view so the
  // timeline is also the record's stage table.

  import { elapsed } from "./runs";
  import type { RunState, StageProgress } from "./types";

  let {
    status,
    stages,
  }: { status: RunState; stages: readonly StageProgress[] } = $props();
</script>

<section
  class="timeline"
  data-testid="run-timeline"
  data-field="stages"
  data-value={JSON.stringify(stages)}
  aria-label="Run stage timeline"
>
  <div class="head">
    <h3>Stage timeline</h3>
    <span class="badge" data-testid="run-timeline-status">{status}</span>
  </div>
  {#if stages.length === 0}
    <p class="muted">No stage progress is recorded yet.</p>
  {:else}
    <ol>
      {#each stages as stage, index (stage.name)}
        <li class:running={stage.state === "running"} class:done={stage.state === "done"} class:failed={stage.state === "failed"}>
          <span class="dot" aria-hidden="true"></span>
          <div class="body">
            <strong
              data-field={`stages[${index}].name`}
              data-value={JSON.stringify(stage.name)}
            >{stage.name}</strong>
            <span
              class="badge"
              data-field={`stages[${index}].state`}
              data-value={JSON.stringify(stage.state)}
            >{stage.state}</span>
            <span
              class="muted mono"
              data-field={`stages[${index}].elapsed_ms`}
              data-value={JSON.stringify(stage.elapsed_ms)}
            >{elapsed(stage.elapsed_ms)}</span>
          </div>
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  .timeline { display: grid; gap: 0.5rem; }
  .head { display: flex; gap: 0.6rem; align-items: center; flex-wrap: wrap; }
  h3 { margin: 0; }
  ol { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.35rem; }
  li { display: grid; grid-template-columns: 1rem minmax(0, 1fr); gap: 0.5rem; align-items: start; }
  .dot { width: 0.65rem; height: 0.65rem; margin-top: 0.35rem; border-radius: 50%; background: var(--line); border: 1px solid var(--muted); }
  li.running .dot { background: var(--accent); border-color: var(--accent); }
  li.done .dot { background: var(--ok-text); border-color: var(--ok); }
  li.failed .dot { background: var(--error-text); border-color: var(--error); }
  .body { display: flex; gap: 0.5rem; align-items: baseline; flex-wrap: wrap; }
</style>
