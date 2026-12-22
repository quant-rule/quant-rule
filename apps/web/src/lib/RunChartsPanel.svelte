<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { call, errorText, fetchBytes } from "./api";
  import { CHART_DOCS } from "./docs";
  import type { RunChartManifest, RunChartRef } from "./types";

  let { runId }: { runId: string } = $props();
  let manifest = $state<RunChartManifest | null>(null);
  let error = $state<string | null>(null);
  let loading = $state(true);
  let section = $state("all");
  let urls = $state<Record<string, string>>({});
  let imageErrors = $state<Record<string, string>>({});
  let downloadError = $state<string | null>(null);
  let generation = 0;

  const sections = $derived([...new Set((manifest?.charts ?? []).map((chart) => chart.section))]);

  $effect(() => {
    const id = runId;
    const at = ++generation;
    manifest = null;
    error = null;
    loading = true;
    section = "all";
    urls = {};
    imageErrors = {};
    const created: Record<string, string> = {};
    const failed: Record<string, string> = {};
    void call<RunChartManifest>(`/runs/${encodeURIComponent(id)}/charts`)
      .then((value) => {
        if (at !== generation) return;
        manifest = value;
        void loadImages(id, value.charts, at, created, failed);
      })
      .catch((failure) => {
        if (at === generation) error = errorText(failure);
      })
      .finally(() => {
        if (at === generation) loading = false;
      });
    return () => {
      generation += 1;
      for (const url of Object.values(created)) URL.revokeObjectURL(url);
    };
  });

  async function loadImages(
    id: string,
    charts: RunChartRef[],
    at: number,
    created: Record<string, string>,
    failed: Record<string, string>,
  ): Promise<void> {
    for (const chart of charts) {
      if (!chart.available) continue;
      try {
        const bytes = await fetchBytes(`/runs/${encodeURIComponent(id)}/charts/${chart.id}`);
        if (at !== generation) return;
        created[chart.id] = URL.createObjectURL(new Blob([bytes], { type: "image/svg+xml" }));
      } catch (failure) {
        if (at !== generation) return;
        failed[chart.id] = errorText(failure);
      }
    }
    if (at === generation) {
      urls = created;
      imageErrors = failed;
    }
  }

  function doc(id: string) {
    return CHART_DOCS.find((chart) => chart.id === id);
  }

  /** The existing CLI commands that expose the published values behind a chart. */
  function sourceCommands(chart: RunChartRef): string {
    const section = chart.section;
    if (section === "trades") {
      return `quantrule run trades ${runId} · quantrule run charts ${runId} <directory>`;
    }
    if (section === "costs") {
      return `quantrule run analysis ${runId} --section costs · quantrule run charts ${runId} <directory>`;
    }
    if (section === "returns" && (chart.id === "equity" || chart.id === "drawdown")) {
      return `quantrule run equity ${runId} · quantrule run charts ${runId} <directory>`;
    }
    return `quantrule run analysis ${runId} --section ${section} · quantrule run charts ${runId} <directory>`;
  }

  function save(bytes: ArrayBuffer, name: string): void {
    const url = URL.createObjectURL(new Blob([bytes], { type: "application/zip" }));
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = name;
    anchor.click();
    URL.revokeObjectURL(url);
  }

  async function downloadAll(): Promise<void> {
    downloadError = null;
    try {
      const bytes = await fetchBytes(`/runs/${encodeURIComponent(runId)}/charts.zip`);
      save(bytes, `run-${runId.slice(0, 16)}-charts.zip`);
    } catch (failure) {
      downloadError = errorText(failure);
    }
  }

  function downloadOne(id: string): void {
    const anchor = document.createElement("a");
    anchor.href = urls[id] ?? "";
    anchor.download = `${id}.svg`;
    if (anchor.href !== "") anchor.click();
  }
</script>

<section class="stack" data-testid="run-charts">
  <div class="row">
    <div class="stack tight">
      <h3>Chart export</h3>
      <p class="muted small">Deterministic dark SVGs over the published run artifacts. Download one chart or the whole folder archive.</p>
    </div>
    <span class="spacer"></span>
    <span class="badge evaluation">presentation · not evidence</span>
    <PanelGuide panel="charts" />
    {#if manifest?.available}
      <label class="row tight">
        <span class="muted small">Section</span>
        <select bind:value={section} data-testid="charts-section">
          <option value="all">All sections</option>
          {#each sections as id (id)}<option value={id}>{id.replaceAll("_", " ")}</option>{/each}
        </select>
      </label>
      <button type="button" data-testid="charts-download-all" onclick={() => void downloadAll()}>Download all (.zip)</button>
    {/if}
  </div>

  {#if error}<div class="notice error" role="alert">{error}</div>{/if}
  {#if downloadError}<div class="notice error" role="alert">{downloadError}</div>{/if}
  {#if loading && manifest === null}<div class="notice">Loading the chart manifest…</div>{/if}

  {#if manifest}
    {#if !manifest.available}
      <div class="notice">{manifest.note ?? "No charts are available."}</div>
    {:else}
      <div class="grid charts">
        {#each manifest.charts as chart (chart.id)}
          {#if (section === "all" || chart.section === section) && chart.available}
            <section class="card chart-card" data-testid={`chart-${chart.id}`}>
              <div class="row">
                <div class="stack tight">
                  <h4>{doc(chart.id)?.title ?? chart.id}</h4>
                  <span class="mono small">{chart.id} · {chart.section}</span>
                </div>
                <span class="spacer"></span>
                <button type="button" onclick={() => downloadOne(chart.id)} disabled={urls[chart.id] === undefined}>SVG</button>
              </div>
              {#if urls[chart.id]}
                <img src={urls[chart.id]} alt={`${doc(chart.id)?.title ?? chart.id} for run ${runId}`} loading="lazy" />
              {:else if imageErrors[chart.id]}
                <div class="notice error small" role="alert">{imageErrors[chart.id]}</div>
              {:else}
                <div class="notice small">Rendering…</div>
              {/if}
              <p class="muted small">{doc(chart.id)?.definition ?? "Deterministic chart export."}</p>
              <p class="muted small"><strong>Read:</strong> {doc(chart.id)?.how_to_read ?? "Presentation only."}</p>
              <p class="muted small"><strong>Source:</strong> {doc(chart.id)?.source ?? "published run artifacts"}</p>
              <p class="muted small" data-testid={`chart-source-${chart.id}`}>
                <strong>CLI source:</strong> <span class="mono">{sourceCommands(chart)}</span>
              </p>
            </section>
          {:else if section === "all" && !chart.available}
            <section class="card chart-card unavailable">
              <div class="row"><h4>{doc(chart.id)?.title ?? chart.id}</h4><span class="spacer"></span><span class="badge neutral">unavailable</span></div>
              <p class="muted small">{chart.reason ?? "No published data."}</p>
            </section>
          {/if}
        {/each}
      </div>
    {/if}
  {/if}
</section>

<style>
  select { min-width: 12rem; }
  .charts { grid-template-columns: repeat(auto-fit, minmax(28rem, 1fr)); align-items: start; }
  .chart-card { gap: 0.6rem; min-width: 0; overflow-x: auto; }
  .chart-card img { display: block; width: 100%; height: auto; border: 1px solid var(--line); background: var(--chart-surface); }
  .chart-card.unavailable { border-style: dashed; }
  @media (max-width: 760px) {
    .charts { grid-template-columns: 1fr; }
    .chart-card img { min-width: 32rem; }
  }
</style>
