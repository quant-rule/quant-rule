<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { call, errorText } from "./api";
  import { formatDecimal, formatInteger, formatPercent } from "./format";
  import { METRIC_HEADLINE, metricDoc } from "./docs";
  import { navigate } from "./router.svelte";
  import DashboardCharts from "./DashboardCharts.svelte";
  import RunChart from "./RunChart.svelte";
  import StatTile from "./StatTile.svelte";
  import type { AnalysisMetric, RunAnalysis, RunSummary } from "./types";

  let runs = $state<RunSummary[]>([]);
  let selected = $state("");
  let analysis = $state<RunAnalysis | null>(null);
  let loading = $state(true);
  let error = $state<string | null>(null);
  let generation = 0;

  $effect(() => {
    const at = ++generation;
    loading = true;
    error = null;
    void call<RunSummary[]>("/runs?status=succeeded&limit=20")
      .then((rows) => {
        if (at !== generation) return;
        runs = rows;
        if (selected === "" && rows.length > 0) {
          selected = rows[0]?.run_id ?? "";
        }
      })
      .catch((failure) => {
        if (at === generation) error = errorText(failure);
      })
      .finally(() => {
        if (at === generation) loading = false;
      });
  });

  $effect(() => {
    const id = selected;
    if (id === "") {
      analysis = null;
      return;
    }
    const at = ++generation;
    void call<RunAnalysis>(`/runs/${encodeURIComponent(id)}/analysis`)
      .then((value) => {
        if (at === generation && selected === id) analysis = value;
      })
      .catch((failure) => {
        if (at === generation) error = errorText(failure);
      });
  });

  const HEADLINE = METRIC_HEADLINE;

  function metric(id: string): AnalysisMetric | undefined {
    return analysis?.metrics.find((item) => item.id === id);
  }

  function value(id: string): string {
    const item = metric(id);
    if (item === undefined || item.value === null) return "—";
    switch (item.unit) {
      case "fraction": return formatPercent(item.value);
      case "currency": return formatDecimal(item.value, 2);
      case "count": return formatInteger(item.value);
      default: return formatDecimal(item.value, 2);
    }
  }

  function tone(id: string): "neutral" | "positive" | "negative" | "caution" | "info" | "evaluation" {
    const item = metric(id);
    if (item === undefined || item.value === null) return "neutral";
    if (id === "total_return" || id === "expectancy" || id === "expectancy_return") {
      return item.value > 0 ? "positive" : item.value < 0 ? "negative" : "neutral";
    }
    if (id === "max_drawdown" || id === "max_exposure_observed") return "caution";
    if (id === "sharpe_ratio" || id === "sortino_ratio" || id === "calmar_ratio") return "evaluation";
    return "info";
  }

  function openTab(tab: string): void {
    if (selected !== "") navigate("runs", selected, new URLSearchParams({ tab }));
  }
</script>

<section class="stack" data-testid="dashboard">
  <div class="row">
    <div class="stack tight">
      <h2>Research dashboard</h2>
      <p class="muted small">Latest succeeded result, published metrics, derived evaluation, and the canonical chart export. The client displays; it never computes a metric.</p>
    </div>
    <span class="spacer"></span>
    <PanelGuide panel="dashboard" />
    <label class="row tight">
      <span class="muted small">Result</span>
      <select bind:value={selected} aria-label="Dashboard result" data-testid="dashboard-run-picker">
        {#if runs.length === 0}<option value="">No succeeded run</option>{/if}
        {#each runs as run (run.run_id)}
          <option value={run.run_id}>{run.run_id.slice(0, 16)} · {run.config_id.slice(0, 12)}</option>
        {/each}
      </select>
    </label>
    <button type="button" onclick={() => openTab("report")} disabled={selected === ""}>Open full report</button>
  </div>

  {#if error}<div class="notice error" role="alert">{error}</div>{/if}
  {#if loading && analysis === null}<div class="notice">Loading the latest result…</div>{/if}

  {#if analysis}
    {#if !analysis.available}
      <div class="notice">{analysis.note ?? "The run publishes no analysis."}</div>
    {:else}
      <div class="grid kpis" data-testid="dashboard-kpis">
        {#each HEADLINE as id (id)}
          <StatTile
            label={metricDoc(id).label}
            value={value(id)}
            tone={tone(id)}
            hint={metric(id)?.status === "available" ? metricDoc(id).definition : metric(id)?.reason ?? "unavailable"}
          />
        {/each}
      </div>

      <div class="grid two">
        <section class="card">
          <div class="row"><h3>Equity and drawdown</h3><span class="spacer"></span><span class="badge">published series</span></div>
          <RunChart runId={selected} />
        </section>
        <section class="card views-card">
          <div class="row"><h3>Open the record</h3><span class="spacer"></span><span class="mono small">{selected.slice(0, 24)}…</span></div>
          <p class="muted small">The dashboard is the summary. The full record keeps the published report separate from the derived analysis and the canonical chart export.</p>
          <div class="view-links">
            <button type="button" onclick={() => openTab("report")}>Report</button>
            <button type="button" onclick={() => openTab("analysis")}>Analysis</button>
            <button type="button" onclick={() => openTab("charts")}>Charts</button>
            <button type="button" onclick={() => openTab("trades")}>Trades</button>
            <button type="button" onclick={() => openTab("equity")}>Equity</button>
            <button type="button" onclick={() => openTab("compare")}>Compare</button>
          </div>
          <div class="assumptions">
            <div><span>Period</span><strong class="mono">{(analysis.period.from ?? "—").slice(0, 10)} → {(analysis.period.to ?? "—").slice(0, 10)}</strong></div>
            <div><span>Observations</span><strong class="mono">{analysis.period.observations}</strong></div>
            <div><span>Seed</span><strong class="mono">{analysis.assumptions.seed}</strong></div>
            <div><span>Confidence</span><strong class="mono">{formatPercent(analysis.assumptions.confidence)}</strong></div>
          </div>
        </section>
      </div>

      <DashboardCharts runId={selected} />

      <div class="grid two" data-testid="dashboard-risk-statistics">
        {#each [["risk", "Risk"], ["statistics", "Statistical reliability"]] as [sectionId, title] (sectionId)}
          <section class="card">
            <div class="row"><h3>{title}</h3><span class="spacer"></span><span class="badge evaluation">derived</span></div>
            <div class="summary-rows">
              {#each analysis.metrics.filter((item) => item.section === sectionId).slice(0, 8) as item (item.id)}
                <div class="summary-row">
                  <span>{metricDoc(item.id).label}</span>
                  <strong class="mono" class:positive={tone(item.id) === "positive"} class:negative={tone(item.id) === "negative"}>{value(item.id)}</strong>
                  <small class="muted">{item.status === "available" ? metricDoc(item.id).definition : item.reason ?? item.status}</small>
                </div>
              {:else}
                <p class="muted small">The analysis publishes no {title.toLowerCase()} rows for this run.</p>
              {/each}
            </div>
          </section>
        {/each}
      </div>

      <section class="card" data-testid="dashboard-monthly">
        <div class="row"><h3>Monthly returns</h3><span class="spacer"></span><span class="badge">published portfolio metrics</span></div>
        <div class="month-grid">
          {#each analysis.monthly_returns as month (month.year + "-" + month.month)}
            <div class="month" class:positive={(month.return_fraction ?? 0) > 0} class:negative={(month.return_fraction ?? 0) < 0}>
              <span class="mono xs">{month.year}-{String(month.month).padStart(2, "0")}</span>
              <strong class="mono">{month.return_fraction === null ? "—" : formatPercent(month.return_fraction)}</strong>
            </div>
          {:else}
            <p class="muted small">The run published no monthly returns.</p>
          {/each}
        </div>
      </section>

      <section class="card">
        <div class="row"><h3>Robustness checklist</h3><span class="muted small">derived evaluation · not evidence</span></div>
        <div class="checks">
          {#each analysis.checks as check (check.id)}
            <div class="check" class:pass={check.status === "pass"} class:warn={check.status === "not_recorded" || check.status === "unavailable"}>
              <strong class="mono">{check.id.replaceAll("_", " ")}</strong>
              <span>{check.status}</span>
              <small>{check.reason ?? "—"}</small>
            </div>
          {/each}
        </div>
      </section>
    {/if}
  {:else if !loading}
    <div class="notice">No succeeded result is available. Upload a dataset, submit a configuration, and return here.</div>
  {/if}
</section>

<style>
  section { max-width: 92rem; }
  .kpis { grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr)); }
  select { min-width: 18rem; }
  .checks { display: grid; grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr)); gap: 0.35rem; }
  .view-links { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.35rem; }
  .view-links button { text-align: left; }
  .assumptions { display: grid; grid-template-columns: repeat(2, 1fr); gap: 0.45rem; border-top: 1px solid var(--line); padding-top: 0.6rem; }
  .assumptions div { display: grid; gap: 0.1rem; }
  .month-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(8rem, 1fr)); gap: 0.35rem; margin-top: 0.65rem; }
  .month { display: grid; gap: 0.15rem; border: 1px solid var(--line); padding: 0.45rem; border-left: 3px solid var(--line-strong); }
  .month.positive { border-left-color: var(--positive); }
  .month.negative { border-left-color: var(--negative); }
  .month.positive strong { color: var(--positive); }
  .month.negative strong { color: var(--negative); }
  .assumptions span { color: var(--muted); font-size: var(--text-xs); text-transform: uppercase; letter-spacing: 0.05em; }
  .check { display: grid; grid-template-columns: 1fr auto; gap: 0.15rem 0.5rem; border: 1px solid var(--line); padding: 0.55rem; }
  .check small { grid-column: 1 / -1; color: var(--muted); font-family: var(--mono); font-size: 0.7rem; }
  .check.pass { border-left: 3px solid var(--positive); }
  .check.warn { border-left: 3px solid var(--caution); }
  .summary-rows { display: grid; gap: 0.35rem; margin-top: 0.5rem; }
  .summary-row { display: grid; grid-template-columns: 1fr auto; gap: 0.1rem 0.75rem; border-bottom: 1px solid var(--line); padding-bottom: 0.3rem; }
  .summary-row small { grid-column: 1 / -1; }
</style>
