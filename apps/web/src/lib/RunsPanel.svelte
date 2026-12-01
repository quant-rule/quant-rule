<script lang="ts">
  import { onMount } from "svelte";
  import { connection } from "./connection.svelte";
  import RunDetailView from "./RunDetail.svelte";
  import { cancel, clearSelection, load, runs, select, setFilters, startPolling } from "./runs.svelte";
  import { recordId } from "./router.svelte";
  import { elapsed, isActive, shortId, submitted } from "./runs";
  import type { RunState } from "./types";

  const view = $derived(runs());
  const link = $derived(connection());
  let cancelling = $state<string | null>(null);
  let status = $state<"" | RunState>("");
  let limit = $state(50);

  const states: RunState[] = ["queued", "running", "succeeded", "failed", "cancelled"];

  function applyFilters(): void {
    setFilters({ ...(status === "" ? {} : { status }), limit });
  }

  onMount(() => {
    const id = recordId();
    if (id !== null) void select(id);
    return startPolling();
  });

  function badge(status: RunState): string {
    switch (status) {
      case "queued":
        return "warn";
      case "running":
        return "ok";
      case "succeeded":
        return "ok";
      case "failed":
        return "error";
      case "cancelled":
        return "";
    }
  }

  async function stop(runId: string): Promise<void> {
    cancelling = runId;
    await cancel(runId);
    cancelling = null;
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Runs</h2>
    <span class="badge">{view.items.length} total</span>
    <button onclick={() => void load()} disabled={view.loading}>Refresh</button>
  </div>

  <div class="row filters">
    <label>
      <span class="muted small">Status</span>
      <select bind:value={status} onchange={applyFilters} aria-label="Run status">
        <option value="">all</option>
        {#each states as state (state)}<option value={state}>{state}</option>{/each}
      </select>
    </label>
    <label>
      <span class="muted small">Limit</span>
      <input
        bind:value={limit}
        type="number"
        min="1"
        max="200"
        onchange={applyFilters}
        aria-label="Run limit"
        class="mono"
        data-field="limit"
        data-value={JSON.stringify(limit)}
      />
    </label>
  </div>

  {#if link.state === "unreachable"}
    <div class="notice error">Disconnected. The run list is not shown.</div>
  {:else if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.selected}
    {#key view.detail?.run_id}
      <RunDetailView
        detail={view.detail}
        loading={view.detailLoading}
        onBack={clearSelection}
        onCancel={(runId) => void stop(runId)}
      />
    {/key}
  {:else if link.state !== "unreachable"}
    {#if view.loading && view.items.length === 0}
      <div class="notice">Loading runs…</div>
    {:else if view.items.length === 0}
      <div class="notice">No runs. Submit one from Configs.</div>
    {:else}
      <table data-testid="run-table" aria-busy={view.loading}>
        <thead>
          <tr>
            <th>Run</th>
            <th>Status</th>
            <th>Config</th>
            <th>Data</th>
            <th>Submitted (UTC)</th>
            <th>Duration</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each view.items as item (item.run_id)}
            <tr>
              <td>
                <button
                  class="link"
                  onclick={() => void select(item.run_id)}
                  aria-label={`Open ${item.run_id}`}
                >
                  {shortId(item.run_id)}
                </button>
              </td>
              <td><span class="badge {badge(item.status)}">{item.status}</span></td>
              <td class="mono">{item.config_id}</td>
              <td class="mono" title={item.data_version}>{shortId(item.data_version)}</td>
              <td class="mono">{submitted(item.submitted_at)}</td>
              <td>{elapsed(item.elapsed_ms)}</td>
              <td>
                {#if isActive(item.status)}
                  <button
                    data-testid="run-cancel"
                    onclick={() => void stop(item.run_id)}
                    disabled={cancelling === item.run_id}
                    aria-label={`Cancel ${item.run_id}`}
                  >
                    Cancel
                  </button>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .filters {
    flex-wrap: wrap;
    gap: 0.6rem;
  }

  .filters label {
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }

  .filters select,
  .filters input {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.3rem 0.5rem;
  }

  .filters input {
    width: 5rem;
  }

  .link {
    background: transparent;
    border: none;
    padding: 0;
    color: var(--accent);
    font-family: var(--mono);
    cursor: pointer;
  }
</style>
