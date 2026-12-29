<script lang="ts">
  /**
   * The sticky pre-registration summary and its one action bar.
   *
   * The summary reads the values the form is building; it never computes an
   * id, a status, or a metric. The create action lives here so it is visible
   * without scrolling past the preflight checks.
   */
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import { shortId } from "./runs";
  import type { CriteriaInput } from "./criteria";
  import type { FormValues } from "./optionForm";
  import type { ResearchValidation } from "./research";

  let {
    values,
    criteria,
    validation,
    validationCurrent,
    preflightReady,
    holdoutConfirmed,
    step,
    validating,
    creating,
    onValidate,
    onCreate,
    onNew,
  }: {
    values: FormValues;
    criteria: CriteriaInput;
    validation: ResearchValidation | null;
    validationCurrent: boolean;
    preflightReady: boolean;
    holdoutConfirmed: boolean;
    step: string;
    validating: boolean;
    creating: boolean;
    onValidate: () => void;
    onCreate: () => void;
    onNew: () => void;
  } = $props();

  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const tier = $derived(text("tier"));
  const partition = $derived(text("partition"));
  const model = $derived(tier === "model");
  const criterionCount = $derived(count());
  const legacy = $derived(isLegacy());
  const status = $derived(statusText());

  function text(name: string): string {
    const raw = values[name];
    return typeof raw === "string" ? raw.trim() : "";
  }

  function flag(name: string): boolean {
    return values[name] === true;
  }

  function count(): number {
    const value = criteria.value;
    if (value === null) {
      return 0;
    }
    const specs = value.criteria;
    if (Array.isArray(specs)) {
      return specs.length;
    }
    return Object.keys(value).length;
  }

  function isLegacy(): boolean {
    const value = criteria.value;
    return value !== null && !Array.isArray(value.criteria);
  }

  function version(): string {
    const value = text("data-version");
    return value === "" ? "—" : shortId(value);
  }

  function statusText(): string {
    if (preflightReady) {
      return "ready";
    }
    if (validation !== null && !validationCurrent) {
      return "inputs changed";
    }
    if (validation !== null && !validation.valid) {
      return "blocked";
    }
    return "draft";
  }

  function tone(): string {
    if (status === "ready") {
      return "ok";
    }
    if (status === "blocked") {
      return "error";
    }
    if (status === "inputs changed") {
      return "warn";
    }
    return "";
  }
</script>

<aside class="card summary" data-testid="research-summary" aria-label="Pre-registration summary">
  <div class="row">
    <h3>Pre-registration</h3>
    <span class="spacer"></span>
    <span class="badge {tone()}">{status}</span>
  </div>

  <dl class="facts">
    <div><dt>Tier</dt><dd>{tier !== "" ? tier : "—"}</dd></div>
    <div><dt>Partition</dt><dd>{partition !== "" ? partition : "—"}</dd></div>
    <div><dt>Data version</dt><dd class="mono">{version()}</dd></div>
    <div><dt>Config</dt><dd class="mono">{text("config") !== "" ? text("config") : "—"}</dd></div>
    <div>
      <dt>Criteria id</dt>
      <dd class="mono">
        {#if text("criteria") !== ""}
          {text("criteria")}
        {:else if model}
          not required for model
        {:else}
          required
        {/if}
      </dd>
    </div>
    <div><dt>Code commit</dt><dd class="mono">{text("code-commit") !== "" ? text("code-commit") : "—"}</dd></div>
    <div><dt>Baseline</dt><dd class="mono">{text("baseline") !== "" ? text("baseline") : "current accepted"}</dd></div>
    <div><dt>Seed</dt><dd class="mono">{text("seed") !== "" ? text("seed") : "0"}</dd></div>
    <div><dt>Analytics</dt><dd>{flag("analytics") ? "on (true)" : "off (false)"}</dd></div>
    <div>
      <dt>Green criteria</dt>
      <dd>
        {#if criteria.value === null}
          <span class="muted small">{criteria.error ?? "add at least one"}</span>
        {:else if legacy}
          legacy object · {criterionCount} {criterionCount === 1 ? "field" : "fields"}
        {:else}
          {criterionCount} {criterionCount === 1 ? "rule" : "rules"}
        {/if}
      </dd>
    </div>
    {#if partition === "portfolio_holdout"}
      <div>
        <dt>Holdout</dt>
        <dd>
          {#if holdoutConfirmed}
            confirmed
          {:else}
            <span class="muted small">confirmation needed</span>
          {/if}
        </dd>
      </div>
    {/if}
  </dl>

  <p class="hypothesis" title={text("hypothesis")}>
    {text("hypothesis") !== "" ? text("hypothesis") : "No hypothesis yet."}
  </p>

  {#if criteria.error !== null}
    <p class="field-error" role="alert">{criteria.error}</p>
  {/if}

  {#if validation !== null && !validationCurrent}
    <p class="notice warn" role="status">Inputs changed since this preflight; validate again.</p>
  {/if}

  {#if step === "submit"}
    <button type="button" onclick={onNew}>Start a new pre-registration</button>
  {:else}
    <div class="actions">
      <button type="button" class="ghost" disabled={validating || creating || !mutable} onclick={onValidate}>
        {validating ? "Validating…" : "Validate preflight"}
      </button>
      <button type="button" class="primary" disabled={!preflightReady || creating || !mutable} onclick={onCreate}>
        {creating ? "Creating…" : "Create pre-registration"}
      </button>
    </div>
    {#if !preflightReady}
      <p class="muted small">
        Complete the fields and criteria, then run the preflight to enable
        create for these exact inputs.
      </p>
    {/if}
    <p class="muted small">
      The preflight is read-only. Creating assigns the id and writes the
      immutable manifest.
    </p>
  {/if}
</aside>

<style>
  .summary {
    align-self: start;
    position: sticky;
    top: var(--space-3);
    z-index: 2;
    gap: var(--space-2);
  }

  .facts {
    display: grid;
    gap: var(--space-1);
    margin: 0;
  }

  .facts > div {
    display: grid;
    grid-template-columns: minmax(6.5rem, 8rem) minmax(0, 1fr);
    gap: var(--space-2);
    align-items: baseline;
    border-bottom: 1px solid var(--line);
    padding-bottom: var(--space-1);
  }

  .facts > div:last-child {
    border-bottom: 0;
  }

  dt {
    color: var(--muted);
    font-size: var(--text-xs);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--text-sm);
  }

  .hypothesis {
    font-size: var(--text-sm);
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
  }

  .actions {
    display: grid;
    gap: var(--space-2);
  }

  .field-error {
    color: var(--error-text);
    font-size: var(--text-xs);
  }

  @media (max-width: 1100px) {
    .summary {
      position: static;
      order: -1;
    }
  }
</style>
