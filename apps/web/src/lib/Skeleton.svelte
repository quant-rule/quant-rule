<script lang="ts">
  /**
   * A loading placeholder.
   *
   * A skeleton says that a read is in flight without pretending to know how
   * long it will take; the screen announces the same state to assistive
   * technology through its own status text.
   */
  let { rows = 3, height = "1rem" }: { rows?: number; height?: string } = $props();

  const items = $derived(Array.from({ length: rows }, (_, index) => index));
</script>

<div class="stack tight" aria-hidden="true">
  {#each items as item (item)}
    <div class="skeleton" style={`height: ${height}`}></div>
  {/each}
</div>
