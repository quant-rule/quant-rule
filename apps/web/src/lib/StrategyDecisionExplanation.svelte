<script lang="ts">
  /**
   * One published strategy decision in a trader-readable sentence.
   *
   * Every word is derived from a published field: the decision, the side, the
   * positions, the reason, ATR 14, the bar availability, and the evidence
   * values. The component formats and joins those values; it never evaluates a
   * condition or infers a missing reason.
   */
  import { formatDecimal, formatEpochSeconds, formatInteger } from "./format";
  import StrategyEvidence from "./StrategyEvidence.svelte";
  import { structuredSummary, timeframeCode } from "./strategyEvidence";
  import type { StageDecision } from "./types";

  let { decision }: { decision: StageDecision } = $props();

  const bar = $derived(formatInteger(decision.bar_index));
  const barValue = $derived(
    JSON.stringify(decision.bar_index === undefined ? null : decision.bar_index),
  );
  const when = $derived(
    Number.isFinite(decision.open_time) ? formatEpochSeconds(decision.open_time) : null,
  );
  const verb = $derived(decisionVerb(decision));
  const reason = $derived(decision.reason ?? null);
  const reasonValue = $derived(JSON.stringify(reason));
  const atrMissing = $derived(decision.atr14 === null || decision.atr14 === undefined);
  const atr = $derived(atrMissing ? "—" : formatDecimal(decision.atr14));
  const atrValue = $derived(JSON.stringify(decision.atr14 ?? null));
  const available = $derived(
    Number.isFinite(decision.available_bar_index)
      ? formatInteger(decision.available_bar_index)
      : null,
  );
  const availableValue = $derived(
    JSON.stringify(decision.available_bar_index === undefined ? null : decision.available_bar_index),
  );
  const intent = $derived(structuredSummary(decision.intent));
  const intentValue = $derived(JSON.stringify(decision.intent === undefined ? null : decision.intent));

  function decisionVerb(item: StageDecision): string {
    switch (item.decision) {
      case "enter":
      case "enter_bracket":
        return "entered";
      case "exit":
        return "exited";
      case "hold":
        return item.position_after === "flat" ? "held flat" : `held ${item.position_after}`;
      default:
        return item.decision;
    }
  }
</script>

<section class="stack tight" data-testid="strategy-explanation">
  <p class="sentence" data-testid="strategy-explain-sentence">
    At bar <span class="mono" data-field="bar_index" data-value={barValue}>{bar}</span>
    {#if when !== null}
      (<span class="mono" data-field="open_time" data-value={JSON.stringify(decision.open_time)}>{when}</span>),
    {:else}
      (<span class="mono" data-field="open_time" data-value="null">time not published</span>),
    {/if}
    the strategy <span class="decision" data-field="decision" data-value={JSON.stringify(decision.decision)}>{verb}</span>{#if decision.side !== null && decision.decision !== "hold"}<span data-field="side" data-value={JSON.stringify(decision.side)}> {decision.side}</span>{/if}{#if decision.decision === "enter_bracket"} on a bracket order{/if},
    moving from <span class="mono" data-field="position_before" data-value={JSON.stringify(decision.position_before)}>{decision.position_before}</span>
    to <span class="mono" data-field="position_after" data-value={JSON.stringify(decision.position_after)}>{decision.position_after}</span>.
    {#if reason === null}
      No reason was <span class="mono" data-field="reason" data-value={reasonValue}>published</span>.
    {:else}
      The published reason was <span class="mono" data-field="reason" data-value={reasonValue}>{reason}</span>.
    {/if}
    {#if atrMissing}
      No ATR 14 value was <span class="mono" data-field="atr14" data-value={atrValue}>published</span>.
    {:else}
      ATR 14 was <span class="mono" data-field="atr14" data-value={atrValue}>{atr}</span>.
    {/if}
    {#if available !== null}
      The decision was available at bar
      <span class="mono" data-field="available_bar_index" data-value={availableValue}>{available}</span>
      on the
      <span class="mono" data-field="timeframe_secs" data-value={JSON.stringify(decision.timeframe_secs)}>{timeframeCode(decision.timeframe_secs)}</span>
      timeframe.
    {:else}
      The availability bar was
      <span class="mono" data-field="available_bar_index" data-value={availableValue}>not published</span>;
      the timeframe is
      <span class="mono" data-field="timeframe_secs" data-value={JSON.stringify(decision.timeframe_secs)}>{timeframeCode(decision.timeframe_secs)}</span>.
    {/if}
  </p>

  <div class="facts">
    {#if decision.side === null}
      <p class="muted xs">
        Side:
        <span data-field="side" data-value="null">not published</span>
      </p>
    {/if}
    <p class="muted small">
      Intent:
      <span data-field="intent" data-value={intentValue}>{intent}</span>
    </p>
    <p class="muted xs">
      Record schema:
      <span class="mono" data-field="schema" data-value={JSON.stringify(decision.schema ?? null)}>{decision.schema}</span>
    </p>
  </div>

  <div class="stack tight">
    <h5>Published evidence</h5>
    <StrategyEvidence value={decision.evidence} />
  </div>
</section>

<style>
  .sentence {
    line-height: 1.7;
  }

  .decision {
    font-weight: 650;
    color: var(--accent);
  }

  .facts {
    display: grid;
    gap: var(--space-1);
    border-left: 2px solid var(--line);
    padding-left: var(--space-3);
  }

  h5 {
    margin: 0;
    font-size: var(--text-xs);
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }
</style>
