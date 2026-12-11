<script lang="ts">
  /**
   * The structured simulation criteria editor.
   *
   * The server owns the criteria schema; this editor exposes only the
   * documented window and check overrides. Empty fields keep the server's
   * documented default, and the serialized text is shown before it is recorded.
   */
  import {
    simulationCriteriaText,
    type SimulationCriteriaForm,
  } from "./simulationCriteria";

  let {
    form = $bindable(),
  }: { form: SimulationCriteriaForm } = $props();

  const encoded = $derived(simulationCriteriaText(form));

  interface NumberField {
    key: NumericKey;
    label: string;
    hint: string;
    min: number;
    step: number;
  }

  type NumericKey =
    | "window_bars"
    | "min_windows"
    | "max_windows"
    | "overlap_bars"
    | "horizon_bars"
    | "confirmation_bars"
    | "cost_bps";

  const FIELDS: readonly NumberField[] = [
    { key: "window_bars", label: "Window bars", hint: "bars per window", min: 0, step: 1 },
    { key: "min_windows", label: "Minimum windows", hint: "fewest selected", min: 0, step: 1 },
    { key: "max_windows", label: "Maximum windows", hint: "most selected", min: 0, step: 1 },
    { key: "overlap_bars", label: "Overlap bars", hint: "shared bars", min: 0, step: 1 },
    { key: "horizon_bars", label: "Horizon bars", hint: "held after entry", min: 0, step: 1 },
    {
      key: "confirmation_bars",
      label: "Confirmation bars",
      hint: "between event and entry",
      min: 0,
      step: 1,
    },
    { key: "cost_bps", label: "Round-trip cost", hint: "basis points", min: 0, step: 0.1 },
  ];
</script>

<div
  class="criteria"
  data-testid="sim-create-criteria"
  data-field="criteria"
  data-value={JSON.stringify(encoded.text)}
>
  <div class="head">
    <h4>Criteria</h4>
    <span class="muted small">
      Pre-registered thresholds. An empty field keeps the server default.
    </span>
  </div>

  <div class="grid">
    {#each FIELDS as field (field.key)}
      <label>
        <span class="muted small">{field.label}</span>
        <input
          type="number"
          min={field.min}
          step={field.step}
          inputmode="decimal"
          placeholder={field.hint}
          bind:value={form[field.key]}
          data-field={`criteria.${field.key}`}
          data-value={JSON.stringify(form[field.key])}
        />
      </label>
    {/each}

    <label>
      <span class="muted small">Control set</span>
      <select
        bind:value={form.control}
        data-field="criteria.control"
        data-value={JSON.stringify(form.control)}
      >
        <option value="">server default</option>
        <option value="event">event</option>
        <option value="bars">bars</option>
      </select>
    </label>

    <label>
      <span class="muted small">Indicator panel</span>
      <select
        bind:value={form.panel}
        data-field="criteria.panel"
        data-value={JSON.stringify(form.panel)}
      >
        <option value="">server default</option>
        <option value="rsi">rsi</option>
        <option value="rvol">rvol</option>
        <option value="adx">adx</option>
      </select>
    </label>
  </div>

  {#if encoded.error}
    <p class="notice error small" role="alert" data-testid="sim-create-criteria-error">
      {encoded.error}
    </p>
  {:else if encoded.text === ""}
    <p class="muted small" data-testid="sim-create-criteria-empty">
      Choose at least one criterion; the server records the ones you set.
    </p>
  {:else}
    <details class="wire">
      <summary class="muted small">Criteria to record</summary>
      <code class="mono small">{encoded.text}</code>
    </details>
  {/if}
</div>

<style>
  .criteria {
    display: grid;
    gap: 0.5rem;
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: 0.5rem;
  }

  h4 {
    margin: 0;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
    gap: 0.5rem;
  }

  label {
    display: grid;
    gap: 0.2rem;
  }

  input,
  select {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.35rem 0.5rem;
    width: 100%;
  }

  .wire {
    border-top: 1px dashed var(--line);
    padding-top: 0.35rem;
  }

  .wire code {
    display: block;
    overflow-wrap: anywhere;
    margin-top: 0.25rem;
  }
</style>
