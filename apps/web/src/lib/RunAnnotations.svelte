<script lang="ts">
  import { errorText } from "./api";
  import {
    annotateRun,
    listAnnotations,
    tagsFromInput,
    type RunAnnotation,
    type RunAnnotations,
  } from "./runAnnotations";

  let { runId }: { runId: string } = $props();

  let history = $state<RunAnnotations | null>(null);
  let note = $state("");
  let tags = $state("");
  let loading = $state(true);
  let saving = $state(false);
  let error = $state<string | null>(null);
  let saved = $state<RunAnnotation | null>(null);
  let loadedId: string | null = null;

  const latest = $derived(history?.versions[0] ?? null);
  const canSave = $derived(
    !saving && (note.trim() !== "" || tagsFromInput(tags).length > 0),
  );

  $effect(() => {
    if (runId === loadedId) {
      return;
    }
    loadedId = runId;
    history = null;
    note = "";
    tags = "";
    saved = null;
    error = null;
    loading = true;
    void (async () => {
      try {
        const value = await listAnnotations(runId);
        if (loadedId === runId) {
          history = value;
        }
      } catch (failure) {
        if (loadedId === runId) {
          error = errorText(failure);
        }
      } finally {
        if (loadedId === runId) {
          loading = false;
        }
      }
    })();
  });

  async function save(): Promise<void> {
    if (!canSave) {
      return;
    }
    saving = true;
    error = null;
    try {
      saved = await annotateRun(runId, note.trim(), tagsFromInput(tags));
      note = "";
      tags = "";
      history = await listAnnotations(runId);
    } catch (failure) {
      error = errorText(failure);
    } finally {
      saving = false;
    }
  }

  function shortDate(value: string): string {
    return value.replace("T", " ").replace(".000Z", "Z");
  }
</script>

<section class="stack" data-testid="run-annotations">
  <div class="row">
    <h3>Notes and tags</h3>
    {#if latest}
      <span class="badge">version {latest.version}</span>
    {/if}
  </div>
  <p class="muted small">
    Notes are append-only evidence about this run. They never change the run
    record, its digest, or a model value.
  </p>

  {#if latest}
    <div class="card" data-testid="run-annotation-latest">
      <div class="row">
        <strong>{latest.note || "(no note)"}</strong>
        <span class="muted small">{latest.owner} · {shortDate(latest.created_at)}</span>
      </div>
      {#if latest.tags.length > 0}
        <div class="row">
          {#each latest.tags as tag (tag)}<span class="tag">{tag}</span>{/each}
        </div>
      {/if}
    </div>
  {:else if !loading && history !== null}
    <p class="muted" data-testid="run-annotation-empty">No note or tag yet.</p>
  {/if}

  <form class="form" onsubmit={(event) => { event.preventDefault(); void save(); }}>
    <label>
      <span class="muted small">Note</span>
      <textarea
        bind:value={note}
        aria-label="Run note"
        data-testid="run-annotation-note"
        rows="3"
        placeholder="What should the next reader know?"
      ></textarea>
    </label>
    <label>
      <span class="muted small">Tags (comma-separated)</span>
      <input
        bind:value={tags}
        aria-label="Run tags"
        data-testid="run-annotation-tags"
        placeholder="retest, high-vol"
      />
    </label>
    <button type="submit" disabled={!canSave} data-testid="run-annotation-save">
      {saving ? "Saving…" : "Save annotation"}
    </button>
  </form>

  {#if error}
    <div class="notice error" role="alert" data-testid="run-annotation-error">{error}</div>
  {/if}
  {#if saved}
    <p class="muted small" data-testid="run-annotation-saved">Saved version {saved.version}.</p>
  {/if}

  {#if history && history.versions.length > 0}
    <div data-testid="run-annotation-history">
      <h4>History</h4>
      <table>
        <thead><tr><th>Version</th><th>Owner</th><th>Note</th><th>Tags</th><th>Created</th></tr></thead>
        <tbody>
          {#each history.versions as version (version.version)}
            <tr>
              <td class="mono">{version.version}</td>
              <td>{version.owner}</td>
              <td>{version.note || "—"}</td>
              <td>{version.tags.join(", ") || "—"}</td>
              <td class="mono">{shortDate(version.created_at)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

<style>
  .stack { display: grid; gap: 0.6rem; }
  .row { display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; }
  h3, h4 { margin: 0; }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 10px; padding: 0.7rem; display: grid; gap: 0.4rem; }
  .tag { border: 1px solid var(--line); border-radius: 999px; padding: 0.1rem 0.45rem; font-size: 0.78rem; }
  .form { display: grid; gap: 0.5rem; max-width: 44rem; }
  label { display: grid; gap: 0.25rem; }
  textarea, input { font: inherit; color: inherit; background: #0d1219; border: 1px solid var(--line); border-radius: 8px; padding: 0.45rem 0.55rem; }
  textarea { resize: vertical; }
  table { width: 100%; border-collapse: collapse; }
  th, td { text-align: left; padding: 0.3rem 0.45rem; border-bottom: 1px solid var(--line); vertical-align: top; }
  th { color: var(--muted); font-weight: 500; font-size: 0.78rem; }
  .mono { font-family: ui-monospace, SFMono-Regular, monospace; overflow-wrap: anywhere; }
  .notice { padding: 0.5rem 0.7rem; border-left: 3px solid #ff8a80; background: #0d1219; border-radius: 6px; }
  .notice.error { color: #ff8a80; }
</style>
