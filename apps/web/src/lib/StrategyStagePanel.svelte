<script lang="ts">
  import { VIEWS } from "./generated/contract";
  import OptionForm from "./OptionForm.svelte";
  import type { FormPayload, FormValues } from "./optionForm";
  import RawJson from "./RawJson.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { requireCommand } from "./screens";
  import StagePanel from "./StagePanel.svelte";
  import type { StageDetailRow } from "./stagePanel";
  import StrategyDecisionExplanation from "./StrategyDecisionExplanation.svelte";
  import { evidenceSummary, structuredSummary } from "./strategyEvidence";
  import { explain, stages, submitStrategy } from "./stages.svelte";
  import type { StageDecision } from "./types";

  let {
    onOpenRecord,
    onCloseRecord,
  }: {
    onOpenRecord?: (id: string) => void;
    onCloseRecord?: () => void;
  } = $props();

  const view = $derived(stages());
  const detail = $derived(view.detail as StageDetailRow | null);
  const submitSpec = requireCommand("stage.run.strategy");
  let formValues = $state<FormValues>({});
  let submitting = $state(false);
  let bar = $state(0);

  const decisionLabels: Labels = {
    schema: "Schema",
    timeframe_secs: "Timeframe (s)",
    bar_index: "Bar",
    open_time: "Open (UTC)",
    evidence: "Evidence",
    available_bar_index: "Available bar",
    position_before: "Before",
    position_after: "After",
    decision: "Decision",
    side: "Side",
    reason: "Reason",
    intent: "Intent",
    atr14: "ATR 14",
  };

  const decisionFormatters: Formatters = {
    open_time: (value) => openTime(value as number | undefined),
    evidence: (value) => evidenceSummary(value),
    intent: (value) => structuredSummary(value),
  };

  async function run(payload: FormPayload, reload: () => Promise<void>): Promise<void> {
    const modelArtifact = payload.positionals["model_artifact_id"];
    const configId = payload.positionals["config_id"];
    if (
      submitting ||
      typeof modelArtifact !== "string" ||
      typeof configId !== "string"
    ) {
      return;
    }
    submitting = true;
    await submitStrategy(modelArtifact.trim(), configId.trim());
    await reload();
    submitting = false;
  }

  async function explainBar(): Promise<void> {
    if (detail === null) {
      return;
    }
    await explain(detail.stage_run_id, bar);
  }

  function openTime(value: number | undefined): string {
    if (value === undefined || !Number.isFinite(value)) {
      return "—";
    }
    return new Date(value * 1_000).toISOString().replace("T", " ").replace(".000Z", "Z");
  }
</script>

<StagePanel
  kind="strategy"
  testIdPrefix="strategy"
  title="Strategy stage"
  notice="A diagnostic stage is not evidence, not a baseline, and not a canonical digest. This stage consumes a frozen model artifact and publishes diagnostic decisions for inspection; it does not enter research memory or authorize a claim."
  note="The standalone strategy simulates its own position. It never reads execution feedback, fills, cash, P&L, exposure, or drawdown. No P&L is published here."
  backLabel="Back to strategies"
  detailTitle="Strategy detail"
  detailIntro="No P&L and no execution feedback."
  artifactHeading="Decision bundle"
  loadingMessage="Loading strategy stages…"
  emptyMessage="No strategy stages. Submit one above."
  {onOpenRecord}
  {onCloseRecord}
>
  {#snippet submitForm(reload: () => Promise<void>)}
    <div data-testid="strategy-submit">
      <OptionForm
        command={submitSpec}
        bind:value={formValues}
        labels={{ model_artifact_id: "Model artifact id", config_id: "Config id" }}
        placeholders={{ model_artifact_id: "sha256:…", config_id: "cfg_…" }}
        submitLabel={submitting ? "Submitting…" : "Run strategy stage"}
        disabled={submitting}
        onSubmit={(payload) => void run(payload, reload)}
      />
    </div>
  {/snippet}

  {#snippet detailExtras(detail: StageDetailRow)}
    {#if detail.kind === "strategy"}
      <h4>Published decisions</h4>
      {#if view.decisionsLoading}
        <div class="notice">Reading decisions…</div>
      {:else if view.decisionsError}
        <div class="notice error" role="alert">{view.decisionsError}</div>
      {:else if view.decisions.length === 0}
        <div class="notice">No decision records.</div>
      {:else}
        <div data-testid="strategy-decisions">
          <RecordTable
            view={VIEWS.StageDecision}
            rows={view.decisions}
            labels={decisionLabels}
            formatters={decisionFormatters}
            rowKey={(row) => String((row as StageDecision).bar_index)}
            visibleColumns={[
              "timeframe_secs",
              "bar_index",
              "open_time",
              "available_bar_index",
              "position_before",
              "position_after",
              "decision",
              "side",
              "reason",
              "atr14",
              "evidence",
              "intent",
            ]}
          />
        </div>
      {/if}

      <h4>Explain one bar</h4>
      <div class="row">
        <input
          bind:value={bar}
          type="number"
          min="0"
          aria-label="Decision bar"
          data-field="bar"
          data-value={JSON.stringify(bar)}
          class="mono"
        />
        <button data-testid="strategy-explain" onclick={() => void explainBar()} disabled={view.explainLoading}>
          {view.explainLoading ? "Reading…" : "Explain bar"}
        </button>
      </div>
      {#if view.explainError}
        <div class="notice error" role="alert">{view.explainError}</div>
      {/if}
      {#if view.explain}
        <StrategyDecisionExplanation decision={view.explain} />
        <RawJson value={view.explain} label="Raw decision record" testId="strategy-explain-raw" />
      {/if}
    {/if}
  {/snippet}
</StagePanel>
