<script lang="ts">
  /**
   * The Research Desk workflow strip.
   *
   * It is a presentation-only orientation map across the existing research
   * workflow. Every state is derived from fields already published by the
   * server's overview read model; when a count is not published here the step
   * stays an open navigation entry rather than inventing readiness.
   */
  import { navigate } from "./router.svelte";
  import type { Overview } from "./overview";

  let { data }: { data: Overview } = $props();

  interface Step {
    readonly id: string;
    readonly number: string;
    readonly label: string;
    readonly state: string;
    readonly tone: string;
    readonly detail: string;
    readonly action: string;
    readonly go: () => void;
  }

  const steps = $derived.by<Step[]>(() => {
    const counts = data.counts;
    const failed = [
      ...data.active_runs,
      ...data.recent_results,
    ].filter((run) => run.status === "failed").length;
    return [
      {
        id: "data",
        number: "01",
        label: "Data readiness",
        state: counts.datasets > 0 ? "ready" : "waiting",
        tone: counts.datasets > 0 ? "ok" : "neutral",
        detail: `${counts.datasets} ${counts.datasets === 1 ? "dataset" : "datasets"} published`,
        action: "Open datasets",
        go: () => navigate("datasets"),
      },
      {
        id: "design",
        number: "02",
        label: "Research design",
        state: "open",
        tone: "neutral",
        detail: "Configurations, packs and signals",
        action: "Open configs",
        go: () => navigate("configs"),
      },
      {
        id: "diagnostics",
        number: "03",
        label: "Diagnostics",
        state: "on demand",
        tone: "neutral",
        detail: "Data → Model → Strategy → Portfolio",
        action: "Open diagnostics",
        go: () => navigate("workbench"),
      },
      {
        id: "backtest",
        number: "04",
        label: "Backtest",
        state: failed > 0 ? "failed" : counts.active_runs > 0 ? "running" : counts.recent_results > 0 ? "published" : "waiting",
        tone: failed > 0 ? "error" : counts.active_runs > 0 ? "info" : counts.recent_results > 0 ? "ok" : "neutral",
        detail: `${counts.active_runs} active · ${counts.recent_results} recent`,
        action: "Open backtests",
        go: () => navigate("runs"),
      },
      {
        id: "evaluation",
        number: "05",
        label: "Evaluation",
        state: counts.recent_results > 0 ? "ready" : "waiting",
        tone: counts.recent_results > 0 ? "ok" : "neutral",
        detail: "Report, analysis, charts, trades and comparison",
        action: "Open backtests",
        go: () => navigate("runs"),
      },
      {
        id: "decision",
        number: "06",
        label: "Research decision",
        state: counts.pending_decisions > 0 ? "human review" : counts.baselines > 0 ? "baseline accepted" : "not started",
        tone: counts.pending_decisions > 0 ? "warn" : counts.baselines > 0 ? "ok" : "neutral",
        detail: `${counts.pending_decisions} pending · ${counts.baselines} accepted ${counts.baselines === 1 ? "baseline" : "baselines"}`,
        action: "Open research",
        go: () => navigate("research"),
      },
    ];
  });
</script>

<section class="research-desk card" data-testid="research-desk" aria-labelledby="research-desk-title">
  <div class="row">
    <div class="stack tight">
      <h3 id="research-desk-title">Research Desk</h3>
      <p class="muted small">
        Orientation over the existing workflow: what is ready, what needs attention and where to go next.
      </p>
    </div>
    <span class="spacer"></span>
    <span class="badge neutral">presentation · published state only</span>
  </div>
  <ol class="desk-steps">
    {#each steps as step (step.id)}
      <li class="desk-step" data-testid={`research-desk-step-${step.id}`}>
        <div class="row tight">
          <span class="mono step-number">{step.number}</span>
          <strong>{step.label}</strong>
          <span class="spacer"></span>
          <span class="badge {step.tone}">{step.state}</span>
        </div>
        <span class="muted small">{step.detail}</span>
        <button type="button" class="ghost step-action" onclick={step.go}>{step.action}</button>
      </li>
    {/each}
  </ol>
</section>

<style>
  .research-desk { gap: var(--space-2); }
  .desk-steps {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(6, minmax(0, 1fr));
    gap: var(--space-2);
  }
  .desk-step {
    display: grid;
    gap: var(--space-1);
    align-content: start;
    border: 1px solid var(--line);
    background: var(--field);
    padding: var(--space-2);
    min-width: 0;
  }
  .step-number {
    color: var(--muted);
    font-size: var(--text-xs);
  }
  .step-action {
    justify-self: start;
    padding: 0;
    font-size: var(--text-xs);
  }
  @media (max-width: 1100px) {
    .desk-steps { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  }
  @media (max-width: 640px) {
    .desk-steps { grid-template-columns: 1fr; }
  }
</style>
