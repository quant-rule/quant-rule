<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import { metricLabel } from "./docs";
  import ActionButton from "./ActionButton.svelte";
  import { actionState } from "./actions";
  import { saveArtifact } from "./artifacts";
  import { optionLimit, optionText } from "./commandFilters";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import {
    formatCurrency,
    formatDecimal,
    formatInteger,
    formatPercent,
  } from "./format";
  import { VIEWS } from "./generated/contract";
  import OptionForm from "./OptionForm.svelte";
  import type { FormPayload, FormValues } from "./optionForm";
  import PortfolioEquityChart from "./PortfolioEquityChart.svelte";
  import PortfolioTable from "./PortfolioTable.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import { defaultDisplay, type Formatters, type Labels } from "./recordView";
  import { submitted } from "./runs";
  import { requireCommand } from "./screens";
  import StageFilters from "./StageFilters.svelte";
  import StatTile from "./StatTile.svelte";
  import { downloadStageArtifact, stageShortId, downloadStageBundle } from "./stage";
  import {
    cancel,
    clearSelection,
    load,
    remove,
    select,
    stages,
    submitPortfolio,
  } from "./stages.svelte";
  import type {
    ArtifactRef,
    StageKind,
    StageRunDetail,
    StageRunSummary,
    StageState,
  } from "./types";

  type StageRow = StageRunSummary & { allowed_actions?: readonly string[] };
  type StageDetailRow = StageRunDetail & { allowed_actions?: readonly string[] };

  const view = $derived(stages());
  const submitSpec = requireCommand("stage.run.portfolio");
  const cancelSpec = requireCommand("stage.cancel");
  const deleteSpec = requireCommand("stage.delete");
  const listSpec = requireCommand("stage.list");
  const rows = $derived(
    view.items.filter((item) => item.kind === filterKind()) as StageRow[],
  );
  const detail = $derived(view.detail as StageDetailRow | null);
  let formValues = $state<FormValues>({});
  let filters = $state<FormValues>({ kind: "portfolio" });
  let submitting = $state(false);
  let downloading = $state<string | null>(null);
  let downloadError = $state<string | null>(null);
  let saved = $state<string | null>(null);
  let bundling = $state(false);
  let busy = $state(false);
  let confirming = $state<"cancel" | "delete" | null>(null);

  const tableLabels: Labels = {
    stage_run_id: "Stage",
    kind: "Kind",
    state: "State",
    config_id: "Config",
    submitted_at: "Submitted (UTC)",
    artifact_id: "Artifact",
    cited: "Cited",
    evidence: "Evidence",
    allowed_actions: "Allowed actions",
  };

  const tableFormatters: Formatters = {
    stage_run_id: (value) => stageShortId(String(value)),
    submitted_at: (value) => submitted(String(value)),
    artifact_id: (value) =>
      value === null || value === undefined ? "none" : stageShortId(String(value)),
  };

  const detailLabels: Labels = {
    stage_run_id: "Stage",
    kind: "Kind",
    state: "State",
    owner: "Owner",
    config_id: "Config",
    input: "Input",
    "input.kind": "Input kind",
    "input.data_version": "Data version",
    "input.model_artifact_id": "Model artifact",
    "input.decisions_artifact_id": "Decisions artifact",
    provenance: "Provenance",
    "provenance.data_version": "Data version",
    "provenance.config_hash": "Config hash",
    "provenance.model_version": "Model version",
    "provenance.image_digest": "Image digest",
    artifact: "Artifact",
    "artifact.artifact_id": "Artifact id",
    "artifact.files": "Files",
    submitted_at: "Submitted (UTC)",
    error: "Error",
    attempts: "Attempts",
    cited: "Cited",
    evidence: "Evidence",
    allowed_actions: "Allowed actions",
  };

  const detailFormatters: Formatters = {
    submitted_at: (value) => submitted(String(value)),
    error: (value) => (value === null || value === undefined ? "none" : String(value)),
  };

  function filterKind(values: FormValues = filters): StageKind {
    return (optionText(listSpec, values, "kind") as StageKind | undefined) ?? "portfolio";
  }

  function loadFor(values: FormValues = filters): Promise<void> {
    const status = optionText(listSpec, values, "status") as StageState | undefined;
    return load({
      kind: filterKind(values),
      ...(status === undefined ? {} : { status }),
      limit: optionLimit(listSpec, values),
    });
  }

  function applyFilters(values: FormValues): void {
    void loadFor(values);
  }

  onMount(() => {
    void loadFor();
  });

  async function run(payload: FormPayload): Promise<void> {
    const decisionsArtifact = payload.positionals["decisions_artifact_id"];
    const configId = payload.positionals["config_id"];
    if (
      submitting ||
      typeof decisionsArtifact !== "string" ||
      typeof configId !== "string"
    ) {
      return;
    }
    submitting = true;
    await submitPortfolio(decisionsArtifact.trim(), configId.trim());
    await loadFor();
    submitting = false;
  }

  async function stop(): Promise<void> {
    if (detail === null || busy) {
      return;
    }
    busy = true;
    await cancel(detail.stage_run_id);
    busy = false;
    confirming = null;
  }

  async function destroy(): Promise<void> {
    if (detail === null || busy) {
      return;
    }
    busy = true;
    await remove(detail.stage_run_id);
    busy = false;
    confirming = null;
  }

  async function read(artifact: ArtifactRef): Promise<void> {
    if (detail === null) {
      return;
    }
    downloading = artifact.name;
    downloadError = null;
    saved = null;
    try {
      const bytes = await downloadStageArtifact(detail.stage_run_id, artifact);
      saveArtifact(bytes, artifact.name);
      saved = artifact.name;
    } catch (error) {
      downloadError = errorText(error);
    } finally {
      downloading = null;
    }
  }

  /** Verify and save every artifact with a manifest, or abort on a mismatch. */
  async function downloadAll(): Promise<void> {
    if (detail === null || detail.artifact === null) {
      return;
    }
    bundling = true;
    downloadError = null;
    saved = null;
    try {
      const files = await downloadStageBundle(detail.stage_run_id, detail.artifact.files, (bytes: ArrayBuffer, name: string) =>
        saveArtifact(bytes, name),
      );
      saved = `${files.length} artifact${files.length === 1 ? "" : "s"} matched the record and were saved with a manifest.`;
    } catch (failure) {
      downloadError = errorText(failure);
    } finally {
      bundling = false;
    }
  }

  const CURRENCY_METRICS = new Set([
    "initial_cash",
    "final_equity",
    "realized_pnl",
    "unrealized_pnl",
    "gross_pnl",
    "net_pnl",
    "execution_fees",
    "commission",
    "funding_paid",
    "funding_received",
    "average_trade",
  ]);

  const PERCENT_METRICS = new Set(["total_return", "max_drawdown", "win_rate"]);
  const INTEGER_METRICS = new Set([
    "max_drawdown_duration_bars",
    "trades",
    "wins",
    "losses",
    "average_hold_bars",
  ]);

  const METRIC_LABELS: Readonly<Record<string, string>> = {
    initial_cash: "Initial cash",
    final_equity: "Final equity",
    total_return: metricLabel("total_return", "Total return"),
    realized_pnl: "Realized P&L",
    unrealized_pnl: "Unrealized P&L",
    gross_pnl: "Gross P&L",
    net_pnl: "Net P&L",
    execution_fees: "Execution fees",
    commission: "Commission",
    funding_paid: "Funding paid",
    funding_received: "Funding received",
    max_drawdown: "Max drawdown",
    max_drawdown_duration_bars: metricLabel("max_drawdown_duration_bars", "Max drawdown bars"),
    trades: "Trades",
    wins: "Wins",
    losses: "Losses",
    win_rate: "Win rate",
    profit_factor: "Profit factor",
    average_trade: "Average trade",
    average_hold_bars: "Average hold bars",
    exposure: "Exposure",
    halted: "Halted",
    open_position: "Open position",
    monthly_returns: "Monthly returns",
    schema: "Schema",
  };

  function metricValue(key: string, value: unknown): string {
    if (value === null || value === undefined) {
      return "—";
    }
    if (typeof value === "boolean") {
      return value ? "true" : "false";
    }
    if (typeof value === "number") {
      if (CURRENCY_METRICS.has(key)) return formatCurrency(value);
      if (PERCENT_METRICS.has(key)) return formatPercent(value);
      if (INTEGER_METRICS.has(key)) return formatInteger(value);
      return formatDecimal(value);
    }
    return defaultDisplay(value);
  }

  function metricText(key: string): string {
    if (METRIC_LABELS[key] !== undefined) {
      return METRIC_LABELS[key];
    }
    const spaced = key.replace(/_/g, " ");
    return spaced.length === 0 ? key : spaced[0]!.toUpperCase() + spaced.slice(1);
  }

  function dataValue(value: unknown): string {
    return JSON.stringify(value === undefined ? null : value);
  }

  function headlineValue(key: string, format: (value: unknown) => string): string {
    const metrics = view.portfolio?.metrics;
    if (metrics === undefined) return "—";
    return format(metrics[key]);
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Portfolio stage</h2>
    <span class="badge warn">diagnostic · not evidence</span>
    <button onclick={() => void loadFor()} disabled={view.loading}>Refresh</button>
  </div>

  <div class="notice warn" role="note">
    <strong>Evidence boundary.</strong> A diagnostic stage is not evidence, not a baseline,
    and not a canonical digest. Its P&amp;L is diagnostic accounting, not an accepted
    result; the stage does not enter research memory or authorize a claim.
  </div>

  <StageFilters
    bind:values={filters}
    busy={view.loading}
    only={["status", "limit"]}
    apply={applyFilters}
  />
  <p class="muted small">
    The stage replays a frozen decisions artifact through execution and portfolio
    accounting. It does not decide a signal, and its P&amp;L is not evidence.
  </p>

  <div data-testid="portfolio-submit">
    <OptionForm
      command={submitSpec}
      bind:value={formValues}
      labels={{ decisions_artifact_id: "Decisions artifact id", config_id: "Config id" }}
      placeholders={{ decisions_artifact_id: "sha256:…", config_id: "cfg_…" }}
      submitLabel={submitting ? "Submitting…" : "Run portfolio stage"}
      disabled={submitting}
      onSubmit={(payload) => void run(payload)}
    />
  </div>

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.selected}
    <section class="detail stack" data-testid="portfolio-detail">
      <div class="row">
        <button onclick={clearSelection} aria-label="Back to portfolios">Back</button>
        <h3>Portfolio detail</h3>
        {#if detail}
          <span class="mono" title={detail.stage_run_id}>{stageShortId(detail.stage_run_id)}</span>
          <span class="badge">{detail.state}</span>
          {#if actionState(detail, "cancel") === "enabled"}
            <span class="action" data-testid="portfolio-cancel">
              <ActionButton
                record={detail}
                action="cancel"
                disabled={busy}
                onAction={() => (confirming = "cancel")}
              />
            </span>
          {/if}
          <span class="action" data-testid="portfolio-delete">
            <ActionButton
              record={detail}
              action="delete"
              disabled={busy}
              onAction={() => (confirming = "delete")}
            />
          </span>
        {/if}
      </div>

      {#if view.detailLoading && !detail}
        <div class="notice">Loading stage…</div>
      {:else if !detail}
        <div class="notice">The stage is unavailable.</div>
      {:else}
        <p class="muted small">
          The published P&amp;L is diagnostic accounting, not an accepted result.
        </p>
        <RecordDetail
          view={VIEWS.StageRunDetail}
          value={detail}
          labels={detailLabels}
          formatters={detailFormatters}
          hidden={["allowed_actions"]}
        />

        {#if detail.artifact !== null}
          {#if actionState(detail, "fetch") === "enabled"}
            <h4>Artifacts</h4>
            <div class="row" data-testid="portfolio-fetch">
            <button
              type="button"
              data-testid="portfolio-fetch-all"
              disabled={bundling || downloading !== null}
              onclick={() => void downloadAll()}
            >
              {bundling ? "Checking…" : "Download all"}
            </button>
              {#each detail.artifact.files as artifact (artifact.name)}
                <ActionButton
                  record={detail}
                  action="fetch"
                  label={downloading === artifact.name
                    ? "Checking…"
                    : `Download ${artifact.name}`}
                  disabled={downloading !== null}
                  onAction={() => void read(artifact)}
                />
              {/each}
            </div>
            {#if saved}
              <div class="notice small">{saved} matched the stage record and was saved.</div>
            {/if}
            {#if downloadError}
              <div class="notice error" role="alert">{downloadError}</div>
            {/if}
          {/if}

          {#if detail.kind === "portfolio"}
            {#if view.portfolioLoading}
              <div class="notice">Reading published bundles…</div>
            {:else if view.portfolioError}
              <div class="notice error" role="alert">{view.portfolioError}</div>
            {:else if view.portfolio}
              <h4>Headline</h4>
              <div class="grid three" data-testid="portfolio-headline">
                <StatTile label="Initial cash" value={headlineValue("initial_cash", formatCurrency)} />
                <StatTile label="Final equity" value={headlineValue("final_equity", formatCurrency)} />
                <StatTile label="Net P&amp;L" value={headlineValue("net_pnl", formatCurrency)} />
                <StatTile label="Max drawdown" value={headlineValue("max_drawdown", formatPercent)} />
                <StatTile label="Exposure" value={headlineValue("exposure", formatDecimal)} />
                <StatTile label="Trades" value={headlineValue("trades", formatInteger)} />
              </div>

              <h4>Metrics</h4>
              <table data-testid="portfolio-metrics">
                <tbody>
                  {#each Object.entries(view.portfolio.metrics) as [key, value] (key)}
                    {#if key !== "schema"}
                      <tr>
                        <th>{metricText(key)}</th>
                        <td data-field={`metrics.${key}`} data-value={dataValue(value)}>
                          {metricValue(key, value)}
                        </td>
                      </tr>
                    {/if}
                  {/each}
                </tbody>
              </table>

              <PortfolioEquityChart
                stageRunId={detail.stage_run_id}
                files={detail.artifact.files}
              />

              <h4>Summary</h4>
              <table data-testid="portfolio-summary">
                <tbody>
                  {#each view.portfolio.summary as entry (entry.label)}
                    <tr>
                      <th>{entry.label}</th>
                      <td data-field={`summary.${entry.label}`} data-value={dataValue(entry.value)}>
                        {entry.value}
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>

              <h4>Execution summary</h4>
              <table data-testid="portfolio-execution-summary">
                <tbody>
                  {#each view.portfolio.executionSummary as entry (entry.label)}
                    <tr>
                      <th>{entry.label}</th>
                      <td data-field={`execution_summary.${entry.label}`} data-value={dataValue(entry.value)}>
                        {entry.value}
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>

              <h4>Orders</h4>
              <PortfolioTable
                table={view.portfolio.orders}
                kind="orders"
                testId="portfolio-orders"
                empty="No orders were published."
              />

              <h4>Fills</h4>
              <PortfolioTable
                table={view.portfolio.fills}
                kind="fills"
                testId="portfolio-fills"
                empty="No fills were published."
              />

              <h4>Rejections</h4>
              <PortfolioTable
                table={view.portfolio.rejections}
                kind="rejections"
                testId="portfolio-rejections"
                empty="No rejected orders were published."
              />

              <h4>Trades</h4>
              <PortfolioTable
                table={view.portfolio.trades}
                kind="trades"
                testId="portfolio-trades"
                empty="No closed trades were published."
              />

              <h4>Risk events</h4>
              <PortfolioTable
                table={view.portfolio.riskEvents}
                kind="risk_events"
                testId="portfolio-risk-events"
                empty="No risk events were published."
              />
            {/if}
          {/if}
        {/if}
      {/if}
    </section>
  {:else if view.loading && rows.length === 0}
    <div class="notice">Loading portfolio stages…</div>
  {:else if rows.length === 0}
    <div class="notice">No portfolio stages. Submit one above.</div>
  {:else}
    <div data-testid="portfolio-table" aria-busy={view.loading}>
      <RecordTable
        view={VIEWS.StageRunSummary}
        rows={rows}
        labels={tableLabels}
        formatters={tableFormatters}
        rowKey={(row) => (row as StageRow).stage_run_id}
        visibleColumns={[
          "stage_run_id",
          "kind",
          "state",
          "config_id",
          "submitted_at",
          "artifact_id",
          "evidence",
        ]}
      >
        {#snippet actions(row)}
          {@const item = row as StageRow}
          <button
            class="link"
            aria-label={`Open ${item.stage_run_id}`}
            onclick={() => void select(item.stage_run_id)}
          >
            Open
          </button>
        {/snippet}
      </RecordTable>
    </div>
  {/if}

  <ConfirmDialog
    open={confirming === "cancel"}
    title="Cancel this stage?"
    message={`Cancel ${detail === null ? "this stage" : stageShortId(detail.stage_run_id)}? The run stops, and any published artifact stays readable.`}
    confirmLabel="Stop stage"
    danger={false}
    busy={busy}
    command={cancelSpec}
    previewValues={{ stage_run_id: detail?.stage_run_id ?? "" }}
    onConfirm={() => void stop()}
    onCancel={() => (confirming = null)}
    testId="portfolio-cancel-confirm"
  />
  <ConfirmDialog
    open={confirming === "delete"}
    title="Delete this stage?"
    message={`Delete ${detail === null ? "this stage" : stageShortId(detail.stage_run_id)}? Its record and artifact files are removed, and this cannot be undone.`}
    confirmLabel="Delete stage"
    busy={busy}
    command={deleteSpec}
    previewValues={{ stage_run_id: detail?.stage_run_id ?? "" }}
    onConfirm={() => void destroy()}
    onCancel={() => (confirming = null)}
    testId="portfolio-delete-confirm"
  />
</section>

<style>
  section { max-width: 80rem; gap: 0.8rem; }
  .action { display: inline-flex; }
  .link {
    background: transparent;
    border: none;
    padding: 0;
    color: var(--accent);
    font-family: var(--mono);
    cursor: pointer;
  }
</style>
