<script lang="ts">
  /**
   * One headline number with its label.
   *
   * A tile shows a published value; it never computes one. When it carries an
   * action it is a button, so the keyboard reaches it like the pointer does.
   */
  let {
    label,
    value,
    hint,
    tone = "neutral",
    onclick,
  }: {
    label: string;
    value: string;
    hint?: string;
    tone?: "neutral" | "ok" | "warn" | "error" | "info" | "positive" | "negative" | "caution" | "cost" | "evaluation";
    onclick?: () => void;
  } = $props();
</script>

{#if onclick}
  <button type="button" class="stat {tone}" title={hint} aria-label={`${label}: ${value}${hint ? ` — ${hint}` : ""}`} {onclick}>
    <span class="stat-value">{value}</span>
    <span class="stat-label">{label}</span>
    {#if hint}<span class="stat-hint">{hint}</span>{/if}
  </button>
{:else}
  <button type="button" class="stat {tone}" title={hint} aria-label={`${label}: ${value}${hint ? ` — ${hint}` : ""}`}>
    <span class="stat-value">{value}</span>
    <span class="stat-label">{label}</span>
    {#if hint}<span class="stat-hint">{hint}</span>{/if}
  </button>
{/if}

<style>
  .stat {
    display: grid;
    gap: var(--space-1);
    text-align: left;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-3);
    padding: var(--space-4);
    width: 100%;
  }

  button.stat:hover { border-color: var(--accent-2); }

  .stat-value {
    font-size: var(--text-2xl);
    font-weight: 650;
    font-family: var(--mono);
    font-variant-numeric: tabular-nums;
    color: var(--text);
  }

  .stat.ok .stat-value, .stat.positive .stat-value { color: var(--positive); }
  .stat.warn .stat-value, .stat.caution .stat-value { color: var(--caution); }
  .stat.error .stat-value, .stat.negative .stat-value { color: var(--negative); }
  .stat.info .stat-value { color: var(--info); }
  .stat.cost .stat-value { color: var(--cost); }
  .stat.evaluation .stat-value { color: var(--evaluation); }

  .stat-label { color: var(--muted); font-size: var(--text-sm); }
  .stat-hint { color: var(--text-faint); font-size: var(--text-xs); }
</style>
