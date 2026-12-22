<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { call, errorText } from "./api";
  import { optionValues } from "./contractOptions";
  import { METRIC_HEADLINE, metricDoc } from "./docs";
  import { formatInteger, formatPercent } from "./format";
  import { formatMetric } from "./dashboard";
  import StatTile from "./StatTile.svelte";
  import type { AnalysisMetric, RunAnalysis } from "./types";

  let { runId }: { runId: string } = $props();
  let analysis = $state<RunAnalysis | null>(null);
  let error = $state<string | null>(null);
  let loading = $state(true);
  let section = $state("summary");
  let definitionId = $state<string | null>(null);

  const SECTIONS = optionValues("run.analysis", "section").filter(
    (value) => value !== "summary",
  );

  const SECTION_LABELS: Record<string, string> = {
    trades: "Trade performance",
    returns: "Returns and profitability",
    risk: "Risk",
    risk_adjusted: "Risk-adjusted performance",
    benchmark: "Benchmark comparison",
    costs: "Execution and costs",
    statistics: "Statistical reliability",
    exposure: "Market exposure",
    regime: "Market regime",
    robustness: "Robustness",
  };

  const HEADLINE = METRIC_HEADLINE;

  $effect(() => {
    let live = true;
    analysis = null;
    error = null;
    loading = true;
    section = "summary";
    definitionId = null;
    void call<RunAnalysis>(`/runs/${encodeURIComponent(runId)}/analysis`)
      .then((value) => { if (live) analysis = value; })
      .catch((failure) => { if (live) error = errorText(failure); })
      .finally(() => { if (live) loading = false; });
    return () => { live = false; };
  });

  const visible = $derived(
    (analysis?.metrics ?? []).filter(
      (metric) => section !== "summary" && metric.section === section,
    ),
  );
  const unavailable = $derived(
    (analysis?.metrics ?? []).filter((metric) => metric.status !== "available"),
  );
  const showTable = $derived(section !== "summary");

  function metric(id: string): AnalysisMetric | undefined {
    return analysis?.metrics.find((item) => item.id === id);
  }

  function value(metric: AnalysisMetric): string {
    return formatMetric(metric);
  }

  function tone(metric: AnalysisMetric): "neutral" | "positive" | "negative" | "caution" | "info" | "cost" | "evaluation" {
    if (metric.status !== "available" || metric.value === null) return "neutral";
    if (metric.section === "risk_adjusted" || metric.section === "statistics" || metric.section === "benchmark") return "evaluation";
    if (metric.section === "costs") return "cost";
    if (metric.unit === "fraction" && metric.id.includes("drawdown")) return "negative";
    if (metric.direction === "higher") return metric.value >= 0 ? "positive" : "negative";
    if (metric.direction === "lower" && metric.id.includes("loss")) return "negative";
    return "info";
  }

  function headlineTone(id: string): "neutral" | "positive" | "negative" | "caution" | "info" | "evaluation" {
    const item = metric(id);
    if (item === undefined || item.value === null) return "neutral";
    if (id === "total_return" || id === "expectancy" || id === "expectancy_return") {
      return item.value > 0 ? "positive" : item.value < 0 ? "negative" : "neutral";
    }
    if (id === "max_drawdown" || id === "max_exposure_observed") return "caution";
    if (id === "sharpe_ratio" || id === "sortino_ratio" || id === "calmar_ratio") return "evaluation";
    return "info";
  }

  function headlineValue(id: string): string {
    const item = metric(id);
    return item === undefined ? "—" : value(item);
  }
</script>

<section class="stack" data-testid="run-analysis">
  <div class="row">
    <div class="stack tight">
      <h3>Research analysis</h3>
      <p class="muted small">
        Derived from the published run artifacts. The assumptions and every unavailable
        reason are recorded; the client never recomputes a metric.
      </p>
    </div>
    <span class="spacer"></span>
    <span class="badge evaluation">derived · not evidence</span>
    <PanelGuide panel="analysis" />
    {#if analysis}
      <label class="row tight">
        <span class="muted small">Section</span>
        <select bind:value={section} data-testid="analysis-section">
          <option value="summary">Summary</option>
          {#each SECTIONS as id (id)}<option value={id}>{SECTION_LABELS[id]}</option>{/each}
        </select>
      </label>
    {/if}
  </div>

  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {:else if loading}
    <div class="notice">Loading the derived analysis…</div>
  {:else if analysis}
    {#if !analysis.available}
      <div class="notice" data-testid="analysis-note">{analysis.note ?? "No analysis is available."}</div>
    {:else}
      <div class="grid kpis" data-testid="analysis-kpis">
        {#each HEADLINE as id (id)}
          <StatTile label={metricDoc(id).label} value={headlineValue(id)} tone={headlineTone(id)} hint={metric(id)?.status === "available" ? "published / derived" : metric(id)?.reason ?? "unavailable"} />
        {/each}
      </div>

      <div class="row meta">
        <span class="mono">period {analysis.period.from ?? "—"} → {analysis.period.to ?? "—"}</span>
        <span class="mono">{analysis.period.days} days · {analysis.period.observations} equity points</span>
        <span class="mono">risk-free {formatPercent(analysis.assumptions.risk_free_rate)}</span>
        <span class="mono">confidence {formatPercent(analysis.assumptions.confidence)}</span>
        <span class="mono">resamples {analysis.assumptions.bootstrap_resamples}</span>
        <span class="mono">seed {analysis.assumptions.seed}</span>
      </div>

      <div class="row family-nav" role="group" aria-label="Metric families">
        <button type="button" class:active={section === "summary"} onclick={() => (section = "summary")} data-testid="analysis-family-summary">Summary</button>
        {#each SECTIONS as id (id)}
          <button type="button" class:active={section === id} onclick={() => (section = id)} data-testid={`analysis-family-${id}`}>
            {SECTION_LABELS[id] ?? id}
          </button>
        {/each}
      </div>

      {#if unavailable.length > 0}
        <div class="notice warn" data-testid="analysis-unavailable-summary" role="status">
          <strong>{unavailable.length} unavailable {unavailable.length === 1 ? "measurement" : "measurements"}.</strong>
          <span class="muted small">
            {#each unavailable.slice(0, 5) as item, index (item.id)}
              {index > 0 ? " · " : " "}{metricDoc(item.id).label}: {item.reason ?? item.status}
            {/each}{#if unavailable.length > 5} · +{unavailable.length - 5} more{/if}
          </span>
        </div>
      {/if}

      {#if definitionId}
        <div class="card definition-card" data-testid="analysis-definition">
          <div class="row">
            <strong>{metricDoc(definitionId).label}</strong>
            <span class="spacer"></span>
            <button type="button" onclick={() => (definitionId = null)}>Close definition</button>
          </div>
          <p>{metricDoc(definitionId).definition}</p>
          <p class="mono small">{metricDoc(definitionId).formula}</p>
          <p class="muted small">
            {metricDoc(definitionId).unit} · direction {metricDoc(definitionId).direction} ·
            source {metricDoc(definitionId).source} · availability {metricDoc(definitionId).availability}
          </p>
        </div>
      {/if}

      {#if showTable}
      <div class="table-scroll">
        <table data-testid="analysis-table">
          <thead>
            <tr><th scope="col">Metric</th><th scope="col">Section</th><th scope="col" class="num">Value</th><th scope="col">Unit</th><th scope="col">Source</th><th scope="col">Status</th><th scope="col">Reason</th></tr>
          </thead>
          <tbody>
            {#each visible as item (item.id)}
              <tr>
                <th scope="row">
                  <span>{metricDoc(item.id).label}</span>
                  <small class="mono block">{item.id}</small>
                  <button
                    type="button"
                    class="definition-link"
                    data-testid={`analysis-definition-${item.id}`}
                    onclick={() => (definitionId = item.id)}
                  >
                    definition
                  </button>
                </th>
                <td>{SECTION_LABELS[item.section] ?? item.section}</td>
                <td class="num" class:positive={tone(item) === "positive"} class:negative={tone(item) === "negative"} class:cost={tone(item) === "cost"} class:evaluation={tone(item) === "evaluation"}>{value(item)}</td>
                <td>{item.unit}</td>
                <td>{item.source}</td>
                <td><span class="badge {item.status === "available" ? "positive" : "neutral"}">{item.status}</span></td>
                <td class="mono small">{item.reason ?? "—"}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      {:else}
        <div class="notice" data-testid="analysis-summary-note">Summary shows the headline, monthly and yearly returns, regimes, and robustness. Choose a section to inspect every metric row.</div>
      {/if}

      {#if section === "summary" || section === "returns"}
        <div class="grid two">
          <section class="card" data-testid="analysis-monthly">
            <div class="row"><h4>Monthly returns</h4><span class="spacer"></span><span class="badge">published portfolio metrics</span></div>
            <div class="table-scroll">
              <table>
                <thead><tr><th scope="col">Month</th><th scope="col" class="num">Return</th></tr></thead>
                <tbody>
                  {#each analysis.monthly_returns as month (month.year + "-" + month.month)}
                    <tr><th scope="row" class="mono">{month.year}-{String(month.month).padStart(2, "0")}</th><td class="num">{month.return_fraction === null ? "—" : formatPercent(month.return_fraction)}</td></tr>
                  {:else}
                    <tr><td colspan="2" class="muted">No monthly return is published.</td></tr>
                  {/each}
                </tbody>
              </table>
            </div>
          </section>
          <section class="card" data-testid="analysis-yearly">
            <div class="row"><h4>Yearly returns</h4><span class="spacer"></span><span class="badge">derived from the published equity</span></div>
            <div class="table-scroll">
              <table>
                <thead><tr><th scope="col">Year</th><th scope="col" class="num">Return</th></tr></thead>
                <tbody>
                  {#each analysis.yearly_returns as year (year.year)}
                    <tr><th scope="row" class="mono">{year.year}</th><td class="num">{year.return_fraction === null ? "—" : formatPercent(year.return_fraction)}</td></tr>
                  {:else}
                    <tr><td colspan="2" class="muted">No yearly return is published.</td></tr>
                  {/each}
                </tbody>
              </table>
            </div>
          </section>
        </div>
      {/if}

      {#if section === "summary" || section === "regime"}
        <section class="card" data-testid="analysis-regimes">
          <div class="row"><h4>Market regimes</h4><span class="spacer"></span><span class="badge evaluation">derived evaluation</span></div>
          <p class="muted small">A regime row exists only where the benchmark and strategy series overlap; a missing regime is reported as an unavailable metric, never as zero.</p>
          <div class="table-scroll">
            <table>
              <thead><tr><th scope="col">Regime</th><th scope="col" class="num">Days</th><th scope="col" class="num">Return</th><th scope="col" class="num">Trades</th><th scope="col" class="num">Win rate</th></tr></thead>
              <tbody>
                {#each analysis.regimes as row (row.regime)}
                  <tr>
                    <th scope="row">{row.regime.replaceAll("_", " ")}</th>
                    <td class="num">{formatInteger(row.days)}</td>
                    <td class="num">{row.return_fraction === null ? "—" : formatPercent(row.return_fraction)}</td>
                    <td class="num">{formatInteger(row.trades)}</td>
                    <td class="num">{row.win_rate === null ? "—" : formatPercent(row.win_rate)}</td>
                  </tr>
                {:else}
                  <tr><td colspan="5" class="muted">No regime is observed in this run.</td></tr>
                {/each}
              </tbody>
            </table>
          </div>
        </section>
      {/if}

      <details class="card">
        <summary><strong>Metric definitions</strong> <span class="muted small">what each row measures and how to read it</span></summary>
        <div class="defs">
          {#each visible as item (item.id)}
            <div class="def">
              <strong>{metricDoc(item.id).label}</strong>
              <span class="mono small">{item.id} · {item.unit} · {item.direction}</span>
              <p class="small">{metricDoc(item.id).definition}</p>
            </div>
          {/each}
        </div>
      </details>

      <section class="card" data-testid="analysis-checks">
        <div class="row"><h4>Robustness and process checks</h4><span class="spacer"></span><span class="muted small">recorded, computed, or explicitly unavailable</span></div>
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
  {:else}
    <div class="notice">No analysis is available.</div>
  {/if}
</section>

<style>
  select { min-width: 13rem; }
  .definition-link {
    background: transparent;
    border: 0;
    padding: 0;
    color: var(--accent-2);
    text-decoration: underline;
    font-size: var(--text-xs);
    justify-self: start;
  }
  .definition-card { gap: 0.45rem; }
  .kpis { grid-template-columns: repeat(auto-fit, minmax(9.5rem, 1fr)); }
  .meta { gap: 0.35rem 1rem; color: var(--muted); font-size: var(--text-xs); }
  th small { display: block; color: var(--muted); font-weight: 400; }
  td.positive { color: var(--positive); }
  td.negative { color: var(--negative); }
  td.cost { color: var(--cost); }
  td.evaluation { color: var(--evaluation); }
  .defs { display: grid; grid-template-columns: repeat(auto-fit, minmax(18rem, 1fr)); gap: 0.75rem; margin-top: 0.75rem; }
  .def { border-left: 2px solid var(--line-strong); padding-left: 0.65rem; display: grid; gap: 0.2rem; }
  .checks { display: grid; grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr)); gap: 0.35rem; margin-top: 0.75rem; }
  .check { display: grid; grid-template-columns: 1fr auto; gap: 0.15rem 0.5rem; border: 1px solid var(--line); padding: 0.55rem; }
  .check small { grid-column: 1 / -1; color: var(--muted); font-family: var(--mono); font-size: 0.7rem; }
  .check.pass { border-left: 3px solid var(--positive); }
  .check.warn { border-left: 3px solid var(--caution); }
  .block { display: block; }
  .family-nav { gap: var(--space-1); }
  .family-nav button { padding: var(--space-1) var(--space-2); font-size: var(--text-xs); }
  .family-nav button.active { border-color: var(--accent); color: var(--text); background: var(--surface-raised); }
</style>
