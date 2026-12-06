<script lang="ts">
  /**
   * The references a run recorded.
   *
   * Lineage is provenance, not evidence: each cited object is named by its
   * content hash, and a pack reference also keeps the exact pack version the
   * run used. A pack link opens that record in the packs section; a later pack
   * version is a new definition, never an edit to this run.
   */
  import { errorText } from "./api";
  import { fetchRunLineage } from "./lineage";
  import RawJson from "./RawJson.svelte";
  import { navigate } from "./router.svelte";
  import { shortId, submitted } from "./runs";
  import type { RunArtifactReference, RunLineage } from "./types";

  let { runId }: { runId: string } = $props();

  let lineage = $state<RunLineage | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let loadedId: string | null = null;

  $effect(() => {
    const id = runId;
    if (id === loadedId) {
      return;
    }
    loadedId = id;
    lineage = null;
    loading = true;
    error = null;
    void (async () => {
      try {
        const value = await fetchRunLineage(id);
        if (loadedId === id) {
          lineage = value;
        }
      } catch (failure) {
        if (loadedId === id) {
          error = errorText(failure);
        }
      } finally {
        if (loadedId === id) {
          loading = false;
        }
      }
    })();
  });

  function openPack(reference: RunArtifactReference): void {
    navigate("packs", reference.id);
  }

  function recordedAt(value: string | null | undefined): string {
    return value === null || value === undefined ? "not recorded" : submitted(value);
  }
</script>

<section class="stack">
  <div class="row">
    <h3>Lineage</h3>
    <span class="badge">recorded references · not evidence</span>
  </div>
  <p class="muted small">
    Each reference is a content address. A pack name and version are the
    provenance recorded on this run; the run always cites the version it used,
    and a later pack version is a new definition rather than an edit here.
  </p>

  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {:else if loading && lineage === null}
    <div class="notice small">Loading lineage…</div>
  {:else if lineage === null || lineage.references.length === 0}
    <div class="notice">No recorded lineage</div>
  {:else}
    <div
      class="table-scroll"
      data-field="references"
      data-value={JSON.stringify(lineage.references)}
    >
      <table>
        <thead>
          <tr><th>Kind</th><th>Reference</th><th>Hash</th><th>Pack</th></tr>
        </thead>
        <tbody>
          {#each lineage.references as reference, index (`${reference.kind}:${reference.id}`)}
            <tr>
              <td
                data-field={`references[${index}].kind`}
                data-value={JSON.stringify(reference.kind)}
              >{reference.kind}</td>
              <td
                class="mono"
                title={reference.id}
                data-field={`references[${index}].id`}
                data-value={JSON.stringify(reference.id)}
              >{shortId(reference.id)}</td>
              <td
                class="mono"
                title={reference.hash}
                data-field={`references[${index}].hash`}
                data-value={JSON.stringify(reference.hash)}
              >{shortId(reference.hash)}</td>
              <td>
                {#if reference.pack}
                  <div class="row tight">
                    <a
                      href={`#/packs/${encodeURIComponent(reference.id)}`}
                      aria-label={`Open pack ${reference.pack.name} version ${reference.pack.version}`}
                      data-field={`references[${index}].pack.name`}
                      data-value={JSON.stringify(reference.pack.name)}
                      onclick={(event) => {
                        event.preventDefault();
                        openPack(reference);
                      }}
                    >
                      {reference.pack.name}
                    </a>
                    <span
                      class="badge"
                      data-field={`references[${index}].pack.state`}
                      data-value={JSON.stringify(reference.pack.state)}
                    >{reference.pack.state}</span>
                    <span
                      class="muted small"
                      data-field={`references[${index}].pack.version`}
                      data-value={JSON.stringify(reference.pack.version)}
                    >v{reference.pack.version}</span>
                    <span
                      class="muted small"
                      data-field={`references[${index}].pack.owner`}
                      data-value={JSON.stringify(reference.pack.owner)}
                    >{reference.pack.owner}</span>
                    <span
                      class="muted small"
                      data-field={`references[${index}].pack.kind`}
                      data-value={JSON.stringify(reference.pack.kind)}
                    >{reference.pack.kind}</span>
                  </div>
                {:else}
                  <span class="muted">—</span>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="muted small">
      Run <span class="mono" data-field="run_id" data-value={JSON.stringify(lineage.run_id)}>{shortId(lineage.run_id)}</span>
      · Recorded at
      <span data-field="recorded_at" data-value={JSON.stringify(lineage.recorded_at)}>{recordedAt(lineage.recorded_at)}</span>
    </p>
    <RawJson value={lineage} label="Raw lineage record" testId="run-lineage-raw" />
  {/if}
</section>
