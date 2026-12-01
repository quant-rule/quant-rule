<script lang="ts">
  import { onMount } from "svelte";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { optionLimit, optionText } from "./commandFilters";
  import { connection } from "./connection.svelte";
  import { VIEWS } from "./generated/contract";
  import OptionsBar from "./OptionsBar.svelte";
  import type { FormValues } from "./optionForm";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";
  import RunDetailView from "./RunDetail.svelte";
  import { recordId } from "./router.svelte";
  import { elapsed, shortId, submitted } from "./runs";
  import { cancel, clearSelection, load, runs, select, setFilters, startPolling } from "./runs.svelte";
  import { requireCommand } from "./screens";
  import type { RunState, RunSummary } from "./types";

  type RunRow = RunSummary & { allowed_actions?: readonly string[] };

  const view = $derived(runs());
  const link = $derived(connection());
  const listSpec = requireCommand("run.list");
  let cancelling = $state<string | null>(null);
  let filters = $state<FormValues>({});

  const tableLabels: Labels = {
    run_id: "Run",
    status: "Status",
    config_id: "Config",
    data_version: "Data",
    submitted_at: "Submitted (UTC)",
    elapsed_ms: "Duration",
    archived_at: "Archived",
    allowed_actions: "Allowed actions",
  };

  const tableFormatters: Formatters = {
    run_id: (value) => shortId(String(value)),
    data_version: (value) => shortId(String(value)),
    submitted_at: (value) => submitted(String(value)),
    elapsed_ms: (value) => elapsed(value as number | null),
  };

  function applyFilters(values: FormValues): void {
    const status = optionText(listSpec, values, "status") as RunState | undefined;
    setFilters({
      ...(status === undefined ? {} : { status }),
      limit: optionLimit(listSpec, values),
    });
  }

  onMount(() => {
    const id = recordId();
    if (id !== null) void select(id);
    return startPolling();
  });

  async function stop(runId: string): Promise<void> {
    cancelling = runId;
    await cancel(runId);
    cancelling = null;
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Backtests</h2>
    <span class="badge">{view.items.length} total</span>
    <button onclick={() => void load()} disabled={view.loading}>Refresh</button>
  </div>

  <OptionsBar
    command={listSpec}
    bind:values={filters}
    busy={view.loading}
    prefix="Run"
    onChange={applyFilters}
  />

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
      <div data-testid="run-table" aria-busy={view.loading}>
        <RecordTable
          view={VIEWS.RunSummary}
          rows={view.items}
          labels={tableLabels}
          formatters={tableFormatters}
          rowKey={(row) => (row as RunRow).run_id}
        >
          {#snippet actions(row)}
            {@const item = row as RunRow}
            <button
              class="link"
              aria-label={`Open ${item.run_id}`}
              onclick={() => void select(item.run_id)}
            >
              Open
            </button>
            {#if actionState(item, "cancel") === "enabled"}
              <span class="action" data-testid="run-cancel">
                <ActionButton
                  record={item}
                  action="cancel"
                  label="Cancel"
                  disabled={cancelling === item.run_id}
                  onAction={() => void stop(item.run_id)}
                />
              </span>
            {/if}
          {/snippet}
        </RecordTable>
      </div>
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .link {
    background: transparent;
    border: none;
    padding: 0;
    color: var(--accent);
    font-family: var(--mono);
    cursor: pointer;
  }

  .action {
    display: inline-flex;
  }
</style>
