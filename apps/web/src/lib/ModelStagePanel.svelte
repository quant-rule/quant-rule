<script lang="ts">
  import type { Snippet } from "svelte";
  import { errorText } from "./api";
  import ModelEventTable from "./ModelEventTable.svelte";
  import OptionForm from "./OptionForm.svelte";
  import type { FormPayload, FormValues } from "./optionForm";
  import RawJson from "./RawJson.svelte";
  import { requireCommand } from "./screens";
  import StagePanel from "./StagePanel.svelte";
  import type { StageDetailRow } from "./stagePanel";
  import { downloadStageArtifact, reportCoverage } from "./stage";
  import { timeframeCode } from "./strategyEvidence";
  import { loadEvents, stages, submit } from "./stages.svelte";
  import type { StageCoverage } from "./types";

  let {
    onOpenRecord,
    onCloseRecord,
  }: {
    onOpenRecord?: (id: string) => void;
    onCloseRecord?: () => void;
  } = $props();

  const view = $derived(stages());
  const detail = $derived(view.detail as StageDetailRow | null);
  const submitSpec = requireCommand("stage.run.model");
  let formValues = $state<FormValues>({});
  let submitting = $state(false);
  let timeframe = $state("");
  let ladder = $state<StageCoverage[]>([]);
  let ladderLoading = $state(false);
  let ladderError = $state<string | null>(null);
  let ladderStage = $state<string | null>(null);

  $effect(() => {
    const current = detail;
    const id = current?.stage_run_id ?? null;
    if (id === ladderStage) {
      return;
    }
    ladderStage = id;
    ladder = [];
    ladderError = null;
    timeframe = "";
    if (current === null || current.artifact === null) {
      ladderLoading = false;
      return;
    }
    const report = current.artifact.files.find((file) => file.name === "report.json");
    if (report === undefined) {
      if (timeframe === "") timeframe = "5m";
      ladderLoading = false;
      return;
    }
    ladderLoading = true;
    void (async () => {
      try {
        const bytes = await downloadStageArtifact(current.stage_run_id, report);
        if (ladderStage !== id) {
          return;
        }
        const coverage = reportCoverage(new TextDecoder().decode(bytes));
        ladder = coverage;
        if (timeframe === "") {
          timeframe =
            coverage[0] === undefined ? "5m" : timeframeCode(coverage[0].timeframe_secs);
        }
      } catch (error) {
        if (ladderStage === id) {
          ladderError = errorText(error);
          if (timeframe === "") timeframe = "5m";
        }
      } finally {
        if (ladderStage === id) {
          ladderLoading = false;
        }
      }
    })();
  });

  async function run(payload: FormPayload, reload: () => Promise<void>): Promise<void> {
    const dataVersion = payload.positionals["data_version"];
    const configId = payload.positionals["config_id"];
    if (
      submitting ||
      typeof dataVersion !== "string" ||
      typeof configId !== "string"
    ) {
      return;
    }
    submitting = true;
    await submit(dataVersion.trim(), configId.trim());
    await reload();
    submitting = false;
  }

  async function readEvents(): Promise<void> {
    const code = timeframe.trim();
    if (code === "") {
      return;
    }
    await loadEvents(code);
  }

  function coverageShare(value: number | null): string {
    return value === null ? "—" : value.toFixed(4);
  }
</script>

<StagePanel
  kind="model"
  testIdPrefix="stage"
  title="Model stage"
  totalBadge
  notice="A diagnostic stage is not evidence, not a baseline, and not a canonical digest. It reproduces the model's published measurements for inspection; it does not enter research memory or authorize a claim."
  backLabel="Back to stages"
  detailTitle="Stage detail"
  artifactHeading="Artifact files"
  loadingMessage="Loading stages…"
  emptyMessage="No stage runs. Submit a model stage above."
  extrasRequireArtifact={false}
  {onOpenRecord}
  {onCloseRecord}
>
  {#snippet submitForm(reload: () => Promise<void>)}
    <div data-testid="stage-submit">
      <OptionForm
        command={submitSpec}
        bind:value={formValues}
        labels={{ data_version: "Data version", config_id: "Config id" }}
        placeholders={{ data_version: "sha256:…", config_id: "cfg_…" }}
        submitLabel={submitting ? "Submitting…" : "Run model stage"}
        disabled={submitting}
        onSubmit={(payload) => void run(payload, reload)}
      />
    </div>
  {/snippet}

  {#snippet tableFrame(loading: boolean, content: Snippet)}
    <div data-testid="stage-table" aria-busy={loading}>{@render content()}</div>
  {/snippet}

  {#snippet detailFrame(content: Snippet)}
    <section class="detail stack" data-testid="stage-detail">{@render content()}</section>
  {/snippet}

  {#snippet cancelFrame(content: Snippet)}
    <span class="action" data-testid="stage-cancel">{@render content()}</span>
  {/snippet}

  {#snippet deleteFrame(content: Snippet)}
    <span class="action" data-testid="stage-delete">{@render content()}</span>
  {/snippet}

  {#snippet fetchFrame(content: Snippet)}
    <div class="row" data-testid="stage-fetch">{@render content()}</div>
  {/snippet}

  {#snippet detailExtras(_detail: StageDetailRow)}
    <h4>Events and coverage</h4>
    <div class="row">
      <label class="stack tight">
        <span class="muted small">Event timeframe</span>
        <input
          bind:value={timeframe}
          list="stage-event-ladder"
          aria-label="Event timeframe"
          data-field="timeframe"
          data-value={JSON.stringify(timeframe)}
          class="mono"
          placeholder="Pick a published timeframe"
        />
      </label>
      <datalist id="stage-event-ladder">
        {#each ladder as row (row.timeframe_secs)}
          <option value={timeframeCode(row.timeframe_secs)}>
            {row.bars ?? "—"} bars of {row.expected_bars ?? "—"} expected
          </option>
        {/each}
      </datalist>
      <button
        data-testid="stage-events"
        onclick={() => void readEvents()}
        disabled={view.eventsLoading || timeframe.trim() === ""}
      >
        {view.eventsLoading ? "Reading…" : "Read events"}
      </button>
    </div>
    {#if ladderLoading}
      <p class="muted small">Reading the published timeframe ladder…</p>
    {:else if ladderError}
      <div class="notice error" role="alert">{ladderError}</div>
    {:else if ladder.length > 0}
      <div class="row tight" aria-label="Published timeframe ladder">
        <span class="muted small">Published ladder:</span>
        {#each ladder as row (row.timeframe_secs)}
          <button
            type="button"
            class="link"
            onclick={() => (timeframe = timeframeCode(row.timeframe_secs))}
          >
            {timeframeCode(row.timeframe_secs)}
          </button>
        {/each}
      </div>
    {:else}
      <p class="muted small">
        The stage artifact publishes no report ladder; type a ladder code such as 5m.
      </p>
    {/if}
    {#if view.eventsError}
      <div class="notice error" role="alert">{view.eventsError}</div>
    {/if}
    {#if view.events}
      <p class="muted small">
        {view.events.events.length} event(s) at {view.events.timeframe}.
      </p>
      <ModelEventTable events={view.events} />
      <h4>Coverage</h4>
      <table>
        <thead>
          <tr><th>Timeframe (s)</th><th>Bars</th><th>Expected</th><th>Coverage</th></tr>
        </thead>
        <tbody>
          {#each view.events.coverage as row, index (row.timeframe_secs)}
            <tr>
              <td class="mono" data-field={`coverage.${index}.timeframe_secs`} data-value={JSON.stringify(row.timeframe_secs)}>
                {row.timeframe_secs}
              </td>
              <td data-field={`coverage.${index}.bars`} data-value={JSON.stringify(row.bars)}>
                {row.bars ?? "—"}
              </td>
              <td data-field={`coverage.${index}.expected_bars`} data-value={JSON.stringify(row.expected_bars)}>
                {row.expected_bars ?? "—"}
              </td>
              <td data-field={`coverage.${index}.coverage_share`} data-value={JSON.stringify(row.coverage_share)}>
                {coverageShare(row.coverage_share)}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      <RawJson value={view.events} label="Raw event view" testId="stage-events-raw" />
    {/if}
  {/snippet}
</StagePanel>

<style>
  .link {
    background: transparent;
    border: none;
    padding: 0;
    color: var(--accent);
    font-family: var(--mono);
    cursor: pointer;
  }
</style>
