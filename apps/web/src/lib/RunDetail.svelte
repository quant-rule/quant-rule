<script lang="ts">
  import { call, errorText } from "./api";
  import { buildRunContext } from "./dashboard";
  import RunContextStrip from "./RunContextStrip.svelte";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { downloadArtifact, downloadName, saveArtifact } from "./artifacts";
  import DataTable from "./DataTable.svelte";
  import { VIEWS } from "./generated/contract";
  import { verifyRun } from "./inspect";
  import RawJson from "./RawJson.svelte";
  import RunAnalysisPanel from "./RunAnalysisPanel.svelte";
  import RunAnnotations from "./RunAnnotations.svelte";
  import RunChart from "./RunChart.svelte";
  import RunChartsPanel from "./RunChartsPanel.svelte";
  import RunCompareView from "./RunCompare.svelte";
  import RunEquityView from "./RunEquity.svelte";
  import RunLineage from "./RunLineage.svelte";
  import RunReportView from "./RunReport.svelte";
  import RunTimeline from "./RunTimeline.svelte";
  import RunTradesView from "./RunTrades.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import { navigate, route } from "./router.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { bytes, elapsed, shortId } from "./runs";
  import StatusBadge from "./StatusBadge.svelte";
  import type {
    ArtifactRef,
    ConfigDetail,
    RunAnalysis,
    RunDetail,
    RunDigest,
  } from "./types";

  type RunDetailRow = RunDetail & { allowed_actions?: readonly string[] };
  type RunTab = "record" | "report" | "analysis" | "charts" | "trades" | "equity" | "compare";

  let {
    detail,
    loading,
    onBack,
    onCancel,
  }: {
    detail: RunDetail | null;
    loading: boolean;
    onBack: () => void;
    onCancel: (runId: string) => void;
  } = $props();

  const record = $derived(detail as RunDetailRow | null);
  const TAB_IDS: readonly RunTab[] = ["record", "report", "analysis", "charts", "trades", "equity", "compare"];
  const initialTab = (route().query.get("tab") ?? "") as RunTab;
  let tab = $state<RunTab>(TAB_IDS.includes(initialTab) ? initialTab : "record");
  let shownRun: string | null = null;
  let copied = $state(false);
  let copyError = $state<string | null>(null);
  let verifyAgainst = $state("");
  let verifying = $state(false);
  let verified = $state<RunDigest | null>(null);
  let verifyTarget = $state<string | null>(null);
  let verifyError = $state<string | null>(null);
  let downloading = $state<string | null>(null);
  let downloadingAll = $state(false);
  let downloadError = $state<string | null>(null);
  let saved = $state<string | null>(null);
  let rerunBusy = $state(false);
  let rerunError = $state<string | null>(null);
  let contextAnalysis = $state<RunAnalysis | null>(null);
  let contextConfig = $state<ConfigDetail | null>(null);
  let contextLoading = $state(false);
  let contextError = $state<string | null>(null);
  let contextNonce = $state(0);
  let contextGeneration = 0;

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

  const artifactLabels: Labels = {
    name: "Artifact",
    bytes: "Size",
    sha256: "SHA-256",
  };

  const artifactFormatters: Formatters = {
    bytes: (value) => bytes(Number(value)),
    sha256: (value) => shortId(String(value)),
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

  const permalink = $derived(
    record === null ? "#/runs" : `#/runs/${encodeURIComponent(record.run_id)}`,
  );

  const context = $derived(
    buildRunContext({
      runId: record?.run_id ?? "",
      status: record?.status ?? "—",
      configId: record?.config_id ?? "",
      dataVersion: record?.provenance.data_version ?? "not published",
      detail: record,
      analysis: contextAnalysis,
      config: contextConfig,
    }),
  );

  function retryContext(): void {
    contextNonce += 1;
  }

  // The strip lives above the tabs, so its optional analysis and config reads
  // are owned here and persist across tab switches for the same run.
  $effect(() => {
    const id = record?.run_id ?? null;
    const configId = record?.config_id ?? "";
    contextNonce;
    const at = ++contextGeneration;
    contextAnalysis = null;
    contextConfig = null;
    contextError = null;
    if (id === null || id === "") {
      contextLoading = false;
      return;
    }
    contextLoading = true;
    const failures: string[] = [];
    const analysisRead = call<RunAnalysis>(`/runs/${encodeURIComponent(id)}/analysis`)
      .then((value) => {
        if (at === contextGeneration) contextAnalysis = value;
      })
      .catch((failure) => {
        failures.push(errorText(failure));
      });
    const configRead =
      configId === ""
        ? Promise.resolve()
        : call<ConfigDetail>(`/catalog/configs/${encodeURIComponent(configId)}`)
            .then((value) => {
              if (at === contextGeneration) contextConfig = value;
            })
            .catch((failure) => {
              failures.push(errorText(failure));
            });
    void Promise.all([analysisRead, configRead]).finally(() => {
      if (at !== contextGeneration) return;
      contextLoading = false;
      contextError = failures.length > 0 ? [...new Set(failures)].join("; ") : null;
    });
  });

  // A null error or a null model artifact adds no fact to the primary view, so
  // the summary does not grow a "none" row for a run that has neither.
  const recordHidden = $derived([
    ...RECORD_HIDDEN,
    ...(detail?.error === null || detail?.error === undefined ? ["error"] : []),
    ...(detail?.model_artifact_id === null || detail?.model_artifact_id === undefined
      ? ["model_artifact_id"]
      : []),
  ]);

  // A different run starts on the record view and drops the previous run's
  // copy, verify, and download results.
  $effect(() => {
    const runId = detail?.run_id ?? null;
    if (runId !== shownRun) {
      shownRun = runId;
      const fromUrl = (route().query.get("tab") ?? "") as RunTab;
      tab = TAB_IDS.includes(fromUrl) ? fromUrl : "record";
      copied = false;
      copyError = null;
      verifyAgainst = "";
      verified = null;
      verifyTarget = null;
      verifyError = null;
      downloadError = null;
      saved = null;
      downloading = null;
      downloadingAll = false;
      rerunBusy = false;
      rerunError = null;
    }
  });

  function setTab(next: RunTab): void {
    tab = next;
    const query = new URLSearchParams(route().query);
    if (next === "record") query.delete("tab");
    else query.set("tab", next);
    if (detail !== null) navigate("runs", detail.run_id, query);
  }

  // A tab named by the URL wins even when the run is already open, so a
  // permalink to the equity tab works from the list, the palette, or a link.
  $effect(() => {
    const fromUrl = (route().query.get("tab") ?? "") as RunTab;
    const wanted = TAB_IDS.includes(fromUrl) ? fromUrl : "record";
    if (shownRun !== null && wanted !== tab) {
      tab = wanted;
    }
  });

  async function rerun(): Promise<void> {
    if (!detail) {
      return;
    }
    rerunBusy = true;
    rerunError = null;
    try {
      if (detail.config_id === "") {
        throw new Error("The run record has no config id.");
      }
      const query = new URLSearchParams({
        data_version: detail.provenance.data_version,
        config_id: detail.config_id,
        from: detail.run_id,
      });
      if (detail.model_artifact_id !== null) {
        query.set("model_artifact", detail.model_artifact_id);
      }
      navigate("configs", undefined, query);
    } catch (failure) {
      rerunError = errorText(failure);
    } finally {
      rerunBusy = false;
    }
  }

  async function copy(): Promise<void> {
    if (!detail?.digest) {
      return;
    }
    if (!navigator.clipboard) {
      copyError = "Copying requires HTTPS or localhost; this page is not a secure context";
      return;
    }
    try {
      await navigator.clipboard.writeText(detail.digest);
      copied = true;
      copyError = null;
    } catch (error) {
      copyError = errorText(error);
    }
  }

  /**
   * Verify the recorded digest against a second run when the reader names one.
   *
   * With no second run the command's original read is kept: the run record's
   * canonical digest is re-read and compared with the digest on screen. With a
   * second run, that run's recorded digest is read and compared with this run.
   */
  async function verify(): Promise<void> {
    if (!detail) {
      return;
    }
    const against = verifyAgainst.trim();
    verifying = true;
    verifyError = null;
    try {
      const target = against === "" ? detail.run_id : against;
      verified = await verifyRun(target);
      verifyTarget = against === "" ? null : against;
    } catch (error) {
      verified = null;
      verifyTarget = null;
      verifyError = errorText(error);
    } finally {
      verifying = false;
    }
  }

  function arrayBufferOf(value: Uint8Array): ArrayBuffer {
    const copy = new Uint8Array(value.byteLength);
    copy.set(value);
    return copy.buffer;
  }

  /** Save each verified artifact and a manifest that lists exactly what was saved. */
  async function downloadAll(): Promise<void> {
    if (!detail || detail.artifacts.length === 0 || downloadingAll) {
      return;
    }
    downloadingAll = true;
    downloadError = null;
    saved = null;
    const savedRefs: ArtifactRef[] = [];
    const failures: string[] = [];
    try {
      for (const artifact of detail.artifacts) {
        downloading = artifact.name;
        try {
          const body = await downloadArtifact(detail.run_id, artifact);
          saveArtifact(body, artifact.name);
          savedRefs.push(artifact);
        } catch (error) {
          failures.push(`${artifact.name}: ${errorText(error)}`);
        }
      }
      if (savedRefs.length > 0) {
        const manifest = {
          run_id: detail.run_id,
          digest: detail.digest,
          artifacts: savedRefs.map((artifact) => ({
            ...artifact,
            saved_as: downloadName(artifact.name),
          })),
        };
        const hex = detail.run_id.replace(/^sha256:/, "").slice(0, 16);
        const manifestName = `run-${hex}-manifest.json`;
        const text = JSON.stringify(manifest, null, 2);
        saveArtifact(arrayBufferOf(new TextEncoder().encode(text)), manifestName);
        saved = `${savedRefs.length} artifact${savedRefs.length === 1 ? "" : "s"} matched the record and ${savedRefs.length === 1 ? "was" : "were"} saved; ${manifestName} lists what was saved.`;
      }
      if (failures.length > 0) {
        downloadError = failures.join("; ");
      }
    } catch (error) {
      downloadError = errorText(error);
    } finally {
      downloading = null;
      downloadingAll = false;
    }
  }

  async function download(artifact: ArtifactRef): Promise<void> {
    if (!detail) {
      return;
    }
    downloading = artifact.name;
    downloadError = null;
    saved = null;
    try {
      const body = await downloadArtifact(detail.run_id, artifact);
      saveArtifact(body, artifact.name);
      saved = `${artifact.name} matched the record and was saved.`;
    } catch (error) {
      downloadError = errorText(error);
    } finally {
      downloading = null;
    }
  }
</script>

<section class="stack" data-testid="run-status">
  <header class="run-header">
    <div class="row">
      <button onclick={onBack} aria-label="Back to runs">Back</button>
      <h2>Run detail</h2>
      {#if record}
        <span class="mono" title={record.run_id}>{shortId(record.run_id)}</span>
        <span data-field="status" data-value={JSON.stringify(record.status)}>
          <StatusBadge status={record.status} />
        </span>
      {/if}
      {#if record}
        {#if actionState(record, "cancel") === "enabled"}
          <ActionButton
            record={record}
            action="cancel"
            testId="run-cancel"
            label="Cancel"
            onAction={() => onCancel(record.run_id)}
          />
        {/if}
        <button type="button" data-testid="run-rerun" onclick={() => void rerun()} disabled={rerunBusy}>
          {rerunBusy ? "Prefilling…" : "Run again"}
        </button>
        <a class="button-link" href={permalink} aria-label="Permalink to this run">Permalink</a>
      {/if}
    </div>

    {#if record}
      <div class="identity card">
        <div class="row">
          <span class="muted small">Canonical digest</span>
          <span class="mono digest" data-field="digest" data-value={JSON.stringify(record.digest)}>{record.digest ?? "none"}</span>
        </div>
        {#if record.digest}
          <div class="row">
            <button
              type="button"
              aria-label="Copy canonical digest"
              onclick={() => void copy()}
            >
              {copied ? "Copied" : "Copy"}
            </button>
            <label class="verify-against">
              <span class="muted small">Compare with run (optional)</span>
              <input
                bind:value={verifyAgainst}
                aria-label="Compare run id"
                data-testid="run-verify-against"
                class="mono"
                placeholder="sha256:…"
                spellcheck="false"
              />
            </label>
            <button
              data-testid="run-verify"
              onclick={() => void verify()}
              disabled={verifying}
              aria-label="Verify canonical digest"
            >
              {verifying ? "Verifying…" : "Verify"}
            </button>
          </div>
          {#if copyError}
            <span class="notice error small" role="alert">{copyError}</span>
          {/if}
          {#if verified}
            <div class="notice small" role="status" data-testid="run-verify-result">
              {#if verifyTarget !== null}
                Second run <span class="mono">{shortId(verifyTarget)}</span> reports
                <span class="mono">{verified.digest ?? "none"}</span>
                {#if verified.digest === record.digest}
                  and matches this run's canonical digest.
                {:else}
                  and differs from this run's canonical digest.
                {/if}
              {:else}
                The run record reports <span class="mono">{verified.digest ?? "none"}</span>
                {#if verified.digest === record.digest}
                  and matches the digest above.
                {:else}
                  and differs from the digest above.
                {/if}
              {/if}
            </div>
          {/if}
          {#if verifyError}
            <div class="notice error" role="alert">{verifyError}</div>
          {/if}
        {/if}
      </div>
    {/if}
  </header>

  {#if rerunError}
    <div class="notice error" role="alert">{rerunError}</div>
  {/if}
  {#if loading && !detail}
    <div class="notice">Loading run…</div>
  {:else if !detail}
    <div class="notice">The run is unavailable.</div>
  {:else}
    <RunContextStrip
      {context}
      loading={contextLoading}
      error={contextError}
      onRetry={retryContext}
    />
    <div class="row" role="tablist" aria-label="Run views">
      {#each [["record", "Record"], ["report", "Report"], ["analysis", "Analysis"], ["charts", "Charts"], ["trades", "Trades"], ["equity", "Equity"], ["compare", "Compare"]] as [value, label] (value)}
        <button
          role="tab"
          aria-selected={tab === value}
          data-testid={`run-${value}-open`}
          onclick={() => setTab(value as RunTab)}
        >
          {label}
        </button>
      {/each}
    </div>

    {#if tab === "report"}
      <div class="stack">
        <RunReportView
          runId={detail.run_id}
          imageDigest={detail.provenance.image_digest}
          imageDigestUnavailable={detail.provenance.image_digest_unavailable ?? null}
        />
        <RunChart runId={detail.run_id} />
      </div>
    {:else if tab === "analysis"}
      <RunAnalysisPanel runId={detail.run_id} />
    {:else if tab === "charts"}
      <RunChartsPanel runId={detail.run_id} />
    {:else if tab === "trades"}
      <RunTradesView runId={detail.run_id} />
    {:else if tab === "equity"}
      <RunEquityView runId={detail.run_id} />
    {:else if tab === "compare"}
      <RunCompareView runId={detail.run_id} />
    {:else}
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

      <RunTimeline status={detail.status} stages={detail.stages} />

      {#if detail.artifacts.length > 0}
        {@const canFetch = actionState(record, "fetch") === "enabled"}
        <section
          class="stack"
          data-testid="run-artifacts"
          data-field="artifacts"
          data-value={JSON.stringify(detail.artifacts)}
        >
          <div class="row">
            <h3>{canFetch ? "Artifact downloads" : "Artifacts"}</h3>
            <span class="badge">{detail.artifacts.length}</span>
            {#if canFetch}
              <ActionButton
                record={record}
                action="fetch"
                testId="run-fetch-all"
                label={downloadingAll ? "Downloading…" : "Download all"}
                disabled={downloadingAll || downloading !== null}
                onAction={() => void downloadAll()}
              />
            {/if}
          </div>
          {#if canFetch}
            <div class="artifact-table" data-testid="run-fetch">
              <DataTable
                view={VIEWS.ArtifactRef}
                rows={detail.artifacts}
                labels={artifactLabels}
                formatters={artifactFormatters}
                rowKey={(row) => (row as ArtifactRef).name}
                fieldPrefix="artifacts"
                empty="No artifacts recorded."
              >
                {#snippet actions(row)}
                  {@const artifact = row as ArtifactRef}
                  <button
                    type="button"
                    aria-label={`Download ${artifact.name}`}
                    disabled={downloading !== null || downloadingAll}
                    onclick={() => void download(artifact)}
                  >
                    {downloading === artifact.name ? "Checking…" : "Download"}
                  </button>
                {/snippet}
              </DataTable>
            </div>
          {:else}
            <div class="artifact-table">
              <DataTable
                view={VIEWS.ArtifactRef}
                rows={detail.artifacts}
                labels={artifactLabels}
                formatters={artifactFormatters}
                rowKey={(row) => (row as ArtifactRef).name}
                fieldPrefix="artifacts"
                empty="No artifacts recorded."
              />
            </div>
          {/if}
          {#if saved}
            <div class="notice ok small" role="status">{saved}</div>
          {/if}
          {#if downloadError}
            <div class="notice error" role="alert">{downloadError}</div>
          {/if}
        </section>
      {/if}

      <div class="lower">
        <div data-testid="run-lineage">
          <RunLineage runId={detail.run_id} />
        </div>
        <RunAnnotations runId={detail.run_id} />
      </div>

      <RawJson value={detail} label="Raw run record" testId="run-raw" />
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }

  .run-header {
    display: grid;
    gap: var(--space-3);
  }

  .identity {
    gap: var(--space-2);
  }

  .digest {
    overflow-wrap: anywhere;
  }

  .button-link {
    display: inline-flex;
    align-items: center;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: var(--space-2) var(--space-3);
    background: var(--surface-raised);
    color: var(--text);
    text-decoration: none;
  }

  .button-link:hover {
    border-color: var(--accent-2);
  }

  .verify-against {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .verify-against input {
    width: 22rem;
    max-width: 60vw;
  }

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

  .lower {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 24rem), 1fr));
    gap: var(--space-4);
    align-items: start;
  }

  .artifact-table {
    max-height: 20rem;
    overflow: auto;
  }

  h3 {
    margin: 0;
  }
</style>
