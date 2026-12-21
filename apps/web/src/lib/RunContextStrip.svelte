<script lang="ts">
  /**
   * Shared research context for one run.
   *
   * The strip is presentation only: every value is built from published
   * responses by `buildRunContext`, and absent fields stay explicitly
   * "not published" instead of being inferred.
   */
  import { NOT_PUBLISHED, type RunContextView } from "./dashboard";
  import { shortId } from "./runs";

  let {
    context,
    title = "Research context",
    loading = false,
    error = null,
    onRetry,
  }: {
    context: RunContextView;
    title?: string;
    loading?: boolean;
    error?: string | null;
    onRetry?: () => void;
  } = $props();

  function missing(value: string): boolean {
    return value === NOT_PUBLISHED || value === "—";
  }
</script>

<section class="context card" aria-labelledby="run-context-title" data-testid="run-context">
  <div class="row">
    <h3 id="run-context-title">{title}</h3>
    <span class="badge">published context</span>
    {#if loading}<span class="badge neutral" role="status" data-testid="run-context-loading">loading context…</span>{/if}
    {#if error}
      <span class="muted small" role="status" data-testid="run-context-error">
        Optional context unavailable: {error}
      </span>
      {#if onRetry}
        <button type="button" data-testid="run-context-retry" onclick={onRetry}>Retry context</button>
      {/if}
    {/if}
  </div>

  <dl class="context-grid">
    <div class="context-field">
      <dt>Result</dt>
      <dd class="mono" title={context.resultId} data-testid="run-context-result">{shortId(context.resultId)}</dd>
    </div>
    <div class="context-field">
      <dt>Status</dt>
      <dd>{context.status}</dd>
    </div>
    <div class="context-field">
      <dt>Evaluation period</dt>
      <dd class="mono" class:missing={missing(context.period)}>{context.period}</dd>
    </div>
    <div class="context-field">
      <dt>Dataset</dt>
      <dd class="mono" class:missing={missing(context.dataset)} title={context.dataset}>{shortId(context.dataset)}</dd>
    </div>
    <div class="context-field">
      <dt>Configuration</dt>
      <dd title={context.config}>
        <span class="mono" class:missing={missing(context.config)}>{shortId(context.config)}</span>
        {#if context.configName}<span class="muted small"> · {context.configName}</span>{/if}
      </dd>
    </div>
    <div class="context-field">
      <dt>Instrument</dt>
      <dd class:missing={missing(context.instrument)}>{context.instrument}</dd>
    </div>
    <div class="context-field">
      <dt>Timeframe</dt>
      <dd class="mono" class:missing={missing(context.timeframe)}>{context.timeframe}</dd>
    </div>
    <div class="context-field">
      <dt>Model</dt>
      <dd class="mono" class:missing={missing(context.model)} title={context.model}>{context.model}</dd>
    </div>
    <div class="context-field">
      <dt>Strategy</dt>
      <dd class:missing={missing(context.strategy)}>{context.strategy}</dd>
    </div>
    <div class="context-field">
      <dt>Portfolio</dt>
      <dd class:missing={missing(context.portfolio)}>{context.portfolio}</dd>
    </div>
    <div class="context-field">
      <dt>Sample</dt>
      <dd class="mono" class:missing={missing(context.sample)}>{context.sample}</dd>
    </div>
    <div class="context-field assumptions-field">
      <dt>Assumptions</dt>
      <dd>
        {#if context.assumptions.length > 0}
          <details>
            <summary class="mono">{context.assumptionSummary}</summary>
            <dl class="assumption-list">
              {#each context.assumptions as entry (entry.label)}
                <div>
                  <dt>{entry.label}</dt>
                  <dd class="mono" class:missing={missing(entry.value)}>{entry.value}</dd>
                </div>
              {/each}
            </dl>
          </details>
        {:else}
          <span class:missing={missing(context.assumptionSummary)}>{context.assumptionSummary}</span>
        {/if}
      </dd>
    </div>
  </dl>
</section>

<style>
  .context {
    gap: var(--space-2);
    padding: var(--space-3);
  }

  .context h3 {
    font-size: var(--text-sm);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }

  .context-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr));
    gap: var(--space-2) var(--space-4);
    margin: 0;
  }

  .context-field {
    display: grid;
    gap: 0.1rem;
    min-width: 0;
  }

  .context-field dt {
    color: var(--muted);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .context-field dd {
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
  }

  .assumptions-field {
    grid-column: span 2;
  }

  .missing {
    color: var(--text-faint);
  }

  summary {
    cursor: pointer;
  }

  .assumption-list {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 12rem), 1fr));
    gap: var(--space-1) var(--space-3);
    margin: var(--space-2) 0 0;
  }

  .assumption-list dt {
    color: var(--muted);
    font-size: var(--text-xs);
  }

  @media (max-width: 760px) {
    .assumptions-field {
      grid-column: 1 / -1;
    }
  }
</style>
