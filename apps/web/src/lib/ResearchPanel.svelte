<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import { recordId } from "./router.svelte";
  import {
    canCreate,
    type CreateImprovement,
    type ImprovementDecision,
    type ImprovementPartition,
    type ImprovementRunSummary,
    type ImprovementTier,
  } from "./research";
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
  import ActionButton from "./ActionButton.svelte";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { FormPayload, FormValues } from "./optionForm";
  import type { Formatters, Labels } from "./recordView";
  import { requireCommand } from "./screens";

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
  let decideValues = $state<FormValues>({ decision: "rejected", note: "" });
  let decideReset = $state(0);
  let formError = $state<string | null>(null);
  let decideError = $state<string | null>(null);
  let baselineTier = $state<ImprovementTier>("model");
  let tierFilter = $state<"" | ImprovementTier>("");
  let stateFilter = $state<"" | "created" | "submitted" | "decided">("");
  let listLimit = $state(defaultLimit);
  let compareBaseline = $state("");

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
    void load();
    return () => reset();
  });

  function utc(value: string): string {
    return value.replace("T", " ").replace(".000Z", "Z");
  }

  function applyFilters(): void {
    void load({
      ...(tierFilter === "" ? {} : { tier: tierFilter }),
      ...(stateFilter === "" ? {} : { state: stateFilter }),
      limit: listLimit,
    });
  }

  function parsedGreenCriteria(raw: string): Record<string, unknown> | null {
    try {
      const value = JSON.parse(raw) as unknown;
      return value !== null && typeof value === "object" && !Array.isArray(value)
        ? (value as Record<string, unknown>)
        : null;
    } catch {
      return null;
    }
  }

  async function createImprovement(payload: FormPayload): Promise<void> {
    const options = payload.options;
    const greenCriteria = parsedGreenCriteria(
      String(options["green-criteria"] ?? ""),
    );
    if (greenCriteria === null) {
      formError = "Green criteria must be a JSON object.";
      return;
    }
    const input: CreateImprovement = {
      tier: String(options.tier ?? "") as ImprovementTier,
      hypothesis: String(options.hypothesis ?? "").trim(),
      partition: String(options.partition ?? "") as ImprovementPartition,
      data_version: String(options["data-version"] ?? "").trim(),
      config_id: String(options.config ?? "").trim(),
      criteria_id:
        String(options.criteria ?? "").trim() === ""
          ? null
          : String(options.criteria).trim(),
      green_criteria: greenCriteria,
      baseline:
        String(options.baseline ?? "").trim() === ""
          ? null
          : String(options.baseline).trim(),
      code_commit: String(options["code-commit"] ?? "").trim(),
      seed: Number(options.seed),
      analytics:
        typeof options.analytics === "boolean" ? options.analytics : null,
    };
    if (!canCreate(input)) {
      formError =
        "A hypothesis, data version, config, code commit, non-negative seed, green criteria, and (for strategy or portfolio) criteria id are required.";
      return;
    }
    formError = null;
    if (await create(input)) {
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
    const decision = String(decideValues.decision ?? "") as ImprovementDecision;
    const note = String(decideValues.note ?? "");
    if (note.trim() === "") {
      decideError = "A non-empty decision note is required.";
      return;
    }
    decideError = null;
    if (await decide(view.detail.improvement_id, decision, note)) {
      decideValues = { decision: "rejected", note: "" };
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
        bind:value={createValues}
        labels={createLabels}
        placeholders={{ hypothesis: "One falsifiable sentence" }}
        submitLabel={view.creating ? "Creating…" : "Create pre-registration"}
        disabled={view.creating}
        resetKey={createReset}
        onSubmit={(payload) => void createImprovement(payload)}
      />
      {#if formError}
        <p class="error" role="alert">{formError}</p>
      {/if}
      <p class="muted small">
        Structured <code>green_criteria</code>: <code>{"{"}"criteria":[{"{"}"metric":"profit_factor","operator":"gte","target":1.2,"unit":"ratio"{"}"}]{"}"}</code>.
      </p>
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
          rows={view.items}
          labels={summaryLabels}
          formatters={dateFormatters}
          rowKey={(row) => (row as ImprovementRunSummary).improvement_id}
        >
          {#snippet actions(row)}
            {@const item = row as ImprovementRunSummary}
            <button class="ghost" onclick={() => open(item.improvement_id)}>Open</button>
          {/snippet}
        </RecordTable>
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
          only={["decision", "note"]}
          bind:value={decideValues}
          labels={{ decision: "Decision", note: "Note" }}
          placeholders={{ note: "required by the server" }}
          submitLabel={null}
          disabled={view.deciding}
          resetKey={decideReset}
        />
        {#if decideError}
          <p class="error" role="alert">{decideError}</p>
        {/if}
        <ActionButton
          record={view.detail}
          action="decide"
          label={view.deciding ? "Recording…" : "Record decision"}
          testId="research-decide-submit"
          onAction={() => void decideSelected()}
          disabled={view.deciding}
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
  .ghost { background: transparent; border-color: var(--line); }
  .table-scroll { overflow-x: auto; min-width: 0; }
  .list { min-width: 0; overflow-x: auto; }
  @media (max-width: 900px) { .grid { grid-template-columns: 1fr; } }
</style>
