<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { call, errorText } from "./api";
  import { connection } from "./connection.svelte";
  import { connectionUsable } from "./connection";
  import { formatField, formatPercent } from "./format";
  import { metricDoc } from "./docs";
  import { VIEWS } from "./generated/contract";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { navigate } from "./router.svelte";
  import DashboardCharts from "./DashboardCharts.svelte";
  import DashboardMetrics from "./DashboardMetrics.svelte";
  import RunChart from "./RunChart.svelte";
  import RunContextStrip from "./RunContextStrip.svelte";
  import {
    buildRunContext,
    formatMetric,
    metricById,
    metricTone,
  } from "./dashboard";
  import type {
    ConfigDetail,
    RunAnalysis,
    RunDetail,
    RunReport,
    RunSummary,
  } from "./types";

  let runs = $state<RunSummary[]>([]);
  let selected = $state("");
  let analysis = $state<RunAnalysis | null>(null);
  let detail = $state<RunDetail | null>(null);
  let config = $state<ConfigDetail | null>(null);
  let report = $state<RunReport | null>(null);
  let loadingRuns = $state(true);
  let runsError = $state<string | null>(null);
  let loadingAnalysis = $state(false);
  let analysisError = $state<string | null>(null);
  let contextLoading = $state(false);
  let contextError = $state<string | null>(null);
  let reloadNonce = $state(0);
  let runsGeneration = 0;
  let generation = 0;
  let contextGeneration = 0;
  let seenScope = "";

  function loadRuns(): void {
    if (!connectionUsable(connection().state)) {
      return;
    }
    const requestedProfile = profiles().active;
    const requestedRevision = scopeRevision();
    const at = ++runsGeneration;
    const current = () =>
      at === runsGeneration &&
      requestedProfile === profiles().active &&
      requestedRevision === scopeRevision() &&
      connectionUsable(connection().state);
    loadingRuns = true;
    runsError = null;
    void call<RunSummary[]>("/runs?status=succeeded&limit=20")
      .then((rows) => {
        if (!current()) return;
        runs = rows;
        if (selected === "" && rows.length > 0) {
          selected = rows[0]?.run_id ?? "";
        }
      })
      .catch((failure) => {
        if (current()) runsError = errorText(failure);
      })
      .finally(() => {
        if (current()) loadingRuns = false;
      });
  }

  // A profile switch or a lost gateway clears every local value and bumps the
  // generation before a read for the new scope can start.
  $effect(() => {
    const profile = profiles().active;
    const revision = scopeRevision();
    const state = connection().state;
    const key = `${profile}:${revision}:${state}`;
    if (key === seenScope) {
      return;
    }
    seenScope = key;
    runsGeneration += 1;
    generation += 1;
    contextGeneration += 1;
    runs = [];
    selected = "";
    analysis = null;
    detail = null;
    config = null;
    report = null;
    runsError = null;
    analysisError = null;
    contextError = null;
    loadingRuns = false;
    loadingAnalysis = false;
    contextLoading = false;
    if (connectionUsable(state)) {
      loadRuns();
    }
  });

  function loadContext(
    id: string,
    summary: RunSummary | undefined,
    runAt: number,
    contextAt: number,
  ): void {
    const requestedProfile = profiles().active;
    const requestedRevision = scopeRevision();
    const current = () =>
      runAt === generation &&
      contextAt === contextGeneration &&
      requestedProfile === profiles().active &&
      requestedRevision === scopeRevision() &&
      connectionUsable(connection().state);
    contextLoading = true;
    contextError = null;
    const failures: string[] = [];
    const detailRead = call<RunDetail>(`/runs/${encodeURIComponent(id)}`)
      .then((value) => {
        if (current()) detail = value;
      })
      .catch((failure) => {
        failures.push(errorText(failure));
      });
    const configId = summary?.config_id ?? "";
    const configRead =
      configId === ""
        ? Promise.resolve()
        : call<ConfigDetail>(`/catalog/configs/${encodeURIComponent(configId)}`)
            .then((value) => {
              if (current()) config = value;
            })
            .catch((failure) => {
              failures.push(errorText(failure));
            });
    const reportRead = call<RunReport>(`/runs/${encodeURIComponent(id)}/report`)
      .then((value) => {
        if (current()) report = value;
      })
      .catch(() => {
        // Cost context is optional; the analysis metrics remain visible without it.
      });
    void Promise.all([detailRead, configRead, reportRead]).finally(() => {
      if (!current()) return;
      contextLoading = false;
      contextError = failures.length > 0 ? [...new Set(failures)].join("; ") : null;
    });
  }

  $effect(() => {
    const id = selected;
    reloadNonce;
    const requestedProfile = profiles().active;
    const requestedRevision = scopeRevision();
    const state = connection().state;
    const runAt = ++generation;
    const contextAt = ++contextGeneration;
    const current = () =>
      runAt === generation &&
      requestedProfile === profiles().active &&
      requestedRevision === scopeRevision() &&
      connectionUsable(connection().state);
    analysis = null;
    detail = null;
    config = null;
    report = null;
    analysisError = null;
    contextError = null;
    if (id === "" || !connectionUsable(state)) {
      loadingAnalysis = false;
      contextLoading = false;
      return;
    }
    loadingAnalysis = true;
    const summary = runs.find((item) => item.run_id === id);
    void call<RunAnalysis>(`/runs/${encodeURIComponent(id)}/analysis`)
      .then((value) => {
        if (current()) analysis = value;
      })
      .catch((failure) => {
        if (current()) analysisError = errorText(failure);
      })
      .finally(() => {
        if (current()) loadingAnalysis = false;
      });
    loadContext(id, summary, runAt, contextAt);
  });

  const selectedRun = $derived(runs.find((item) => item.run_id === selected));
  const context = $derived(
    buildRunContext({
      runId: selected,
      status: selectedRun?.status ?? analysis?.status ?? "—",
      configId: selectedRun?.config_id ?? "",
      dataVersion: selectedRun?.data_version ?? "not published",
      detail,
      analysis,
      config,
    }),
  );
  const headlineIds = ["total_return", "max_drawdown"] as const;
  const publishedCosts = $derived.by(() => {
    const metrics = report?.available === true ? report.metrics : null;
    if (metrics === null) return "not published in this view";
    const rows = [
      ["execution_fees", "fees"],
      ["commission", "commission"],
      ["funding_paid", "funding paid"],
      ["funding_received", "funding received"],
    ] as const;
    return rows
      .map(([key, label]) => {
        const field = VIEWS.RunMetrics.fields.find((item) => item.name === key);
        const value = metrics[key];
        return `${label} ${field === undefined ? String(value ?? "—") : formatField(field, value)}`;
      })
      .join(" · ");
  });
  const RISK_STAT_SECTIONS = [
    ["risk", "Risk"],
    ["statistics", "Statistical reliability"],
  ] as const;

  function retryContext(): void {
    if (selected === "") return;
    const contextAt = ++contextGeneration;
    loadContext(selected, selectedRun, generation, contextAt);
  }

  function openTab(tab: string): void {
    if (selected !== "") navigate("runs", selected, new URLSearchParams({ tab }));
  }

  function metricValue(id: string): string {
    return formatMetric(metricById(analysis, id));
  }

  function metricReason(id: string): string {
    const item = metricById(analysis, id);
    if (item === undefined) return "The analysis publishes no row for this metric.";
    if (item.status !== "available") {
      return `${item.status.replaceAll("_", " ")} · ${item.reason ?? "no reason published"}`;
    }
    return item.source;
  }

  function metricValueForItem(item: { id: string }): string {
    return metricValue(item.id);
  }

  function monthlyTone(returnFraction: number | null): string {
    if (returnFraction === null) return "neutral";
    return returnFraction > 0 ? "positive" : returnFraction < 0 ? "negative" : "neutral";
  }
</script>

<section class="stack dashboard" data-testid="dashboard">
  <div class="row dashboard-head">
    <div class="stack tight">
      <h2>Research dashboard</h2>
      <p class="muted small">
        Research context first, paired performance and risk, grouped published metrics,
        and the canonical evidence. The client displays; it never computes a metric.
      </p>
    </div>
    <span class="spacer"></span>
    <PanelGuide panel="dashboard" />
    <label class="row tight result-picker">
      <span class="muted small">Result</span>
      <select bind:value={selected} aria-label="Dashboard result" data-testid="dashboard-run-picker">
        {#if runs.length === 0}<option value="">No succeeded run</option>{/if}
        {#each runs as run (run.run_id)}
          <option value={run.run_id}>{run.run_id.slice(0, 16)} · {run.config_id.slice(0, 12)}</option>
        {/each}
      </select>
    </label>
    <button type="button" data-testid="dashboard-open-report" onclick={() => openTab("report")} disabled={selected === ""}>
      Open full report
    </button>
  </div>

  {#if runsError}
    <div class="notice error" role="alert" data-testid="dashboard-runs-error">
      {runsError}
      <button type="button" data-testid="dashboard-runs-retry" onclick={loadRuns}>Retry results</button>
    </div>
  {/if}
  {#if loadingRuns && runs.length === 0}
    <div class="notice" role="status">Loading succeeded results…</div>
  {/if}
  {#if loadingAnalysis && analysis === null}
    <div class="notice" role="status" data-testid="dashboard-loading">Loading the latest result…</div>
  {/if}
  {#if analysisError}
    <div class="notice error" role="alert" data-testid="dashboard-analysis-error">
      {analysisError}
      <button type="button" data-testid="dashboard-analysis-retry" onclick={() => (reloadNonce += 1)}>Retry analysis</button>
    </div>
  {/if}

  {#if analysis}
    {#if !analysis.available}
      <div class="notice" data-testid="dashboard-unavailable">
        {analysis.note ?? "The run publishes no analysis."}
      </div>
    {:else}
      <RunContextStrip
        {context}
        title="01 · Research context"
        loading={contextLoading}
        error={contextError}
        onRetry={retryContext}
      />

      <section class="dashboard-section" aria-labelledby="dashboard-performance-title">
        <div class="section-head">
          <h3 id="dashboard-performance-title">02 · Performance and risk</h3>
          <span class="spacer"></span>
          <span class="badge evaluation">derived · not evidence</span>
        </div>
        <div class="headline-grid">
          {#each headlineIds as id (id)}
            {@const item = metricById(analysis, id)}
            {@const doc = metricDoc(id)}
            <article class="headline card" data-testid={`dashboard-headline-${id}`}>
              <div class="row">
                <span class="muted small headline-label">{doc.label}</span>
                <span class="spacer"></span>
                <span class="badge neutral">{metricReason(id)}</span>
              </div>
              <strong class="mono headline-value {metricTone(id, item)}">{metricValue(id)}</strong>
              <details class="definition">
                <summary>Definition</summary>
                <p class="small">{doc.definition}</p>
                <p class="mono xs">{doc.formula}</p>
                <p class="muted xs">unit {doc.unit} · direction {doc.direction} · source {doc.source}</p>
              </details>
            </article>
          {/each}
        </div>
        <div class="decision-band" data-testid="dashboard-decision-band">
          <span><strong>Period</strong> <span class="mono">{context.period}</span></span>
          <span><strong>Sample</strong> <span class="mono">{context.sample}</span></span>
          <span><strong>Cost assumptions</strong> <span class="mono">{publishedCosts}</span></span>
          <span class="muted small">Assumptions: <span class="mono">{context.assumptionSummary}</span></span>
        </div>
      </section>

      <div class="dashboard-section">
        <DashboardMetrics {analysis} />
      </div>

      <section class="dashboard-section" aria-labelledby="dashboard-evidence-title">
        <div class="section-head">
          <h3 id="dashboard-evidence-title">04 · Analytical evidence</h3>
          <span class="spacer"></span>
          <span class="badge">presentation · not evidence</span>
        </div>

        <div class="grid evidence-top">
          <section class="card" aria-labelledby="dashboard-equity-title">
            <div class="row">
              <h4 id="dashboard-equity-title">Equity and drawdown</h4>
              <span class="spacer"></span>
              <span class="badge">published series</span>
            </div>
            <RunChart runId={selected} />
          </section>

          <section class="card" data-testid="dashboard-monthly" aria-labelledby="dashboard-monthly-title">
            <div class="row">
              <h4 id="dashboard-monthly-title">Monthly returns</h4>
              <span class="spacer"></span>
              <span class="badge">published portfolio metrics</span>
            </div>
            <div class="month-grid">
              {#each analysis.monthly_returns as month (month.year + "-" + month.month)}
                {@const tone = monthlyTone(month.return_fraction)}
                <div class="month {tone}">
                  <span class="mono xs">{month.year}-{String(month.month).padStart(2, "0")}</span>
                  <strong class="mono">
                    {month.return_fraction === null ? "—" : formatPercent(month.return_fraction)}
                  </strong>
                  {#if month.return_fraction === null}
                    <small class="muted xs" data-testid="dashboard-month-unavailable">not published</small>
                  {/if}
                </div>
              {:else}
                <p class="muted small">The run published no monthly returns.</p>
              {/each}
            </div>
          </section>
        </div>

        <DashboardCharts runId={selected} />

        <div class="grid two" data-testid="dashboard-risk-statistics">
          {#each RISK_STAT_SECTIONS as [sectionId, title] (sectionId)}
            <section class="card" aria-labelledby={`dashboard-section-${sectionId}`}>
              <div class="row">
                <h4 id={`dashboard-section-${sectionId}`}>{title}</h4>
                <span class="spacer"></span>
                <span class="badge evaluation">derived</span>
              </div>
              <div class="summary-rows">
                {#each analysis.metrics.filter((item) => item.section === sectionId).slice(0, 8) as item (item.id)}
                  <div class="summary-row">
                    <span>{metricDoc(item.id).label}</span>
                    <strong class="mono metric-value {metricTone(item.id, item)}">{metricValueForItem(item)}</strong>
                    <small class="muted">
                      {item.status === "available" ? metricDoc(item.id).definition : item.reason ?? item.status}
                    </small>
                  </div>
                {:else}
                  <p class="muted small">The analysis publishes no {title.toLowerCase()} rows for this run.</p>
                {/each}
              </div>
            </section>
          {/each}
        </div>

        <section class="card" data-testid="dashboard-robustness" aria-labelledby="dashboard-robustness-title">
          <div class="row">
            <h4 id="dashboard-robustness-title">Robustness checklist</h4>
            <span class="spacer"></span>
            <span class="muted small">derived evaluation · not evidence</span>
          </div>
          <div class="checks">
            {#each analysis.checks as check (check.id)}
              <div class="check" class:pass={check.status === "pass"} class:warn={check.status === "not_recorded" || check.status === "unavailable"}>
                <strong class="mono">{check.id.replaceAll("_", " ")}</strong>
                <span>{check.status}</span>
                <small>{check.reason ?? "—"}</small>
              </div>
            {:else}
              <p class="muted small">The analysis publishes no robustness checks for this run.</p>
            {/each}
          </div>
        </section>
      </section>

      <section class="dashboard-section" aria-labelledby="dashboard-investigate-title">
        <div class="section-head">
          <h3 id="dashboard-investigate-title">05 · Investigate the evidence</h3>
        </div>
        <p class="muted small">
          The dashboard is the summary. The full record keeps the published report separate
          from the derived analysis and the canonical chart export.
        </p>
        <div class="view-links">
          {#each [
            ["report", "Report", "published portfolio metrics"],
            ["analysis", "Analysis", "derived metrics and assumptions"],
            ["charts", "Charts", "canonical dark SVG export"],
            ["trades", "Trades", "closed trades and costs"],
            ["equity", "Equity", "published equity series"],
            ["compare", "Compare", "run-to-run deltas"],
          ] as [tab, label, detail] (tab)}
            <button type="button" onclick={() => openTab(tab)} data-testid={`dashboard-action-${tab}`}>
              <span>{label}</span>
              <small class="muted">{detail}</small>
            </button>
          {/each}
        </div>
      </section>
    {/if}
  {:else if !loadingRuns && !loadingAnalysis && runs.length === 0 && runsError === null}
    <div class="notice" data-testid="dashboard-empty">
      No succeeded result is available. Upload a dataset, submit a configuration, and return here.
    </div>
  {/if}
</section>

<style>
  .dashboard { max-width: 92rem; }
  .result-picker { min-width: 0; max-width: 100%; }
  .result-picker select { width: min(26rem, 100%); max-width: 100%; }
  .dashboard-section { display: grid; gap: var(--space-3); min-width: 0; }
  .headline-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3);
  }
  .headline { gap: var(--space-2); }
  .headline-label { text-transform: uppercase; letter-spacing: 0.06em; }
  .headline-value { font-size: var(--text-3xl); line-height: 1.1; }
  .headline-value.positive { color: var(--positive); }
  .headline-value.negative { color: var(--negative); }
  .headline-value.caution { color: var(--caution); }
  .headline-value.evaluation { color: var(--evaluation); }
  .headline-value.info { color: var(--info); }
  .definition summary { cursor: pointer; color: var(--muted); font-size: var(--text-xs); width: fit-content; }
  .definition p { margin: 0.25rem 0 0; }
  .decision-band {
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem 1rem;
    border: 1px solid var(--line);
    background: var(--surface-raised);
    padding: var(--space-2) var(--space-3);
    font-size: var(--text-sm);
  }
  .decision-band > span { min-width: 0; overflow-wrap: anywhere; }
  .evidence-top { grid-template-columns: minmax(0, 3fr) minmax(min(100%, 20rem), 2fr); align-items: start; }
  .month-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 7.5rem), 1fr));
    gap: var(--space-1);
  }
  .month {
    display: grid;
    gap: 0.15rem;
    border: 1px solid var(--line);
    padding: var(--space-2);
    border-left: 3px solid var(--line-strong);
    min-width: 0;
  }
  .month.positive { border-left-color: var(--positive); }
  .month.negative { border-left-color: var(--negative); }
  .month.positive strong { color: var(--positive); }
  .month.negative strong { color: var(--negative); }
  .checks {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 16rem), 1fr));
    gap: 0.35rem;
  }
  .check {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0.15rem 0.5rem;
    border: 1px solid var(--line);
    padding: 0.55rem;
    min-width: 0;
  }
  .check small { grid-column: 1 / -1; color: var(--muted); font-family: var(--mono); font-size: 0.7rem; }
  .check.pass { border-left: 3px solid var(--positive); }
  .check.warn { border-left: 3px solid var(--caution); }
  .summary-rows { display: grid; gap: 0.35rem; margin-top: 0.5rem; }
  .summary-row {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0.1rem 0.75rem;
    border-bottom: 1px solid var(--line);
    padding-bottom: 0.3rem;
  }
  .summary-row small { grid-column: 1 / -1; }
  .summary-row .metric-value.positive { color: var(--positive); }
  .summary-row .metric-value.negative { color: var(--negative); }
  .summary-row .metric-value.caution { color: var(--caution); }
  .summary-row .metric-value.evaluation { color: var(--evaluation); }
  .summary-row .metric-value.info { color: var(--info); }
  .view-links {
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: 0.35rem;
  }
  .view-links button {
    display: grid;
    gap: 0.15rem;
    text-align: left;
    align-content: start;
    min-width: 0;
  }
  @media (max-width: 1100px) {
    .view-links { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  }
  @media (max-width: 900px) {
    .evidence-top { grid-template-columns: 1fr; }
  }
  @media (max-width: 640px) {
    .headline-grid { grid-template-columns: 1fr; }
    .view-links { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .dashboard-head > button, .result-picker { width: 100%; }
    .result-picker select { width: 100%; }
  }
</style>
