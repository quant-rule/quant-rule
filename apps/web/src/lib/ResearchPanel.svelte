<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  /**
   * The research screen.
   *
   * Pre-registration is a three-step workflow whose step is URL-backed; the
   * created record is then submitted, compared, and decided explicitly. The
   * panel coordinates the shared server store and keeps every command test id.
   * It computes no metric, id, digest, or decision.
   */
  import { onMount, tick } from "svelte";
  import { errorText } from "./api";
  import CommandPreview from "./CommandPreview.svelte";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import Dialog from "./Dialog.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { profiles } from "./profiles.svelte";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { navigate, recordId, route } from "./router.svelte";
  import { inspectCoverage } from "./inspect";
  import {
    canCreate,
    defaultCreateValues,
    validateRun,
    type CreateImprovement,
    type ImprovementPartition,
    type ImprovementTier,
    type ResearchValidation,
  } from "./research";
  import {
    criteriaFrom,
    emptyCriterion,
    type CriteriaMode,
    type CriterionRow,
  } from "./criteria";
  import type { CoverageReport } from "./types";
  import {
    archive,
    clearSelection,
    create,
    erase,
    research,
    reset,
    select,
    showBaseline,
  } from "./research.svelte";
  import type { FormValues } from "./optionForm";
  import { requireCommand } from "./screens";
  import ResearchBaselineDetail from "./ResearchBaselineDetail.svelte";
  import ResearchBaselines from "./ResearchBaselines.svelte";
  import ResearchComparison from "./ResearchComparison.svelte";
  import ResearchDecision from "./ResearchDecision.svelte";
  import ResearchInvalidations from "./ResearchInvalidations.svelte";
  import ResearchPreflight from "./ResearchPreflight.svelte";
  import ResearchRegistrationForm from "./ResearchRegistrationForm.svelte";
  import ResearchRegistrationSummary from "./ResearchRegistrationSummary.svelte";
  import ResearchRunDetail from "./ResearchRunDetail.svelte";
  import ResearchRunList from "./ResearchRunList.svelte";
  import ResearchStepper from "./ResearchStepper.svelte";
  import ResearchSubmitStep from "./ResearchSubmitStep.svelte";

  const view = $derived(research());
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const createSpec = requireCommand("research.create");
  const historyArchiveSpec = requireCommand("history.archive");
  const historyEraseSpec = requireCommand("history.erase");
  const tierValues =
    createSpec.options.find((option) => option.name === "tier")?.values ?? [];
  const partitionValues =
    createSpec.options.find((option) => option.name === "partition")?.values ?? [];

  const STEPS = [
    {
      id: "pre-register",
      label: "Pre-register",
      hint: "Hypothesis, partition, and green criteria",
    },
    {
      id: "preflight",
      label: "Preflight",
      hint: "Read-only dry-run of every rule",
    },
    {
      id: "submit",
      label: "Submit",
      hint: "Send the coupled pipeline run",
    },
  ] as const;

  type Step = (typeof STEPS)[number]["id"];

  let createValues = $state<FormValues>(defaultCreateValues());
  let criteriaRows = $state<CriterionRow[]>([emptyCriterion()]);
  let criteriaMode = $state<CriteriaMode>("structured");
  let criteriaJson = $state("");
  let validation = $state<ResearchValidation | null>(null);
  let validatedKey = $state<string | null>(null);
  let validating = $state(false);
  let preflightError = $state<string | null>(null);
  let formError = $state<string | null>(null);
  let coverage = $state<CoverageReport | null>(null);
  let archiveOpen = $state(false);
  let eraseOpen = $state(false);
  let eraseConfirmation = $state("");
  let eraseError = $state<string | null>(null);
  let eraseInput = $state<HTMLInputElement | null>(null);
  let seenRevision = $state(scopeRevision());
  let seenActive = $state(profiles().active);
  let requestedBaselineKey = $state<string | null>(null);
  let validationGeneration = 0;

  const criteria = $derived(criteriaFrom(criteriaMode, criteriaRows, criteriaJson));
  const preflightInput = $derived(buildInput(createValues));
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
  const selectedSummary = $derived(
    view.items.find((item) => item.improvement_id === view.selected) ?? null,
  );
  const step = $derived(stepOf(route().query.get("step")));
  const stepComplete = $derived({
    "pre-register": preflightInput !== null,
    preflight: preflightReady,
    submit: view.detail !== null && view.detail.state !== "created",
  } as Record<string, boolean>);

  const routeState = useRecordRoute(
    "research",
    (id) => void select(id),
    clearSelection,
  );

  onMount(() => {
    // The route binding opens a cold-linked record once; `onMount` must not
    // issue a second detail GET for the same id. The profile scope also resets
    // and reloads this store, so cleanup drops the panel's generation.
    return () => reset();
  });

  // An Overview baseline row links here with `?baseline=<id>`. Once the
  // accepted-baseline registry has loaded, read that tier's detail instead of
  // dropping the requested record id.
  $effect(() => {
    const baselineId = route().query.get("baseline");
    if (baselineId === null || baselineId === "") {
      return;
    }
    const match = view.baselines.find(
      (baseline) => baseline.baseline_id === baselineId,
    );
    if (match === undefined) {
      return;
    }
    const key = `${profiles().active}:${scopeRevision()}:${baselineId}`;
    if (requestedBaselineKey === key) {
      return;
    }
    requestedBaselineKey = key;
    void showBaseline(match.tier);
  });

  function stepOf(value: string | null): Step {
    return value === "preflight" || value === "submit" ? value : "pre-register";
  }

  function goStep(
    next: Step,
    id: string | null = recordId(),
  ): void {
    const query = new URLSearchParams(route().query);
    query.set("step", next);
    navigate("research", id ?? undefined, query);
  }

  function selectStep(next: string): void {
    goStep(stepOf(next));
  }

  function buildInput(values: FormValues): CreateImprovement | null {
    const greenCriteria = criteria.value;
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
    if (!mutable) {
      return;
    }
    goStep("preflight");
    const input = preflightInput;
    if (input === null) {
      preflightError =
        criteria.error ??
        "Complete every required field and add at least one green criterion.";
      return;
    }
    if (!holdoutConfirmed) {
      preflightError =
        "Confirm the one-shot portfolio holdout before validating.";
      return;
    }
    const key = JSON.stringify(input);
    const request = (validationGeneration += 1);
    const requestedRevision = scopeRevision();
    const requestedProfile = profiles().active;
    const current = () =>
      request === validationGeneration &&
      scopeRevision() === requestedRevision &&
      profiles().active === requestedProfile;
    validating = true;
    preflightError = null;
    formError = null;
    try {
      const [report, context] = await Promise.all([
        validateRun(input),
        inspectCoverage(input.data_version).catch(() => null),
      ]);
      if (!current()) {
        return;
      }
      validation = report;
      validatedKey = key;
      coverage = context;
    } catch (error) {
      if (!current()) {
        return;
      }
      validation = null;
      validatedKey = null;
      coverage = null;
      preflightError = errorText(error);
    } finally {
      if (request === validationGeneration) {
        validating = false;
      }
    }
  }

  async function createImprovement(values: FormValues): Promise<void> {
    if (!mutable) {
      return;
    }
    const input = buildInput(values);
    if (input === null) {
      formError =
        criteria.error ??
        "A hypothesis, data version, config, code commit, non-negative seed, and green criteria are required.";
      goStep("preflight");
      return;
    }
    if (!holdoutConfirmed) {
      formError = "Confirm the one-shot portfolio holdout before creating.";
      goStep("preflight");
      return;
    }
    if (validation === null || validatedKey !== JSON.stringify(input)) {
      formError = "Validate the preflight for these exact inputs first.";
      goStep("preflight");
      return;
    }
    formError = null;
    if (await create(input)) {
      const id = research().detail?.improvement_id ?? null;
      criteriaRows = [emptyCriterion()];
      criteriaMode = "structured";
      criteriaJson = "";
      validation = null;
      validatedKey = null;
      coverage = null;
      preflightError = null;
      createValues = defaultCreateValues();
      goStep("submit", id);
    }
  }

  // A profile switch ends every piece of local form and verification state:
  // a pre-registration validated under the old profile must not be submitted
  // under the new one.
  $effect(() => {
    const revision = scopeRevision();
    const profile = profiles().active;
    if (revision === seenRevision && profile === seenActive) {
      return;
    }
    seenRevision = revision;
    seenActive = profile;
    clearLocalForm();
    archiveOpen = false;
    eraseOpen = false;
    eraseConfirmation = "";
    eraseError = null;
  });

  function clearLocalForm(): void {
    validationGeneration += 1;
    validating = false;
    createValues = defaultCreateValues();
    criteriaRows = [emptyCriterion()];
    criteriaMode = "structured";
    criteriaJson = "";
    validation = null;
    validatedKey = null;
    coverage = null;
    preflightError = null;
    formError = null;
  }

  function newRegistration(): void {
    clearLocalForm();
    goStep("pre-register", null);
  }

  function requestArchive(): void {
    if (selectedSummary !== null) {
      archiveOpen = true;
    }
  }

  async function confirmArchive(): Promise<void> {
    if (selectedSummary !== null && mutable) {
      await archive(selectedSummary.improvement_id);
      archiveOpen = false;
    }
  }

  async function eraseSelected(): Promise<void> {
    if (selectedSummary !== null) {
      eraseConfirmation = "";
      eraseError = null;
      eraseOpen = true;
      await tick();
      eraseInput?.focus();
    }
  }

  async function confirmErase(): Promise<void> {
    const id = selectedSummary?.improvement_id;
    if (id === undefined || !mutable) {
      return;
    }
    const ok = await erase(id, eraseConfirmation);
    if (ok) {
      eraseOpen = false;
      eraseConfirmation = "";
    } else {
      eraseError = view.error;
    }
  }
</script>

<section class="research stack">
  <header class="intro" class:no-print={view.comparison !== null}>
    <div>
      <h2>Research</h2>
      <PanelGuide panel="research" />
      <p class="muted">
        Pre-registration, coupled submission, published-number comparison, and
        the explicit human decision.
      </p>
    </div>
  </header>

  {#if view.error}
    <p class="notice error" role="alert">{errorText(view.error)}</p>
  {/if}

  <div class="rules" class:no-print={view.comparison !== null}>
    <p class="rule">
      An improvement run is a coupled pipeline run. The config must carry a
      strategy; a model-tier improvement run still freezes strategy and
      portfolio.
    </p>
    <p class="rule">
      An accepted decision needs a succeeded pipeline run and canonical digest.
      Rejected, no-edge, new-hypothesis, and invalidated decisions may be
      recorded without a digest.
    </p>
    <p class="rule">
      Seeded historical baselines have no pipeline run, so their comparison
      values are unavailable. A stage artifact is never a pipeline run or a
      baseline.
    </p>
  </div>

  <section class="card workflow" class:no-print={view.comparison !== null} data-testid="research-create">
    <ResearchStepper
      {step}
      steps={STEPS}
      complete={stepComplete}
      onSelect={selectStep}
    />

    <div class="workflow-grid" class:solo={step === "submit"}>
      <div class="workflow-main">
        {#if step === "pre-register"}
          <ResearchRegistrationForm
            bind:values={createValues}
            bind:rows={criteriaRows}
            bind:criteriaMode={criteriaMode}
            bind:criteriaJson={criteriaJson}
            {tierValues}
            {partitionValues}
          />
        {:else if step === "preflight"}
          <div data-testid="research-preflight">
            <ResearchPreflight
              {validation}
              {validationCurrent}
              {preflightError}
              {coverage}
              holdout={createValues.partition === "portfolio_holdout"}
              {holdoutConfirmed}
              {formError}
              onFix={() => goStep("pre-register")}
            />
          </div>
          <ResearchRegistrationForm
            bind:values={createValues}
            bind:rows={criteriaRows}
            bind:criteriaMode={criteriaMode}
            bind:criteriaJson={criteriaJson}
            {tierValues}
            {partitionValues}
          />
        {:else}
          <div data-testid="research-submit">
            <ResearchSubmitStep
              detail={view.detail}
              onNew={newRegistration}
              onStep={selectStep}
            />
          </div>
        {/if}
      </div>

      {#if step !== "submit"}
        <ResearchRegistrationSummary
          values={createValues}
          {criteria}
          {validation}
          {validationCurrent}
          {preflightReady}
          {holdoutConfirmed}
          {step}
          {validating}
          creating={view.creating}
          onValidate={() => void validatePreflight()}
          onCreate={() => void createImprovement(createValues)}
          onNew={newRegistration}
        />
      {/if}
    </div>
  </section>

  <section class="card list-card" class:no-print={view.comparison !== null}>
    <div class="row">
      <h3>Improvement runs</h3>
      <span class="spacer"></span>
      <span class="muted small">{view.items.length} loaded</span>
    </div>
    <div data-testid="research-table">
      <ResearchRunList onOpen={(id) => routeState.visited(id)} />
    </div>
  </section>

  {#if view.detail}
    <article class="card detail-card" data-testid="research-detail">
      <div class:no-print={view.comparison !== null}>
        <ResearchRunDetail
          detail={view.detail}
          summary={selectedSummary}
          baselines={view.baselines}
          archiving={view.archiving}
          erasing={view.erasing}
          onArchive={requestArchive}
          onErase={() => void eraseSelected()}
          onStep={selectStep}
        />
      </div>
      {#if view.comparison}
        <div data-testid="research-compare">
          <ResearchComparison comparison={view.comparison} />
        </div>
      {/if}
      <div data-testid="research-decide" class:no-print={view.comparison !== null}>
        <ResearchDecision detail={view.detail} />
      </div>
    </article>
  {/if}

  <div class="grid two registries" class:no-print={view.comparison !== null}>
    <section class="card">
      <h3>Accepted baselines</h3>
      <div data-testid="baseline-table">
        <ResearchBaselines baselines={view.baselines} {tierValues} />
      </div>
      {#if view.baseline}
        <div data-testid="baseline-detail" class="card raised">
          <ResearchBaselineDetail baseline={view.baseline} />
        </div>
      {/if}
    </section>

    <section class="card">
      <h3>Invalidation tombstones</h3>
      <div data-testid="invalidation-list">
        <ResearchInvalidations invalidations={view.invalidations} />
      </div>
    </section>
  </div>

  <ConfirmDialog
    open={archiveOpen}
    title="Archive improvement run"
    message={`Archive ${selectedSummary?.improvement_id ?? "this improvement run"}? The record stays readable and its bytes are kept; only a later erase removes them.`}
    confirmLabel="Archive"
    danger={false}
    busy={view.archiving}
    command={historyArchiveSpec}
    previewValues={{
      kind: "research",
      id: selectedSummary?.improvement_id ?? "",
    }}
    onConfirm={() => void confirmArchive()}
    onCancel={() => (archiveOpen = false)}
    testId="research-archive-confirm"
  />

  <Dialog
    open={eraseOpen}
    title="Erase improvement run"
    onClose={() => (eraseOpen = false)}
    testId="research-erase-dialog"
  >
    <p>
      Erase <span class="mono">{selectedSummary?.improvement_id}</span>? This
      cannot be undone.
    </p>
    <CommandPreview
      command={historyEraseSpec}
      values={{
        kind: "research",
        id: selectedSummary?.improvement_id ?? "",
        confirm: eraseConfirmation,
      }}
    />
    {#if eraseError}
      <div class="notice error" role="alert">{eraseError}</div>
    {/if}
    <label>
      Type the exact id
      <input
        class="mono"
        data-testid="research-confirm-input"
        bind:this={eraseInput}
        bind:value={eraseConfirmation}
        aria-label="Confirmation id"
      />
    </label>
    <p class="muted small">
      The server refuses the erase unless the confirmation equals the record id.
    </p>
    {#snippet footer()}
      <button
        type="button"
        onclick={() => (eraseOpen = false)}
        disabled={view.erasing}>Cancel</button
      >
      <button
        type="button"
        class="danger"
        data-testid="research-confirm-erase"
        onclick={() => void confirmErase()}
        disabled={view.erasing || eraseConfirmation !== selectedSummary?.improvement_id || !mutable}
      >
        {view.erasing ? "Working…" : "Erase"}
      </button>
    {/snippet}
  </Dialog>
</section>

<style>
  .research {
    gap: var(--space-4);
  }

  .intro {
    display: flex;
    justify-content: space-between;
    align-items: start;
    gap: var(--space-3);
  }

  .rules {
    display: grid;
    gap: var(--space-2);
  }

  .rule {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    background: var(--field);
    border-left: 3px solid var(--accent);
    border-radius: var(--radius-2);
    font-size: var(--text-sm);
  }

  .workflow {
    gap: var(--space-3);
  }

  .workflow-grid {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(16rem, 22rem);
    gap: var(--space-3);
    align-items: start;
  }

  .workflow-grid.solo {
    grid-template-columns: minmax(0, 1fr);
  }

  .workflow-main {
    display: grid;
    gap: var(--space-3);
    min-width: 0;
  }

  .list-card,
  .detail-card {
    min-width: 0;
  }

  .registries {
    align-items: start;
  }

  @media (max-width: 1100px) {
    .workflow-grid {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
