<script lang="ts">
  import { errorText } from "./api";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { downloadArtifact, saveArtifact } from "./artifacts";
  import { VIEWS } from "./generated/contract";
  import { verifyRun } from "./inspect";
  import { fetchRunLineage } from "./lineage";
  import RawJson from "./RawJson.svelte";
  import RunAnnotations from "./RunAnnotations.svelte";
  import RunChart from "./RunChart.svelte";
  import RunReportView from "./RunReport.svelte";
  import RunTradesView from "./RunTrades.svelte";
  import RunEquityView from "./RunEquity.svelte";
  import RunCompareView from "./RunCompare.svelte";
  import RunTimeline from "./RunTimeline.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import { navigate, route } from "./router.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { bytes, elapsed, findRunSummary, shortId } from "./runs";
  import type {
    ArtifactRef,
    RunDetail,
    RunDigest,
    RunLineage,
  } from "./types";

  type RunDetailRow = RunDetail & { allowed_actions?: readonly string[] };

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
  type RunTab = "record" | "report" | "trades" | "equity" | "compare";
  const TAB_IDS: readonly RunTab[] = ["record", "report", "trades", "equity", "compare"];
  const initialTab = (route().query.get("tab") ?? "") as RunTab;
  let tab = $state<RunTab>(TAB_IDS.includes(initialTab) ? initialTab : "record");
  let shownRun: string | null = null;
  let copied = $state(false);
  let copyError = $state<string | null>(null);
  let verifying = $state(false);
  let verified = $state<RunDigest | null>(null);
  let verifyError = $state<string | null>(null);
  let downloading = $state<string | null>(null);
  let downloadingAll = $state(false);
  let downloadError = $state<string | null>(null);
  let saved = $state<string | null>(null);
  let lineage = $state<RunLineage | null>(null);
  let lineageLoaded = $state(false);
  let lineageError = $state<string | null>(null);
  let lineageRunId: string | null = null;
  let rerunBusy = $state(false);
  let rerunError = $state<string | null>(null);

  const detailLabels: Labels = {
    run_id: "Run",
    status: "Status",
    owner: "Owner",
    stages: "Stages",
    name: "Stage",
    state: "State",
    elapsed_ms: "Elapsed",
    model_artifact_id: "Frozen model artifact",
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
    elapsed_ms: (value) => elapsed(value as number | null),
    bytes: (value) => bytes(Number(value)),
    sha256: (value) => shortId(String(value)),
    digest: (value) => (value === null || value === undefined ? "none" : String(value)),
    error: (value) => (value === null || value === undefined ? "none" : String(value)),
  };

  const lineageLabels: Labels = {
    run_id: "Run",
    references: "References",
    kind: "Kind",
    id: "Id",
    hash: "Hash",
    pack: "Pack",
    name: "Name",
    version: "Version",
    owner: "Owner",
    state: "State",
    recorded_at: "Recorded at",
  };

  const lineageFormatters: Formatters = {
    id: (value) => shortId(String(value)),
    hash: (value) => shortId(String(value)),
    run_id: (value) => shortId(String(value)),
  };

  // A different run starts on the record view, not on the previous report.
  $effect(() => {
    const runId = detail?.run_id ?? null;
    if (runId !== shownRun) {
      shownRun = runId;
      const fromUrl = (route().query.get("tab") ?? "") as RunTab;
      tab = TAB_IDS.includes(fromUrl) ? fromUrl : "record";
    }
  });

  // A run record is the run; its lineage is a separate read. A recorded absence
  // is an empty state, so it must not turn the run into an error.
  $effect(() => {
    const runId = detail?.run_id ?? null;
    if (runId === null) {
      lineageRunId = null;
      lineage = null;
      lineageLoaded = false;
      lineageError = null;
      return;
    }
    if (lineageRunId === runId) {
      return;
    }
    lineageRunId = runId;
    lineage = null;
    lineageLoaded = false;
    lineageError = null;
    void (async () => {
      try {
        const value = await fetchRunLineage(runId);
        if (lineageRunId === runId) {
          lineage = value;
          lineageLoaded = true;
        }
      } catch (error) {
        if (lineageRunId === runId) {
          lineageError = errorText(error);
          lineageLoaded = true;
        }
      }
    })();
  });

  function setTab(next: RunTab): void {
    tab = next;
    const query = new URLSearchParams(route().query);
    if (next === "record") query.delete("tab");
    else query.set("tab", next);
    if (detail !== null) navigate("runs", detail.run_id, query);
  }

  async function rerun(): Promise<void> {
    if (!detail) {
      return;
    }
    rerunBusy = true;
    rerunError = null;
    try {
      const summary = await findRunSummary(detail.run_id);
      if (summary === null) {
        throw new Error("The run is not in the recent run list.");
      }
      const query = new URLSearchParams({
        data_version: detail.provenance.data_version,
        config_id: summary.config_id,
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

  /** Read the recorded digest; this is the `verify` command's use case. */
  async function verify(): Promise<void> {
    if (!detail) {
      return;
    }
    verifying = true;
    verifyError = null;
    try {
      verified = await verifyRun(detail.run_id);
    } catch (error) {
      verified = null;
      verifyError = errorText(error);
    } finally {
      verifying = false;
    }
  }

  /** Fetch one artifact and offer it only when the bytes match the record. */
  async function downloadAll(): Promise<void> {
    if (!detail || detail.artifacts.length === 0 || downloadingAll) {
      return;
    }
    downloadingAll = true;
    downloadError = null;
    saved = null;
    try {
      for (const artifact of detail.artifacts) {
        downloading = artifact.name;
        const body = await downloadArtifact(detail.run_id, artifact);
        saveArtifact(body, artifact.name);
      }
      saved = ` artifacts matched the record and were saved.`;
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
      saved = artifact.name;
    } catch (error) {
      downloadError = errorText(error);
    } finally {
      downloading = null;
    }
  }
</script>

<section class="stack" data-testid="run-status">
  <div class="row">
    <button onclick={onBack} aria-label="Back to runs">Back</button>
    <h2>Run detail</h2>
    {#if record}
      <span class="mono" title={record.run_id}>{shortId(record.run_id)}</span>
      <span class="badge">{record.status}</span>
      {#each [["record", "Record"], ["report", "Report"], ["trades", "Trades"], ["equity", "Equity"], ["compare", "Compare"]] as [value, label] (value)}
        <button
          data-testid={`run-${value}-open`}
          aria-pressed={tab === value}
          onclick={() => setTab(value as RunTab)}
        >
          {label}
        </button>
      {/each}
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
    {/if}
  </div>

  {#if rerunError}
    <div class="notice error" role="alert">{rerunError}</div>
  {/if}
  {#if loading && !detail}
    <div class="notice">Loading run…</div>
  {:else if !detail}
    <div class="notice">The run is unavailable.</div>
  {:else if tab === "report"}
    <div class="stack">
      <RunReportView runId={detail.run_id} />
      <RunChart runId={detail.run_id} />
    </div>
  {:else if tab === "trades"}
    <RunTradesView runId={detail.run_id} />
  {:else if tab === "equity"}
    <RunEquityView runId={detail.run_id} />
  {:else if tab === "compare"}
    <RunCompareView runId={detail.run_id} />
  {:else}
    <RecordDetail
      view={VIEWS.RunDetail}
      value={detail}
      labels={detailLabels}
      formatters={detailFormatters}
    />

    <RunTimeline status={detail.status} stages={detail.stages} />

    <RunAnnotations runId={detail.run_id} />

    {#if detail.model_artifact_id != null}
      <div class="row">
        <span class="badge warn">diagnostic input</span>
      </div>
    {/if}

    <div class="stack" data-testid="run-lineage">
      <div class="row">
        <h3>Lineage</h3>
        <span class="badge">recorded references · not evidence</span>
      </div>
      {#if lineageError}
        <div class="notice error" role="alert">{lineageError}</div>
      {:else if !lineageLoaded}
        <div class="notice small">Loading lineage…</div>
      {:else if lineage === null}
        <div class="notice">No recorded lineage</div>
      {:else}
        <RecordDetail
          view={VIEWS.RunLineage}
          value={lineage}
          labels={lineageLabels}
          formatters={lineageFormatters}
        />
        <RawJson value={lineage} label="Raw lineage record" testId="run-lineage-raw" />
      {/if}
    </div>

    {#if detail.digest}
      <div class="row">
        <button data-testid="run-verify" onclick={() => void verify()} disabled={verifying} aria-label="Verify canonical digest">
          {verifying ? "Verifying…" : "Verify"}
        </button>
        <button onclick={() => void copy()} aria-label="Copy canonical digest">
          {copied ? "Copied" : "Copy"}
        </button>
        {#if copyError}
          <span class="notice error small" role="alert">{copyError}</span>
        {/if}
      </div>
      {#if verified}
        <div class="notice small">
          The run record reports <span class="mono">{verified.digest}</span>
          {#if verified.digest === detail.digest}
            and matches the digest above.
          {:else}
            and differs from the digest above.
          {/if}
        </div>
      {/if}
      {#if verifyError}
        <div class="notice error" role="alert">{verifyError}</div>
      {/if}
    {/if}

    {#if detail.artifacts.length > 0 && actionState(record, "fetch") === "enabled"}
      <div class="row">
        <h3>Artifact downloads</h3>
        <ActionButton
          record={record}
          action="fetch"
          testId="run-fetch-all"
          label={downloadingAll ? "Downloading…" : "Download all"}
          disabled={downloadingAll}
          onAction={() => void downloadAll()}
        />
      </div>
      <div class="row" data-testid="run-fetch">
        {#each detail.artifacts as artifact (artifact.name)}
          <ActionButton
            record={record}
            action="fetch"
            label={downloading === artifact.name
              ? "Checking…"
              : `Download ${artifact.name}`}
            disabled={downloading !== null}
            onAction={() => void download(artifact)}
          />
        {/each}
      </div>
      {#if saved}
        <div class="notice small">{saved} matched the record and was saved.</div>
      {/if}
      {#if downloadError}
        <div class="notice error" role="alert">{downloadError}</div>
      {/if}
    {/if}

    <RawJson value={detail} label="Raw run record" testId="run-raw" />
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
    gap: 0.8rem;
  }
</style>
