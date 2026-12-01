<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import { navigate, recordId, route } from "./router.svelte";
  import { inspectCoverage } from "./inspect";
  import {
    canCreate,
    validateRun,
    type CreateImprovement,
    type ImprovementDecision,
    type ImprovementPartition,
    type ImprovementRunSummary,
    type ImprovementTier,
    type ResearchValidation,
  } from "./research";
  import { criteriaObject, emptyCriterion, type CriterionRow } from "./criteria";
  import type { CoverageReport } from "./types";
  import {
    archive,
    compare,
    create,
    decide,
    erase,
    load,
    research,
    reset,
    select,
    showBaseline,
    submit,
  } from "./research.svelte";
  import { VIEWS } from "./generated/contract";
  import OptionForm from "./OptionForm.svelte";
  import CriteriaEditor from "./CriteriaEditor.svelte";
  import ActionButton from "./ActionButton.svelte";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { FormValues } from "./optionForm";
  import { getPath, type Formatters, type Labels } from "./recordView";
  import { requireCommand } from "./screens";
  import {
    clampOffset,
    compareRows,
    pageRows,
    readTableState,
    toggleColumn,
    writeTableState,
    type TableSort,
  } from "./tableState";

  const view = $derived(research());
  const createSpec = requireCommand("research.create");
  const decideSpec = requireCommand("research.decide");
  const listSpec = requireCommand("research.list");
  const tierValues =
    listSpec.options.find((option) => option.name === "tier")?.values ?? [];
  const stateValues =
    listSpec.options.find((option) => option.name === "state")?.values ?? [];
  const defaultLimit = Number(
    listSpec.options.find((option) => option.name === "limit")?.default ?? "50",
  );

  let createValues = $state<FormValues>({
    tier: "model",
    partition: "model_dev",
    seed: "0",
    analytics: true,
  });
  let createReset = $state(0);
  let decideValues = $state<FormValues>({
    decision: "",
    note: "",
    "confirm-consequence": false,
  });
  let decideReset = $state(0);
  let formError = $state<string | null>(null);
  let decideError = $state<string | null>(null);
  let criteriaRows = $state<CriterionRow[]>([emptyCriterion()]);
  let validation = $state<ResearchValidation | null>(null);
  let validatedKey = $state<string | null>(null);
  let validating = $state(false);
  let preflightError = $state<string | null>(null);
  let coverage = $state<CoverageReport | null>(null);
  const createOnly = createSpec.options
    .map((option) => option.name)
    .filter((name) => name !== "green-criteria");
  const decisionValues =
    decideSpec.options.find((option) => option.name === "decision")?.values ?? [];
  const preflightInput = $derived.by(() => buildInput(createValues));
  const preflightKey = $derived(
    preflightInput === null ? "" : JSON.stringify(preflightInput),
  );
  const holdoutConfirmed = $derived(
    createValues.partition !== "portfolio_holdout" ||
      createValues["confirm-holdout"] === true,
  );
  const validationCurrent = $derived(
    validation !== null && validatedKey !== null && validatedKey === preflightKey,
  );
  const preflightReady = $derived(
    validation !== null &&
      validation.valid &&
      validatedKey !== null &&
      validatedKey === preflightKey &&
      preflightKey !== "" &&
      holdoutConfirmed,
  );
  const decisionReady = $derived(
    decideValues.decision !== "" &&
      String(decideValues.note ?? "").trim() !== "" &&
      (decideValues.decision !== "accepted" ||
        decideValues["confirm-consequence"] === true),
  );
  const ALL_COLUMNS = [
    "improvement_id",
    "tier",
    "state",
    "decision",
    "created_at",
    "submitted_at",
    "decided_at",
  ] as const;
  const initial = readTableState(route().query, {
    sort: "created_at",
    pageSize: defaultLimit,
    columns: ALL_COLUMNS,
  });
  let baselineTier = $state<ImprovementTier>("model");
  let tierFilter = $state<"" | ImprovementTier>(
    (route().query.get("tier") as ImprovementTier | null) ?? "",
  );
  let stateFilter = $state<"" | "created" | "submitted" | "decided">(
    (route().query.get("state") as "created" | "submitted" | "decided" | null) ?? "",
  );
  let listLimit = $state(initial.pageSize);
  let compareBaseline = $state("");
  let sort = $state<TableSort>(initial.sort);
  let offset = $state(initial.offset);
  let visible = $state<string[]>([...initial.columns]);
  const sortedRows = $derived(
    compareRows(view.items, sort, (row, field) =>
      getPath(row as ImprovementRunSummary, field),
    ),
  );
  const safeOffset = $derived(clampOffset(offset, sortedRows.length, listLimit));
  const page = $derived(pageRows(sortedRows, safeOffset, listLimit));
  const pageCount = $derived(
    sortedRows.length === 0 ? 0 : Math.floor((sortedRows.length - 1) / listLimit) + 1,
  );

  const selectedSummary = $derived(
    view.items.find((item) => item.improvement_id === view.selected) ?? null,
  );

  const createLabels = {
    tier: "Tier",
    hypothesis: "Hypothesis",
    partition: "Partition",
    "data-version": "Data version",
    config: "Config id",
    criteria: "Criteria id",
    "green-criteria": "Green criteria (JSON)",
    "code-commit": "Code commit",
    baseline: "Baseline",
    seed: "Seed",
    analytics: "Analytics",
    "confirm-holdout": "Confirm one-shot holdout",
  };
  const decideLabels = {
    decision: "Decision",
    note: "Note",
    "confirm-consequence": "Confirm consequence (accepted only)",
  };

  const summaryLabels: Labels = {
    improvement_id: "Improvement",
    tier: "Tier",
    state: "State",
    decision: "Decision",
    created_at: "Created",
    submitted_at: "Submitted",
    decided_at: "Decided",
    archived_at: "Archived",
    allowed_actions: "Allowed actions",
  };

  const detailLabels: Labels = {
    improvement_id: "Improvement",
    tier: "Tier",
    state: "State",
    decision: "Decision",
    decision_note: "Decision note",
    manifest: "Manifest",
    "manifest.schema": "Schema",
    "manifest.improvement_id": "Manifest improvement",
    "manifest.tier": "Manifest tier",
    "manifest.hypothesis": "Hypothesis",
    "manifest.created_utc": "Manifest created",
    "manifest.changed": "Changed",
    "manifest.frozen": "Frozen",
    "manifest.partition": "Partition",
    "manifest.data_version": "Data version",
    "manifest.config_id": "Config id",
    "manifest.criteria_id": "Criteria id",
    "manifest.green_criteria": "Green criteria",
    "manifest.holdout_access": "Holdout access",
    "manifest.baseline": "Baseline",
    "manifest.code_commit": "Code commit",
    "manifest.seed": "Seed",
    "manifest.command": "Command",
    "manifest.analytics": "Analytics",
    pipeline_run_id: "Pipeline run",
    canonical_digest: "Canonical digest",
    created_at: "Created",
    submitted_at: "Submitted",
    decided_at: "Decided",
    allowed_actions: "Allowed actions",
  };

  const comparisonLabels: Labels = {
    improvement_id: "Improvement",
    tier: "Tier",
    candidate_run_id: "Candidate run",
    baseline_id: "Baseline id",
    candidate_digest: "Candidate digest",
    baseline_digest: "Baseline digest",
    rows: "Metric rows",
    criteria_note: "Criteria note",
    criteria: "Green criteria",
    note: "Note",
  };

  const baselineLabels: Labels = {
    baseline_id: "Baseline",
    tier: "Tier",
    run_id: "Run",
    improvement_id: "Improvement",
    accepted_by: "Accepted by",
    accepted_on: "Accepted on",
    scope: "Scope",
    supersedes: "Supersedes",
    created_at: "Created",
  };

  const invalidationLabels: Labels = {
    invalidation_id: "Invalidation",
    date: "Date",
    commit: "Commit",
    removed: "Removed",
    reason: "Reason",
    superseded_by: "Superseded by",
    created_at: "Created",
  };

  const dateFormatters: Formatters = {
    created_at: (value) => utc(String(value)),
    submitted_at: (value) => utc(String(value)),
    decided_at: (value) => utc(String(value)),
    "manifest.created_utc": (value) => utc(String(value)),
    "manifest.green_criteria": (value) => JSON.stringify(value),
    "manifest.frozen": (value) =>
      Array.isArray(value) ? value.join(", ") : String(value),
  };

  onMount(() => {
    // The profile scope also resets and reloads this store. Its generation
    // counter makes a mount read from an old profile stale, so the two reads
    // cannot overwrite the active profile's rows.
    const id = recordId();
    if (id !== null) void select(id);
    void applyFilters();
    return () => reset();
  });

  function utc(value: string): string {
    return value.replace("T", " ").replace(".000Z", "Z");
  }

  function applyFilters(): void {
    offset = 0;
    const next = writeTableState(route().query, {
      sort,
      offset,
      pageSize: listLimit,
      columns: visible,
    });
    if (tierFilter === "") next.delete("tier");
    else next.set("tier", tierFilter);
    if (stateFilter === "") next.delete("state");
    else next.set("state", stateFilter);
    navigate("research", recordId() ?? undefined, next);
    void load({
      ...(tierFilter === "" ? {} : { tier: tierFilter }),
      ...(stateFilter === "" ? {} : { state: stateFilter }),
      limit: 200,
    });
  }

  function onSort(field: string): void {
    sort =
      sort.field === field && sort.direction === "asc"
        ? { field, direction: "desc" }
        : { field, direction: "asc" };
    offset = 0;
    applyFilters();
  }

  function setPage(next: number): void {
    offset = Math.max(0, next);
    applyFilters();
  }

  function chooseColumn(name: string): void {
    visible = toggleColumn(visible, name);
    if (visible.length === 0) visible = [name];
    applyFilters();
  }

  function buildInput(values: FormValues): CreateImprovement | null {
    const greenCriteria = criteriaObject(criteriaRows);
    if (greenCriteria === null) {
      return null;
    }
    const input: CreateImprovement = {
      tier: String(values.tier ?? "") as ImprovementTier,
      hypothesis: String(values.hypothesis ?? "").trim(),
      partition: String(values.partition ?? "") as ImprovementPartition,
      data_version: String(values["data-version"] ?? "").trim(),
      config_id: String(values.config ?? "").trim(),
      criteria_id:
        String(values.criteria ?? "").trim() === ""
          ? null
          : String(values.criteria).trim(),
      green_criteria: greenCriteria,
      baseline:
        String(values.baseline ?? "").trim() === ""
          ? null
          : String(values.baseline).trim(),
      code_commit: String(values["code-commit"] ?? "").trim(),
      seed: Number(values.seed ?? 0),
      analytics:
        typeof values.analytics === "boolean" ? values.analytics : null,
    };
    return canCreate(input) ? input : null;
  }

  async function validatePreflight(): Promise<void> {
    const input = preflightInput;
    if (input === null) {
      preflightError =
        "Complete every required field and add at least one green criterion.";
      return;
    }
    if (!holdoutConfirmed) {
      preflightError =
        "Confirm the one-shot portfolio holdout before validating.";
      return;
    }
    const key = JSON.stringify(input);
    validating = true;
    preflightError = null;
    try {
      const [report, context] = await Promise.all([
        validateRun(input),
        inspectCoverage(input.data_version).catch(() => null),
      ]);
      validation = report;
      validatedKey = key;
      coverage = context;
    } catch (error) {
      validation = null;
      validatedKey = null;
      coverage = null;
      preflightError = errorText(error);
    } finally {
      validating = false;
    }
  }

  async function createImprovement(values: FormValues): Promise<void> {
    const input = buildInput(values);
    if (input === null) {
      formError =
        "A hypothesis, data version, config, code commit, non-negative seed, structured criteria, and (for strategy or portfolio) criteria id are required.";
      return;
    }
    if (!holdoutConfirmed) {
      formError = "Confirm the one-shot portfolio holdout before creating.";
      return;
    }
    if (validation === null || validatedKey !== JSON.stringify(input)) {
      formError = "Validate the preflight for these exact inputs first.";
      return;
    }
    formError = null;
    if (await create(input)) {
      criteriaRows = [emptyCriterion()];
      validation = null;
      validatedKey = null;
      coverage = null;
      createValues = {
        tier: input.tier,
        partition: input.partition,
        seed: "0",
        analytics: true,
      };
      createReset += 1;
    }
  }

  function open(id: string): void {
    void select(id);
  }

  async function decideSelected(): Promise<void> {
    if (view.detail === null) {
      return;
    }
    const decision = String(decideValues.decision ?? "");
    const note = String(decideValues.note ?? "");
    if (decision === "" || !decisionValues.includes(decision)) {
      decideError = "Select a decision and write a note.";
      return;
    }
    if (note.trim() === "") {
      decideError = "A non-empty decision note is required.";
      return;
    }
    if (
      decision === "accepted" &&
      decideValues["confirm-consequence"] !== true
    ) {
      decideError =
        "An accepted decision is final and appends a baseline; confirm the consequence.";
      return;
    }
    decideError = null;
    if (
      await decide(
        view.detail.improvement_id,
        decision as ImprovementDecision,
        note,
      )
    ) {
      decideValues = {
        decision: "",
        note: "",
        "confirm-consequence": false,
      };
      decideReset += 1;
    }
  }

  async function compareSelected(): Promise<void> {
    if (view.detail === null) {
      return;
    }
    await compare(
      view.detail.improvement_id,
      compareBaseline.trim() === "" ? undefined : compareBaseline.trim(),
    );
  }

  async function archiveSelected(): Promise<void> {
    if (selectedSummary !== null) {
      await archive(selectedSummary.improvement_id);
    }
  }

  async function eraseSelected(): Promise<void> {
    if (selectedSummary !== null) {
      await erase(selectedSummary.improvement_id);
    }
  }
</script>

<section class="research">
  <header class="intro">
    <div>
      <h2>Research</h2>
      <p class="muted">
        Pre-registration, coupled submission, published-number comparison, and
        the explicit human decision.
      </p>
    </div>
    <button class="ghost" onclick={() => void load()}>Refresh</button>
  </header>

  {#if view.error}
    <p class="error" role="alert">{errorText(view.error)}</p>
  {/if}

  <p class="rule">
    An improvement run is a coupled pipeline run. The config must carry a strategy; a
    model-tier improvement run still freezes strategy and portfolio.
  </p>
  <p class="rule">
    An accepted decision needs a succeeded pipeline run and canonical digest.
    Rejected, no-edge, new-hypothesis, and invalidated decisions may be recorded
    without a digest.
  </p>
  <p class="rule">
    Seeded historical baselines have no pipeline run, so their comparison values
    are unavailable. A stage artifact is never a pipeline run or a baseline.
  </p>

  <div class="grid">
    <div class="card" data-testid="research-create">
      <h3>Create pre-registration</h3>
      <OptionForm
        command={createSpec}
        only={createOnly}
        bind:value={createValues}
        labels={createLabels}
        placeholders={{ hypothesis: "One falsifiable sentence" }}
        submitLabel={null}
        disabled={!preflightReady || view.creating}
        resetKey={createReset}
        onSubmit={(payload) =>
          void createImprovement({ ...createValues, ...payload.options })}
      />
      {#if formError}
        <p class="error" role="alert">{formError}</p>
      {/if}
      <CriteriaEditor bind:rows={criteriaRows} />
      <div class="preflight" data-testid="research-preflight">
        <div class="row">
          <h4>Preflight</h4>
          <button
            type="button"
            class="ghost"
            disabled={validating}
            onclick={() => void validatePreflight()}
          >
            {validating ? "Validating…" : "Validate preflight"}
          </button>
          {#if validation}
            <span class="badge {validation.valid && validationCurrent ? "ok" : "error"}">
              {validation.valid && validationCurrent ? "ready" : "blocked"}
            </span>
          {/if}
        </div>
        <p class="muted small">
          A read-only dry-run: no id is allocated, no record is written, and no
          dataset reference is registered.
        </p>
        {#if preflightError}
          <p class="error" role="alert">{preflightError}</p>
        {/if}
        {#if validation && !validationCurrent}
          <p class="notice warn" role="status">
            Inputs changed since this preflight; validate again.
          </p>
        {/if}
        {#if validation}
          <p class="muted small">
            {validation.tier} / {validation.partition} · holdout
            {validation.holdout_access} · config
            {validation.config_from ?? "—"}..{validation.config_to ?? "—"} ·
            dataset {validation.dataset_first_bar ?? "—"}..{validation.dataset_last_bar ??
              "—"} · fee {validation.fee_rate ?? "—"} · slippage
            {validation.slippage_bps ?? "—"} bps
          </p>
          <table data-testid="research-preflight-checks">
            <thead>
              <tr><th>Check</th><th>Result</th><th>Detail</th></tr>
            </thead>
            <tbody>
              {#each validation.checks as check (check.id)}
                <tr>
                  <td>{check.id}</td>
                  <td>
                    <span class="badge {check.passed ? "ok" : "error"}">
                      {check.passed ? "pass" : "fail"}
                    </span>
                  </td>
                  <td>{check.message ?? "—"}</td>
                </tr>
              {/each}
            </tbody>
          </table>
          {#if coverage}
            <h4>Coverage</h4>
            {#if coverage.holdout_covered}
              <p class="notice warn" role="status">
                This dataset overlaps the portfolio holdout (2025).
              </p>
            {/if}
            {#if coverage.excluded_2023}
              <p class="notice warn" role="status">
                This dataset overlaps the excluded 2023 window.
              </p>
            {/if}
            <table data-testid="research-coverage">
              <thead>
                <tr><th>Timeframe</th><th>Bars</th><th>Coverage</th><th>Gaps</th></tr>
              </thead>
              <tbody>
                {#each coverage.timeframes as frame (frame.timeframe)}
                  <tr>
                    <td>{frame.timeframe}</td>
                    <td class="mono">{frame.bars}</td>
                    <td class="mono">
                      {frame.coverage_share === null
                        ? "—"
                        : `${(frame.coverage_share * 100).toFixed(2)}%`}
                    </td>
                    <td class="mono">{frame.gaps}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {/if}
        {/if}
        {#if createValues.partition === "portfolio_holdout"}
          <p class="notice warn" role="status">
            This partition opens the one-shot 2025 portfolio holdout. Tick the
            confirmation in the form above.
          </p>
        {/if}
        <button
          type="button"
          disabled={!preflightReady || view.creating}
          onclick={() => void createImprovement(createValues)}
        >
          {view.creating ? "Creating…" : "Create pre-registration"}
        </button>
      </div>
    </div>

    <div class="list">
      <h3>Improvement runs</h3>
      <div class="row filters">
        <label>
          <span class="muted small">Tier</span>
          <select bind:value={tierFilter} onchange={applyFilters} aria-label="Research tier filter">
            <option value="">all</option>
            {#each tierValues as item (item)}<option value={item}>{item}</option>{/each}
          </select>
        </label>
        <label>
          <span class="muted small">State</span>
          <select bind:value={stateFilter} onchange={applyFilters} aria-label="Research state filter">
            <option value="">all</option>
            {#each stateValues as item (item)}<option value={item}>{item}</option>{/each}
          </select>
        </label>
        <label>
          <span class="muted small">Limit</span>
          <input
            bind:value={listLimit}
            type="number"
            min="1"
            max="200"
            onchange={applyFilters}
            aria-label="Research limit"
            class="mono"
            data-field="limit"
            data-value={JSON.stringify(listLimit)}
          />
        </label>
      </div>
      <div class="table-scroll" data-testid="research-table">
        <RecordTable
          view={VIEWS.ImprovementRunSummary}
          rows={page}
          labels={summaryLabels}
          formatters={dateFormatters}
          rowKey={(row) => (row as ImprovementRunSummary).improvement_id}
          sort={sort}
          onSort={onSort}
          sortable={ALL_COLUMNS}
          visibleColumns={visible}
        >
          {#snippet actions(row)}
            {@const item = row as ImprovementRunSummary}
            <button class="ghost" onclick={() => open(item.improvement_id)}>Open</button>
          {/snippet}
        </RecordTable>
      </div>
      <div class="row">
        <details class="columns" data-testid="research-columns">
          <summary>Columns</summary>
          <div class="row">
            {#each ALL_COLUMNS as column (column)}
              <label class="check">
                <input type="checkbox" checked={visible.includes(column)} onchange={() => chooseColumn(column)} />
                {column}
              </label>
            {/each}
          </div>
        </details>
      </div>
      <div class="row">
        <button type="button" disabled={safeOffset === 0} onclick={() => setPage(safeOffset - listLimit)}>Previous</button>
        <span class="muted small">Page {pageCount === 0 ? 0 : Math.floor(safeOffset / listLimit) + 1} of {pageCount}</span>
        <button type="button" disabled={safeOffset + listLimit >= sortedRows.length} onclick={() => setPage(safeOffset + listLimit)}>Next</button>
      </div>
      <RawJson value={view.items} label="Raw improvement-run rows" />
    </div>
  </div>

  {#if view.detail}
    <article data-testid="research-detail" class="card">
      <header class="row">
        <div>
          <h3>{view.detail.improvement_id}</h3>
          <p class="muted">{view.detail.manifest.hypothesis}</p>
        </div>
        <div class="row">
          <span data-testid="research-submit">
            <ActionButton
              record={view.detail}
              action="submit"
              label={view.submitting ? "Submitting…" : "Submit pipeline run"}
              onAction={() => void submit(view.detail!.improvement_id)}
              disabled={view.submitting}
            />
          </span>
          {#if selectedSummary}
            <ActionButton
              record={selectedSummary}
              action="archive"
              label={view.archiving ? "Archiving…" : "Archive"}
              testId="research-archive"
              onAction={() => void archiveSelected()}
              disabled={view.archiving || view.erasing}
            />
            <ActionButton
              record={selectedSummary}
              action="erase"
              label={view.erasing ? "Erasing…" : "Erase"}
              testId="research-erase"
              onAction={() => void eraseSelected()}
              disabled={view.archiving || view.erasing}
            />
          {/if}
        </div>
      </header>

      <div data-testid="research-detail-fields">
        <RecordDetail
          view={VIEWS.ImprovementRunDetail}
          value={view.detail}
          labels={detailLabels}
          formatters={dateFormatters}
        />
      </div>
      <RawJson value={view.detail} label="Raw improvement run" testId="research-raw" />

      <div class="row">
        <label>
          Baseline override
          <input bind:value={compareBaseline} placeholder="optional baseline id" aria-label="Comparison baseline" />
        </label>
        <ActionButton
          record={view.detail}
          action="compare"
          label="Compare with baseline"
          testId="research-compare-action"
          onAction={() => void compareSelected()}
        />
      </div>
      {#if view.comparison}
        <div data-testid="research-compare">
          <div data-testid="research-compare-meta">
            <RecordDetail
              view={VIEWS.ImprovementComparison}
              value={view.comparison}
              labels={comparisonLabels}
            />
          </div>
          <RawJson value={view.comparison} label="Raw comparison" />
          {#if view.comparison.criteria_note}
            <p class="muted small" data-testid="research-criteria-note">{view.comparison.criteria_note}</p>
          {/if}
          {#if view.comparison.criteria.length > 0}
            <h4>Green criteria</h4>
            <table data-testid="research-criteria">
              <thead>
                <tr><th>Metric</th><th>Rule</th><th>Target</th><th>Observed</th><th>Passed</th><th>Reason</th></tr>
              </thead>
              <tbody>
                {#each view.comparison.criteria as criterion (criterion.metric + criterion.operator + criterion.target)}
                  <tr>
                    <td>{criterion.metric}</td>
                    <td>{criterion.operator}</td>
                    <td class="mono">{criterion.target}{criterion.unit ? ` ${criterion.unit}` : ""}</td>
                    <td class="mono">{criterion.observed === null ? "—" : criterion.observed}</td>
                    <td><span class="badge {criterion.passed ? "ok" : "error"}">{criterion.passed ? "pass" : "fail"}</span></td>
                    <td>{criterion.reason ?? "—"}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          {/if}
        </div>
      {/if}

      <div data-testid="research-decide" class="decision">
        <h4>Human decision</h4>
        <p class="muted">
          This is an explicit human action. It is never submitted or accepted
          automatically.
        </p>
        <OptionForm
          command={decideSpec}
          only={["decision", "note", "confirm-consequence"]}
          bind:value={decideValues}
          labels={decideLabels}
          placeholders={{ note: "required by the server" }}
          submitLabel={null}
          disabled={view.deciding}
          resetKey={decideReset}
        />
        {#if decideValues.decision === "accepted"}
          <p class="notice warn" role="status">
            Accepting this result appends a baseline and is final. Confirm the
            consequence before recording it.
          </p>
        {/if}
        {#if decideError}
          <p class="error" role="alert">{decideError}</p>
        {/if}
        <ActionButton
          record={view.detail}
          action="decide"
          label={view.deciding ? "Recording…" : "Record decision"}
          testId="research-decide-submit"
          onAction={() => void decideSelected()}
          disabled={view.deciding || !decisionReady}
        />
      </div>
    </article>
  {/if}

  <div class="grid">
    <section>
      <h3>Accepted baselines</h3>
      <div class="table-scroll" data-testid="baseline-table">
        <RecordTable
          view={VIEWS.BaselineRecord}
          rows={view.baselines}
          labels={baselineLabels}
          formatters={dateFormatters}
          rowKey={(row) => (row as { baseline_id: string }).baseline_id}
        >
          {#snippet actions(row)}
            {@const item = row as { tier: ImprovementTier }}
            <button class="ghost" onclick={() => { baselineTier = item.tier; void showBaseline(item.tier); }}>
              Show {item.tier}
            </button>
          {/snippet}
        </RecordTable>
      </div>
      <div class="row">
        <label>
          Baseline tier
          <select bind:value={baselineTier}>
            {#each tierValues as item (item)}
              <option value={item}>{item}</option>
            {/each}
          </select>
        </label>
        <button class="ghost" onclick={() => void showBaseline(baselineTier)}>Show baseline</button>
      </div>
      {#if view.baseline}
        <div data-testid="baseline-detail" class="card small">
          <RecordDetail
            view={VIEWS.BaselineRecord}
            value={view.baseline}
            labels={baselineLabels}
            formatters={dateFormatters}
          />
          <RawJson value={view.baseline} label="Raw baseline" />
        </div>
      {/if}
    </section>

    <section>
      <h3>Invalidation tombstones</h3>
      <div class="table-scroll" data-testid="invalidation-list">
        <RecordTable
          view={VIEWS.InvalidationRecord}
          rows={view.invalidations}
          labels={invalidationLabels}
          formatters={dateFormatters}
          rowKey={(row) => (row as { invalidation_id: string }).invalidation_id}
        />
      </div>
      <RawJson value={view.invalidations} label="Raw invalidation rows" />
    </section>
  </div>
</section>

<style>
  .research { display: grid; gap: 1rem; }
  .intro { display: flex; justify-content: space-between; align-items: start; gap: 1rem; }
  h2, h3, h4 { margin: 0; }
  .grid { display: grid; grid-template-columns: minmax(300px, 0.8fr) minmax(0, 1.2fr); gap: 1rem; }
  .grid > section { min-width: 0; }
  .row { display: flex; gap: 0.75rem; align-items: end; flex-wrap: wrap; }
  .card { background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 1rem; }
  .card.small { margin-top: 0.75rem; }
  .card { display: grid; gap: 0.75rem; }
  .list, section { background: var(--panel); border: 1px solid var(--line); border-radius: 12px; padding: 1rem; }
  .list { display: grid; gap: 0.6rem; }
  label { display: grid; gap: 0.25rem; margin-bottom: 0.6rem; color: var(--muted); font-size: 0.9rem; }
  input, select { background: #0d1219; color: var(--text); border: 1px solid var(--line); border-radius: 8px; padding: 0.45rem 0.55rem; font: inherit; }
  .mono { font-family: ui-monospace, SFMono-Regular, monospace; overflow-wrap: anywhere; }
  .muted { color: var(--muted); }
  .error { color: #ff8a80; }
  .rule { margin: 0; padding: 0.6rem 0.8rem; background: #0d1219; border-left: 3px solid var(--accent); border-radius: 6px; }
  .decision { margin-top: 0.75rem; border-top: 1px solid var(--line); padding-top: 0.75rem; display: grid; gap: 0.5rem; }
  .preflight { border-top: 1px solid var(--line); padding-top: 0.75rem; display: grid; gap: 0.5rem; }
  .preflight table, .preflight h4 { margin: 0; }
  .notice.warn { margin: 0; padding: 0.5rem 0.7rem; background: #2a2010; border-left: 3px solid var(--warn); border-radius: 6px; }
  .badge.error { color: #ff8a80; border-color: #ff8a80; }
  .badge.ok { color: #7ee2a8; border-color: #7ee2a8; }
  .ghost { background: transparent; border-color: var(--line); }
  .columns summary { cursor: pointer; color: var(--muted); font-size: 0.8rem; }
  .check { display: inline-flex; gap: 0.3rem; align-items: center; color: var(--muted); font-size: 0.8rem; }
  .table-scroll { overflow-x: auto; min-width: 0; }
  .list { min-width: 0; overflow-x: auto; }
  @media (max-width: 900px) { .grid { grid-template-columns: 1fr; } }
</style>
