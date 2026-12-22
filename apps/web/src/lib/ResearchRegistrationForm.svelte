<script lang="ts">
  /**
   * The pre-registration form.
   *
   * Every value is a contract option on `research.create`; the enum choices
   * and defaults come from the generated command. Analytics is a real
   * checkbox that writes a boolean in both directions, not the enum the
   * generic form derives from the `"true"|"false"` value list. The two
   * reference fields keep the one record picker.
   */
  import CommandPreview from "./CommandPreview.svelte";
  import CriteriaEditor from "./CriteriaEditor.svelte";
  import RecordPicker from "./RecordPicker.svelte";
  import type { CriteriaMode, CriterionRow } from "./criteria";
  import type { FormValue, FormValues } from "./optionForm";
  import { requireCommand } from "./screens";

  const createSpec = requireCommand("research.create");

  let {
    values = $bindable<FormValues>({}),
    rows = $bindable<CriterionRow[]>([]),
    criteriaMode = $bindable<CriteriaMode>("structured"),
    criteriaJson = $bindable(""),
    tierValues,
    partitionValues,
  }: {
    values: FormValues;
    rows: CriterionRow[];
    criteriaMode: CriteriaMode;
    criteriaJson: string;
    tierValues: readonly string[];
    partitionValues: readonly string[];
  } = $props();

  const tier = $derived(text("tier"));
  const partition = $derived(text("partition"));
  const model = $derived(tier === "model");
  const holdout = $derived(partition === "portfolio_holdout");
  const previewValues = $derived({
    ...values,
    "green-criteria":
      criteriaMode === "json" ? criteriaJson : "<structured criteria>",
  });

  function text(name: string): string {
    const raw = values[name];
    return typeof raw === "string" ? raw : "";
  }

  function flag(name: string): boolean {
    return values[name] === true;
  }

  function set(name: string, value: FormValue): void {
    values = { ...values, [name]: value };
  }

  function setPartition(next: string): void {
    values = {
      ...values,
      partition: next,
      ...(next === "portfolio_holdout" ? {} : { "confirm-holdout": false }),
    };
  }
</script>

<div class="registration">
  <div class="form-grid">
    <label>
      <span class="field-label">Tier <span class="required" aria-hidden="true">*</span></span>
      <select
        aria-label="Tier"
        required
        data-field="tier"
        data-value={JSON.stringify(tier)}
        value={tier}
        onchange={(event) => set("tier", event.currentTarget.value)}
      >
        {#each tierValues as item (item)}<option value={item}>{item}</option>{/each}
      </select>
      <small class="muted small">The tier this pre-registration changes.</small>
    </label>

    <label>
      <span class="field-label">Partition <span class="required" aria-hidden="true">*</span></span>
      <select
        aria-label="Partition"
        required
        data-field="partition"
        data-value={JSON.stringify(partition)}
        value={partition}
        onchange={(event) => setPartition(event.currentTarget.value)}
      >
        {#each partitionValues as item (item)}<option value={item}>{item}</option>{/each}
      </select>
      <small class="muted small">A tier may only use its own development or validation partition.</small>
    </label>
  </div>

  <label>
    <span class="field-label">
      Hypothesis <span class="required" aria-hidden="true">*</span>
    </span>
    <textarea
      rows="2"
      aria-label="Hypothesis"
      placeholder="One falsifiable sentence"
      data-field="hypothesis"
      data-value={JSON.stringify(text("hypothesis"))}
      value={text("hypothesis")}
      oninput={(event) => set("hypothesis", event.currentTarget.value)}
    ></textarea>
    <small class="muted small">
      State the result that would falsify the premise before the run starts.
    </small>
  </label>

  <div class="form-grid">
    <RecordPicker
      lookup="dataset"
      name="data-version"
      label="Data version"
      value={text("data-version")}
      required
      onchange={(next) => set("data-version", next)}
    />
    <RecordPicker
      lookup="config"
      name="config"
      label="Config id"
      value={text("config")}
      required
      onchange={(next) => set("config", next)}
    />
  </div>

  <div class="form-grid">
    <label>
      <span class="field-label">
        Criteria id {#if !model}<span class="required" aria-hidden="true">*</span>{/if}
      </span>
      <input
        type="text"
        aria-label="Criteria id"
        spellcheck="false"
        placeholder={model ? "optional for a model run" : "required"}
        data-field="criteria"
        data-value={JSON.stringify(text("criteria"))}
        value={text("criteria")}
        oninput={(event) => set("criteria", event.currentTarget.value)}
      />
      <small class="muted small">
        {#if model}
          Optional for a model run and required for strategy or portfolio.
        {:else}
          Required for a {tier} run.
        {/if}
        A stable reference, not a path.
      </small>
    </label>

    <label>
      <span class="field-label">
        Code commit <span class="required" aria-hidden="true">*</span>
      </span>
      <input
        type="text"
        aria-label="Code commit"
        spellcheck="false"
        placeholder="c236539f"
        data-field="code-commit"
        data-value={JSON.stringify(text("code-commit"))}
        value={text("code-commit")}
        oninput={(event) => set("code-commit", event.currentTarget.value)}
      />
      <small class="muted small">
        The repository commit under test, for example c236539f. It is recorded
        in the immutable manifest and in an invalidation tombstone.
      </small>
    </label>
  </div>

  <details class="advanced-options">
    <summary>Advanced options · seed, baseline and analytics</summary>
    <div class="form-grid">
      <label>
        <span class="field-label">Seed</span>
        <input
          type="number"
          min="0"
          step="1"
          aria-label="Seed"
          data-field="seed"
          data-value={JSON.stringify(text("seed"))}
          value={text("seed")}
          oninput={(event) => set("seed", event.currentTarget.value)}
        />
        <small class="muted small">A non-negative integer; the run is deterministic.</small>
      </label>
      <RecordPicker
        lookup="baseline"
        name="baseline"
        label="Baseline"
        value={text("baseline")}
        onchange={(next) => set("baseline", next)}
      />
      <label class="check">
        <input
          type="checkbox"
          aria-label="Analytics"
          data-field="analytics"
          data-value={JSON.stringify(flag("analytics"))}
          checked={flag("analytics")}
          onchange={(event) => set("analytics", event.currentTarget.checked)}
        />
        <span>Analytics</span>
      </label>
    </div>
    <small class="muted small">
      Sends the boolean {flag("analytics") ? "true" : "false"} with the run. Both directions are explicit.
    </small>
  </details>

  {#if holdout}
    <div class="notice warn" role="status">
      This partition opens the one-shot 2025 portfolio holdout. Validation is
      one-shot per hypothesis.
    </div>
    <label class="check">
      <input
        type="checkbox"
        aria-label="Confirm one-shot holdout"
        data-field="confirm-holdout"
        data-value={JSON.stringify(flag("confirm-holdout"))}
        checked={flag("confirm-holdout")}
        onchange={(event) => set("confirm-holdout", event.currentTarget.checked)}
      />
      <span>Confirm one-shot holdout</span>
    </label>
  {/if}

  <CriteriaEditor bind:rows bind:mode={criteriaMode} bind:json={criteriaJson} />
  <CommandPreview command={createSpec} values={previewValues} collapsible />
</div>

<style>
  .registration {
    display: grid;
    gap: var(--space-3);
  }

  .form-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(14rem, 1fr));
    gap: var(--space-3);
    align-items: start;
  }

  .field-label {
    color: var(--muted);
    font-size: var(--text-xs);
  }

  .required {
    color: var(--warn);
    margin-left: 0.15rem;
  }

  .check {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .advanced-options {
    border: 1px solid var(--line);
    padding: var(--space-2) var(--space-3);
    display: grid;
    gap: var(--space-2);
  }

  .advanced-options summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-sm);
    font-weight: 600;
  }
</style>
