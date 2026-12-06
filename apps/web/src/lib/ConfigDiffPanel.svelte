<script lang="ts">
  /**
   * Pick two catalog configs and show the changed leaf paths.
   *
   * The panel owns the two reads and the comparison state; the parent owns the
   * catalog rows and remounts this panel when the profile scope changes.
   */
  import { call, errorText } from "./api";
  import ConfigDiff from "./ConfigDiff.svelte";
  import type { ConfigDetail, ConfigSummary } from "./types";

  let { items }: { items: readonly ConfigSummary[] } = $props();

  let leftId = $state("");
  let rightId = $state("");
  let left = $state<ConfigDetail | null>(null);
  let right = $state<ConfigDetail | null>(null);
  let loading = $state(false);
  let error = $state<string | null>(null);
  let generation = 0;

  $effect(() => {
    const rows = items;
    if (rows.length === 0) {
      return;
    }
    if (leftId === "" || !rows.some((item) => item.config_id === leftId)) {
      leftId = rows[0]!.config_id;
      left = null;
      right = null;
      error = null;
    }
    if (
      rightId === "" ||
      rightId === leftId ||
      !rows.some((item) => item.config_id === rightId)
    ) {
      rightId = rows.find((item) => item.config_id !== leftId)?.config_id ?? "";
      left = null;
      right = null;
      error = null;
    }
  });

  function fetchConfig(configId: string): Promise<ConfigDetail> {
    return call<ConfigDetail>(`/catalog/configs/${encodeURIComponent(configId)}`);
  }

  async function compare(): Promise<void> {
    if (leftId === "" || rightId === "" || leftId === rightId) {
      error = "Pick two different configs.";
      left = null;
      right = null;
      return;
    }
    const at = ++generation;
    loading = true;
    error = null;
    try {
      const [leftDetail, rightDetail] = await Promise.all([
        fetchConfig(leftId),
        fetchConfig(rightId),
      ]);
      if (at !== generation) {
        return;
      }
      left = leftDetail;
      right = rightDetail;
    } catch (failure) {
      if (at !== generation) {
        return;
      }
      left = null;
      right = null;
      error = errorText(failure);
    } finally {
      if (at === generation) {
        loading = false;
      }
    }
  }
</script>

<section class="card config-diff-panel" data-testid="config-diff-panel">
  <div class="row">
    <h3>Compare configs</h3>
    <span class="muted small">
      Changed field paths between the six published sections.
    </span>
  </div>
  <div class="row">
    <label>
      <span class="muted small">Left config</span>
      <select
        value={leftId}
        aria-label="Left config"
        data-field="diff_left"
        data-value={JSON.stringify(leftId)}
        onchange={(event) => {
          leftId = event.currentTarget.value;
          left = null;
          right = null;
          error = null;
        }}
      >
        {#each items as item (item.config_id)}
          <option value={item.config_id}>{item.name} · {item.config_id}</option>
        {/each}
      </select>
    </label>
    <label>
      <span class="muted small">Right config</span>
      <select
        value={rightId}
        aria-label="Right config"
        data-field="diff_right"
        data-value={JSON.stringify(rightId)}
        onchange={(event) => {
          rightId = event.currentTarget.value;
          left = null;
          right = null;
          error = null;
        }}
      >
        {#each items as item (item.config_id)}
          <option value={item.config_id}>{item.name} · {item.config_id}</option>
        {/each}
      </select>
    </label>
    <button
      type="button"
      disabled={loading || leftId === "" || rightId === "" || leftId === rightId}
      onclick={() => void compare()}
    >
      {loading ? "Comparing…" : "Compare"}
    </button>
  </div>
  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {/if}
  {#if left && right}
    <ConfigDiff {left} {right} />
  {/if}
</section>

<style>
  .config-diff-panel {
    gap: var(--space-3);
  }

  select {
    max-width: 32rem;
  }
</style>
