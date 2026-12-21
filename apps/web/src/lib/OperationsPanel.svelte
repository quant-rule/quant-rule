<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import ConnectionBadge from "./ConnectionBadge.svelte";
  import ConnectionRemedy from "./ConnectionRemedy.svelte";
  import { connection } from "./connection.svelte";
  import CopyableId from "./CopyableId.svelte";
  import { VIEWS } from "./generated/contract";
  import { verifyRun } from "./inspect";
  import {
    cleanupCounts,
    cleanupTime,
    retentionWindow,
  } from "./operations";
  import { load, operations, reset } from "./operations.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { profiles } from "./profiles.svelte";
  import { jsonValue } from "./recordView";
  import type { Formatters, Labels } from "./recordView";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import StatusBadge from "./StatusBadge.svelte";
  import type { CleanupReport, OperationsReport, RunDigest } from "./types";

  const link = $derived(connection());
  const profile = $derived(profiles());
  const view = $derived(operations());

  let runId = $state("");
  let compareId = $state("");
  let verifying = $state(false);
  let verified = $state<RunDigest | null>(null);
  let against = $state<RunDigest | null>(null);
  let verifyError = $state<string | null>(null);
  let seenRevision = $state(scopeRevision());
  let seenActive = $state<string | null>(null);

  $effect(() => {
    const revision = scopeRevision();
    const active = profile.active;
    if (seenActive === null) {
      seenActive = active;
      return;
    }
    if (revision === seenRevision && active === seenActive) {
      return;
    }
    seenRevision = revision;
    seenActive = active;
    runId = "";
    compareId = "";
    verifying = false;
    verified = null;
    against = null;
    verifyError = null;
  });

  const labels: Labels = {
    stage_retention_days: "Retention window",
    stage_store: "Stage store",
    last_cleanup: "Last startup cleanup",
    "last_cleanup.completed_utc": "Completed",
    "last_cleanup.stages_removed": "Stages removed",
    "last_cleanup.objects_removed": "Objects removed",
    "last_cleanup.error": "Error",
  };

  const formatters: Formatters = {
    stage_retention_days: (value) => retentionWindow(Number(value)),
    last_cleanup: (value) => cleanupCounts(value as CleanupReport | null),
  };

  const verdict = $derived(
    verified === null || against === null
      ? null
      : verified.digest === against.digest
        ? "match"
        : "differ",
  );

  onMount(() => {
    void load();
    return () => reset();
  });

  interface RetentionSchedule {
    cadence: string;
    next: string;
    expiring: string;
  }

  /** An instant at second precision, in the same RFC 3339 spelling the API uses. */
  function isoSeconds(at: number): string {
    return new Date(at).toISOString().replace(/\.\d{3}Z$/, "Z");
  }

  /** Shift an RFC 3339 instant by milliseconds and render it as UTC text. */
  function shifted(iso: string, milliseconds: number): string | null {
    const at = Date.parse(iso);
    if (!Number.isFinite(at)) {
      return null;
    }
    return isoSeconds(at + milliseconds);
  }

  /**
   * The retention schedule as text.
   *
   * The evidence service sweeps at startup and then hourly, so the next sweep
   * after a recorded cleanup is one hour later. The cutoff is that sweep's
   * window, not a client measure: it names which diagnostic stage submissions
   * the next sweep is eligible to remove. Runs and evidence never expire.
   */
  function retentionSchedule(report: OperationsReport | null): RetentionSchedule {
    if (report === null) {
      return {
        cadence: "Unavailable while the operations report is unavailable.",
        next: "Unavailable",
        expiring: "Unavailable",
      };
    }
    const window = retentionWindow(report.stage_retention_days);
    if (!report.stage_store) {
      return {
        cadence: "No scheduled cleanup: no stage store is configured.",
        next: "None",
        expiring: "Nothing: no diagnostic stage artifacts are stored.",
      };
    }
    const cleanup = report.last_cleanup;
    if (cleanup === null) {
      return {
        cadence: "At every service start, then hourly while the evidence service runs.",
        next: "The next service start (the first sweep)",
        expiring: `Diagnostic stage artifacts older than ${window} when that sweep runs.`,
      };
    }
    const next = shifted(cleanup.completed_utc, 3_600_000);
    if (next === null) {
      return {
        cadence: "Hourly while the evidence service runs.",
        next: "The next hourly sweep (the last cleanup time is unreadable).",
        expiring: `Diagnostic stage artifacts older than ${window}.`,
      };
    }
    const cutoffMs =
      Date.parse(cleanup.completed_utc) +
      3_600_000 -
      report.stage_retention_days * 86_400_000;
    const cutoff = Number.isFinite(cutoffMs) ? isoSeconds(cutoffMs) : null;
    return {
      cadence: "Hourly while the evidence service runs; a service start also sweeps.",
      next: `${next} (about one hour after the last cleanup)`,
      expiring:
        cutoff === null
          ? `Diagnostic stage artifacts older than ${window}.`
          : `Diagnostic stage artifacts submitted before ${cutoff} (older than ${window}) are eligible for removal.`,
    };
  }

  const schedule = $derived(retentionSchedule(view.report));

  function healthTone(
    state: string | undefined,
  ): "ok" | "warn" | "error" | "neutral" {
    if (state === "healthy") return "ok";
    if (state === "degraded") return "warn";
    if (state === "down") return "error";
    return "neutral";
  }

  function resetResult(): void {
    verified = null;
    against = null;
    verifyError = null;
  }

  async function verify(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const id = runId.trim();
    if (id === "" || verifying) {
      return;
    }
    const at = scopeRevision();
    const compare = compareId.trim();
    verifying = true;
    verified = null;
    against = null;
    verifyError = null;
    try {
      const reads: [Promise<RunDigest>, Promise<RunDigest | null>] = [
        verifyRun(id),
        compare === "" ? Promise.resolve(null) : verifyRun(compare),
      ];
      const [first, second] = await Promise.all(reads);
      if (at !== scopeRevision()) {
        return;
      }
      verified = first;
      against = second;
    } catch (error) {
      if (at === scopeRevision()) {
        verifyError = errorText(error);
      }
    } finally {
      if (at === scopeRevision()) {
        verifying = false;
      }
    }
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Operations</h2>
    <PanelGuide panel="operations" />
    <button onclick={() => void load()} disabled={view.loading}>
      {view.loading ? "Reading…" : "Refresh"}
    </button>
  </div>

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  <section class="stack" data-testid="operations-health">
    <h3>Gateway and image</h3>
    <table>
      <tbody>
        <tr>
          <th>Connection</th>
          <td>
            <ConnectionBadge state={link.state} field="connection" value="label" />
          </td>
        </tr>
        <tr><th>Product</th><td class="mono" data-field="product" data-value={jsonValue(link.version?.product ?? null)}>{link.version?.product ?? "unknown"}</td></tr>
        <tr><th>API</th><td class="mono" data-field="api" data-value={jsonValue(link.version?.api ?? null)}>{link.version?.api ?? "unknown"}</td></tr>
        <tr>
          <th>Client contract</th>
          <td>
            {#if link.version?.client_contract}
              <CopyableId
                value={link.version.client_contract}
                label="client contract hash"
                field="client_contract"
                dataValue={jsonValue(link.version.client_contract)}
              />
            {:else}
              <span class="mono" data-field="client_contract" data-value={jsonValue(null)}>unknown</span>
            {/if}
          </td>
        </tr>
        <tr>
          <th>Image digest</th>
          <td>
            {#if link.version?.image_digest}
              <CopyableId
                value={link.version.image_digest}
                label="image digest"
                field="image_digest"
                dataValue={jsonValue(link.version.image_digest)}
              />
            {:else}
              <span class="mono" data-field="image_digest" data-value={jsonValue(null)}>unknown</span>
            {/if}
          </td>
        </tr>
        <tr>
          <th>Health</th>
          <td>
            <span
              data-field="health"
              data-value={jsonValue(link.health?.state ?? null)}
            >
              <StatusBadge
                status={link.health?.state ?? "unknown"}
                tone={healthTone(link.health?.state)}
              />
            </span>
          </td>
        </tr>
      </tbody>
    </table>
    <ConnectionRemedy state={link.state} />
    <p class="muted small">
      The image digest identifies the build that executed a run. A different
      digest is a different execution.
    </p>
    {#if link.version}
      <RawJson value={link.version} label="Raw version report" />
    {/if}
  </section>

  <section data-testid="operations-profile">
    <h3>Active profile</h3>
    <table>
      <tbody>
        <tr><th>Profile</th><td class="mono" data-field="profile" data-value={jsonValue(profile.active)}>{profile.active}</td></tr>
        <tr>
          <th>Bearer token</th>
          <td data-field="token_stored" data-value={jsonValue(link.tokenStored)}>{link.tokenStored ? "Stored in this browser" : "Not stored"}</td>
        </tr>
      </tbody>
    </table>
    <p class="muted small">
      Every retention and verification read carries the active profile. The
      token is never rendered; Connection owns entering or forgetting it.
    </p>
  </section>

  <section class="stack" data-testid="operations-retention">
    <h3>Diagnostic stage retention</h3>
    {#if view.report}
      <table data-testid="operations-retention-schedule">
        <tbody>
          <tr>
            <th>Sweep schedule</th>
            <td data-field="cleanup_cadence" data-value={jsonValue(schedule.cadence)}>{schedule.cadence}</td>
          </tr>
          <tr>
            <th>Next cleanup</th>
            <td data-field="next_cleanup" data-value={jsonValue(schedule.next)}>{schedule.next}</td>
          </tr>
          <tr>
            <th>About to expire</th>
            <td data-field="expiring" data-value={jsonValue(schedule.expiring)}>{schedule.expiring}</td>
          </tr>
        </tbody>
      </table>
      <RecordDetail
        view={VIEWS.OperationsReport}
        value={view.report}
        labels={labels}
        formatters={formatters}
      />
      <p class="muted small">
        Last cleanup: {cleanupTime(view.report)}.
      </p>
      {#if !view.report.stage_store}
        <p class="muted small">
          No stage store is configured, so no startup cleanup runs.
        </p>
      {/if}
      <RawJson value={view.report} label="Raw operations report" />
    {:else if view.loading}
      <p class="muted">Reading retention status…</p>
    {:else}
      <p class="muted">Retention status is unavailable.</p>
    {/if}
    <p>
      Only diagnostic stage artifacts expire. Runs, research records, and
      evidence are permanent.
    </p>
  </section>

  <section class="stack">
    <h3>Run verification</h3>
    <form
      class="row"
      data-testid="operations-verify"
      onsubmit={(event) => void verify(event)}
    >
      <label>
        Run id to verify
        <input
          bind:value={runId}
          placeholder="sha256:…"
          aria-label="Run id to verify"
          spellcheck="false"
          data-field="run_id"
          data-value={jsonValue(runId)}
          oninput={resetResult}
        />
      </label>
      <label>
        Comparison run id (optional)
        <input
          bind:value={compareId}
          placeholder="sha256:…"
          aria-label="Comparison run id"
          data-testid="operations-verify-against"
          spellcheck="false"
          data-field="compare_run_id"
          data-value={jsonValue(compareId)}
          oninput={resetResult}
        />
      </label>
      <button type="submit" disabled={runId.trim() === "" || verifying}>
        {verifying ? "Verifying…" : "Verify digest"}
      </button>
    </form>
    {#if verified}
      <p class="row">
        <span>Recorded canonical digest:</span>
        <span
          class="mono"
          data-testid="operations-verify-digest"
          data-field="digest"
          data-value={jsonValue(verified.digest)}
        >{verified.digest}</span>
        <CopyableId
          value={verified.digest}
          display=""
          label="recorded canonical digest"
        />
      </p>
    {/if}
    {#if against}
      <p class="row">
        <span>Comparison run digest:</span>
        <CopyableId
          value={against.digest}
          label="comparison run canonical digest"
          field="compare_digest"
          dataValue={jsonValue(against.digest)}
        />
      </p>
      <div
        class="notice"
        class:ok={verdict === "match"}
        class:error={verdict === "differ"}
        role="status"
        aria-live="polite"
        data-testid="operations-verify-result"
        data-field="verdict"
        data-value={jsonValue(verdict)}
      >
        <span data-testid="operations-verify-verdict">
          {#if verdict === "match"}
            <strong>Pass — the digests match.</strong> Both runs report the same
            canonical digest, so the deployment reproduced the recorded result.
          {:else}
            <strong>Fail — the digests differ.</strong> The two runs report
            different canonical digests, so they are not the same recorded
            result.
          {/if}
        </span>
      </div>
    {/if}
    {#if verifyError}
      <div class="notice error" role="alert">{verifyError}</div>
    {/if}
    <p class="muted small">
      This reads the canonical digest each run record already carries. Name a
      second run to compare the two records, as <code>make verify</code> and the
      composed tier do. It is not research evidence, a baseline, or a claim about
      profitability.
    </p>
  </section>
</section>

<style>
  section { max-width: 64rem; }
  form { flex-wrap: wrap; }
  input {
    font: inherit;
    color: inherit;
    background: var(--field);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.4rem 0.6rem;
    width: min(24rem, 100%);
    min-width: 0;
  }
</style>
