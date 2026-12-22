<script lang="ts">
  /**
   * The run-record summary: record detail, model selection, and provenance.
   */
  import { VIEWS } from "./generated/contract";
  import RecordDetail from "./RecordDetail.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { bytes, elapsed, shortId } from "./runs";
  import type { RunDetail } from "./types";

  let { detail }: { detail: RunDetail } = $props();

  const detailLabels: Labels = {
    run_id: "Run",
    status: "Status",
    owner: "Owner",
    stages: "Stages",
    name: "Stage",
    state: "State",
    elapsed_ms: "Elapsed",
    model_artifact_id: "Frozen model artifact",
    model_selection: "Model selection",
    "model_selection.selection_digest": "Selection digest",
    "model_selection.models": "Models",
    "model_selection.model_id": "Model",
    "model_selection.model_version": "Model version",
    "model_selection.model_artifact_id": "Artifact",
    "model_selection.baseline_ref": "Baseline",
    provenance: "Provenance",
    "provenance.data_version": "Data version",
    "provenance.config_hash": "Config hash",
    "provenance.model_version": "Model identity",
    "provenance.image_digest": "Image digest",
    artifacts: "Artifacts",
    bytes: "Size",
    sha256: "SHA-256",
    digest: "Canonical digest",
    error: "Error",
    allowed_actions: "Allowed actions",
  };

  const detailFormatters: Formatters = {
    run_id: (value) => shortId(String(value)),
    "provenance.data_version": (value) => shortId(String(value)),
    "provenance.config_hash": (value) =>
      value === null || value === undefined ? "unavailable" : shortId(String(value)),
    model_artifact_id: (value) =>
      value === null || value === undefined ? "none" : shortId(String(value)),
    "model_selection.selection_digest": (value) => shortId(String(value)),
    "model_selection.model_artifact_id": (value) => shortId(String(value)),
    elapsed_ms: (value) => elapsed(value as number | null),
    bytes: (value) => bytes(Number(value)),
    sha256: (value) => shortId(String(value)),
    digest: (value) => (value === null || value === undefined ? "none" : String(value)),
    error: (value) => (value === null || value === undefined ? "none" : String(value)),
  };

  // The run facts stay visible; the stage table, provenance, artifact table,
  // and canonical digest each have their own focused block in this view.
  const RECORD_HIDDEN = [
    "allowed_actions",
    "status",
    "stages",
    "provenance",
    "model_selection",
    "artifacts",
    "digest",
  ] as const;

  // A null error or a null model artifact adds no fact to the primary view, so
  // the summary does not grow a "none" row for a run that has neither.
  const recordHidden = $derived([
    ...RECORD_HIDDEN,
    ...(detail?.error === null || detail?.error === undefined ? ["error"] : []),
    ...(detail?.model_artifact_id === null || detail?.model_artifact_id === undefined
      ? ["model_artifact_id"]
      : []),
  ]);
</script>

<div class="summary">
  <section class="card">
    <h3>Run record</h3>
    <RecordDetail
      view={VIEWS.RunDetail}
      value={detail}
      labels={detailLabels}
      formatters={detailFormatters}
      hidden={recordHidden}
      density="compact"
    />
    {#if detail.model_artifact_id != null}
      <div class="row">
        <span class="badge warn">diagnostic input</span>
        <span class="muted small">
          This run consumed the frozen model input; its report is diagnostic,
          not a strategy claim.
        </span>
      </div>
    {/if}
  </section>

  {#if detail.model_selection}
    <section
      class="card"
      data-field="model_selection"
      data-value={JSON.stringify(detail.model_selection)}
    >
      <h3>Model selection</h3>
      <p class="muted small">
        Selection digest:
        <span class="mono">{shortId(detail.model_selection.selection_digest)}</span>
      </p>
      <dl class="facts">
        {#each detail.model_selection.models as entry}
          <div class="fact">
            <dt>{entry.model_id}</dt>
            <dd
              class="mono"
              title={entry.model_artifact_id}
              data-field={`model_selection.${entry.model_id}`}
            >
              {shortId(entry.model_artifact_id)}
              <span class="muted small">
                {entry.baseline_ref ?? "no baseline"}
              </span>
            </dd>
          </div>
        {/each}
      </dl>
    </section>
  {/if}

  <section
    class="card"
    data-field="provenance"
    data-value={JSON.stringify(detail.provenance)}
  >
    <h3>Provenance</h3>
    <dl class="facts">
      <div class="fact">
        <dt>Data version</dt>
        <dd
          class="mono"
          title={detail.provenance.data_version}
          data-field="provenance.data_version"
          data-value={JSON.stringify(detail.provenance.data_version)}
        >{shortId(detail.provenance.data_version)}</dd>
      </div>
      <div class="fact">
        <dt>Config hash</dt>
        <dd
          class="mono"
          data-field="provenance.config_hash"
          data-value={JSON.stringify(detail.provenance.config_hash)}
        >
          {#if detail.provenance.config_hash === null}
            {#if detail.provenance.config_hash_unavailable}
              <span
                data-field="provenance.config_hash_unavailable"
                data-value={JSON.stringify(detail.provenance.config_hash_unavailable)}
              >{detail.provenance.config_hash_unavailable}</span>
            {:else}
              none
            {/if}
          {:else}
            {shortId(detail.provenance.config_hash)}
          {/if}
        </dd>
      </div>
      <div class="fact">
        <dt>Model identity</dt>
        <dd
          class="mono"
          data-field="provenance.model_version"
          data-value={JSON.stringify(detail.provenance.model_version)}
        >{detail.provenance.model_version}</dd>
      </div>
      <div class="fact">
        <dt>Image digest</dt>
        <dd
          class="mono digest"
          data-field="provenance.image_digest"
          data-value={JSON.stringify(detail.provenance.image_digest)}
        >
          {#if detail.provenance.image_digest === null}
            {#if detail.provenance.image_digest_unavailable}
              <span
                data-field="provenance.image_digest_unavailable"
                data-value={JSON.stringify(detail.provenance.image_digest_unavailable)}
              >{detail.provenance.image_digest_unavailable}</span>
            {:else}
              none
            {/if}
          {:else}
            {detail.provenance.image_digest}
          {/if}
        </dd>
      </div>
    </dl>
  </section>
</div>

<style>
  .summary {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22rem), 1fr));
    gap: var(--space-3);
    align-items: start;
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(12rem, 1fr));
    gap: var(--space-3);
    margin: 0;
  }

  .fact {
    display: grid;
    gap: var(--space-1);
    min-width: 0;
  }

  .fact dt {
    color: var(--muted);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .fact dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .digest {
    overflow-wrap: anywhere;
  }
</style>
