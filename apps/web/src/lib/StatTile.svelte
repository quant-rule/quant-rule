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
    tone?: "neutral" | "ok" | "warn" | "error" | "info";
    onclick?: () => void;
  } = $props();
</script>

{#if onclick}
  <button type="button" class="stat {tone}" {onclick}>
    <span class="stat-value">{value}</span>
    <span class="stat-label">{label}</span>
    {#if hint}<span class="stat-hint">{hint}</span>{/if}
  </button>
{:else}
  <div class="stat {tone}">
    <span class="stat-value">{value}</span>
    <span class="stat-label">{label}</span>
    {#if hint}<span class="stat-hint">{hint}</span>{/if}
  </div>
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

  .stat.ok .stat-value { color: var(--ok-text); }
  .stat.warn .stat-value { color: var(--warn); }
  .stat.error .stat-value { color: var(--error-text); }
  .stat.info .stat-value { color: var(--accent-2); }

  .stat-label { color: var(--muted); font-size: var(--text-sm); }
  .stat-hint { color: var(--text-faint); font-size: var(--text-xs); }
</style>
