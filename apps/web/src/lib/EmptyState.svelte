<script lang="ts">
  /**
   * The empty state for a screen, a table, or a panel.
   *
   * An empty state names what is missing and, when the client can act, offers
   * the action that fills it.
   */
  import type { Snippet } from "svelte";

  let {
    title,
    description,
    action,
  }: { title: string; description?: string; action?: Snippet } = $props();
</script>

<div class="empty">
  <p class="empty-title">{title}</p>
  {#if description}<p class="small">{description}</p>{/if}
  {#if action}{@render action()}{/if}
</div>

<style>
  .empty-title {
    color: var(--text);
    font-weight: 600;
  }
</style>
