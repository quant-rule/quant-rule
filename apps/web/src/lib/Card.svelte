<script lang="ts">
  /**
   * A titled section surface.
   *
   * The card is the one place a screen groups related controls, so a heading
   * and an optional action row sit above the body instead of being repeated by
   * every panel.
   */
  import type { Snippet } from "svelte";

  let {
    title,
    description,
    actions,
    children,
    testId,
  }: {
    title?: string;
    description?: string;
    actions?: Snippet;
    children?: Snippet;
    testId?: string;
  } = $props();
</script>

<section class="card" data-testid={testId}>
  {#if title || actions}
    <header class="section-head">
      {#if title}<h3>{title}</h3>{/if}
      <span class="spacer"></span>
      {#if actions}{@render actions()}{/if}
    </header>
  {/if}
  {#if description}<p class="muted small">{description}</p>{/if}
  {#if children}{@render children()}{/if}
</section>
