<script lang="ts">
  /**
   * The submit step of the pre-registration workflow.
   *
   * The action is gated only by the server-owned `allowed_actions`; the
   * screen states what the manifest holds so the reader can check the exact
   * run before submitting it. No id, digest, or status is computed here.
   */
  import ActionButton from "./ActionButton.svelte";
  import CopyableId from "./CopyableId.svelte";
  import EmptyState from "./EmptyState.svelte";
  import StatusBadge from "./StatusBadge.svelte";
  import { shortId } from "./runs";
  import type { ImprovementRunDetail } from "./research";
  import { research, submit } from "./research.svelte";

  let {
    detail,
    onNew,
    onStep,
  }: {
    detail: ImprovementRunDetail | null;
    onNew: () => void;
    onStep: (id: string) => void;
  } = $props();

  const view = $derived(research());

  async function submitNow(): Promise<void> {
    if (detail !== null) {
      await submit(detail.improvement_id);
    }
  }
</script>

{#if detail === null}
  <EmptyState
    title="No pre-registration is selected"
    description="Create a pre-registration in the Pre-register step, run its preflight, and then submit the coupled pipeline run here."
  >
    {#snippet action()}
      <button type="button" onclick={() => onStep("pre-register")}>Go to pre-register</button>
    {/snippet}
  </EmptyState>
{:else}
  <div class="submit-step">
    <div class="row">
      <div>
        <div class="row tight">
          <h3>{detail.improvement_id}</h3>
          <StatusBadge status={detail.state} />
        </div>
        <p class="muted">{detail.manifest.hypothesis}</p>
      </div>
      <span class="spacer"></span>
      <ActionButton
        record={detail}
        action="submit"
        label={view.submitting ? "Submitting…" : "Submit pipeline run"}
        testId="research-submit-action"
        onAction={() => void submitNow()}
        disabled={view.submitting}
        reason="The server does not allow a submit for this record."
      />
    </div>

    <dl class="facts">
      <div><dt>Tier</dt><dd>{detail.manifest.tier}</dd></div>
      <div><dt>Partition</dt><dd>{detail.manifest.partition}</dd></div>
      <div><dt>Holdout access</dt><dd>{detail.manifest.holdout_access}</dd></div>
      <div><dt>Config</dt><dd class="mono">{detail.manifest.config_id}</dd></div>
      <div><dt>Data version</dt><dd class="mono">{shortId(detail.manifest.data_version)}</dd></div>
      <div><dt>Code commit</dt><dd class="mono">{detail.manifest.code_commit}</dd></div>
      <div><dt>Criteria id</dt><dd class="mono">{detail.manifest.criteria_id ?? "—"}</dd></div>
      <div><dt>Baseline</dt><dd class="mono">{detail.manifest.baseline ?? "current accepted"}</dd></div>
      <div><dt>Seed</dt><dd class="mono">{detail.manifest.seed}</dd></div>
      <div><dt>Analytics</dt><dd>{detail.manifest.analytics === null ? "—" : detail.manifest.analytics ? "on (true)" : "off (false)"}</dd></div>
      <div>
        <dt>Pipeline run</dt>
        <dd>
          {#if detail.pipeline_run_id}
            <CopyableId value={detail.pipeline_run_id} label="Pipeline run" />
          {:else}
            <span class="muted small">assigned when the run is accepted</span>
          {/if}
        </dd>
      </div>
      <div>
        <dt>Canonical digest</dt>
        <dd>
          {#if detail.canonical_digest}
            <CopyableId value={detail.canonical_digest} label="Canonical digest" />
          {:else}
            <span class="muted small">linked after a succeeded run</span>
          {/if}
        </dd>
      </div>
    </dl>

    {#if detail.state !== "created"}
      <p class="notice" role="status">
        This pre-registration is already {detail.state}. The submit action is
        available only while the server allows it.
      </p>
    {/if}

    <div class="row">
      <button type="button" class="ghost" onclick={onNew}>Start a new pre-registration</button>
      <span class="muted small">
        A submit sends the coupled pipeline run; the canonical digest is linked
        only after the run succeeds.
      </span>
    </div>
  </div>
{/if}

<style>
  .submit-step {
    display: grid;
    gap: var(--space-3);
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(13rem, 1fr));
    gap: var(--space-2);
    margin: 0;
  }

  .facts > div {
    display: grid;
    gap: 2px;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: var(--space-2);
  }

  dt {
    color: var(--muted);
    font-size: var(--text-xs);
  }

  dd {
    margin: 0;
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }
</style>
