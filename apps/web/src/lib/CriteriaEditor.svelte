<script lang="ts">
  /**
   * The structured green-criteria editor.
   *
   * The server validates the schema; this editor only produces the documented
   * `{ criteria: [...] }` object. The metric control is a picker of the
   * published `RunMetrics` numeric fields, so a typo cannot enter a
   * pre-registration. The JSON escape hatch carries a legacy free-form object
   * unchanged, and a structured JSON object is held to the same names.
   */

  import {
    CRITERIA_METRICS,
    CRITERIA_OPERATORS,
    criterionIssues,
    emptyCriterion,
    metricUnit,
    parseCriteriaJson,
    rowsFromCriteria,
    structuredCriteriaJson,
    type CriteriaMode,
    type CriterionRow,
  } from "./criteria";

  let {
    rows = $bindable<CriterionRow[]>([]),
    mode = $bindable<CriteriaMode>("structured"),
    json = $bindable(""),
  }: {
    rows: CriterionRow[];
    mode: CriteriaMode;
    json: string;
  } = $props();

  const issues = $derived(criterionIssues(rows));
  const jsonError = $derived(mode === "json" ? parseCriteriaJson(json).error : null);
  let switchError = $state<string | null>(null);

  function message(index: number, field: "metric" | "target"): string {
    return issues.find((item) => item.row === index && item.field === field)?.message ?? "";
  }

  function setField(index: number, field: keyof CriterionRow, value: string): void {
    rows = rows.map((row, at) => (at === index ? { ...row, [field]: value } : row));
  }

  function pickMetric(index: number): void {
    rows = rows.map((row, at) =>
      at === index
        ? { ...row, unit: row.metric.trim() === "" ? "" : metricUnit(row.metric) }
        : row,
    );
  }

  function add(): void {
    rows = [...rows, emptyCriterion()];
  }

  function remove(index: number): void {
    rows = rows.filter((_, at) => at !== index);
  }

  function useStructured(): void {
    if (mode === "structured") {
      return;
    }
    const parsed = parseCriteriaJson(json);
    const next = rowsFromCriteria(parsed.value);
    if (next === null) {
      switchError =
        parsed.error ??
        "This object has no structured rows; keep the JSON escape hatch for a legacy shape.";
      return;
    }
    rows = next;
    mode = "structured";
    switchError = null;
  }

  function useJson(): void {
    if (mode === "json") {
      return;
    }
    json = structuredCriteriaJson(rows);
    mode = "json";
    switchError = null;
  }
</script>

<div class="criteria" data-testid="criteria-editor">
  <div class="row head">
    <h4>Green criteria</h4>
    <span class="spacer"></span>
    <div class="row tight" role="group" aria-label="Criteria editor mode">
      <button
        type="button"
        class="ghost"
        aria-pressed={mode === "structured"}
        class:selected={mode === "structured"}
        onclick={useStructured}
      >
        Structured
      </button>
      <button
        type="button"
        class="ghost"
        aria-pressed={mode === "json"}
        class:selected={mode === "json"}
        onclick={useJson}
      >
        JSON (legacy)
      </button>
    </div>
    {#if mode === "structured"}
      <button type="button" class="ghost" onclick={add}>Add criterion</button>
    {/if}
  </div>

  <p class="muted small">
    Each row is one pre-registered rule. Pick a published metric; the server
    evaluates the rule against the published comparison.
  </p>

  {#if switchError}
    <p class="field-error" role="alert">{switchError}</p>
  {/if}

  {#if mode === "structured"}
    {#if rows.length === 0}
      <p class="muted small">Add at least one criterion to pre-register.</p>
    {:else}
      <div class="table-scroll">
        <table>
          <thead>
            <tr>
              <th>Metric</th>
              <th>Operator</th>
              <th>Target</th>
              <th>Unit</th>
              <th><span class="visually-hidden">Actions</span></th>
            </tr>
          </thead>
          <tbody>
            {#each rows as row, index (index)}
              <tr>
                <td>
                  <div class="cell">
                    <select
                      aria-label={`Criterion ${index + 1} metric`}
                      aria-invalid={message(index, "metric") !== "" ? "true" : undefined}
                      aria-describedby={message(index, "metric") !== ""
                        ? `criterion-${index}-metric-error`
                        : undefined}
                      data-field={`criteria[${index}].metric`}
                      data-value={JSON.stringify(row.metric)}
                      value={row.metric}
                      onchange={(event) => {
                        setField(index, "metric", event.currentTarget.value);
                        pickMetric(index);
                      }}
                    >
                      <option value="">Select a published metric…</option>
                      {#each CRITERIA_METRICS as field (field.name)}
                        <option value={field.name}>
                          {field.name} · {metricUnit(field.name)}
                        </option>
                      {/each}
                    </select>
                    {#if message(index, "metric") !== ""}
                      <span
                        class="field-error"
                        id={`criterion-${index}-metric-error`}
                        role="alert"
                      >
                        {message(index, "metric")}
                      </span>
                    {/if}
                  </div>
                </td>
                <td>
                  <select
                    aria-label={`Criterion ${index + 1} operator`}
                    data-field={`criteria[${index}].operator`}
                    data-value={JSON.stringify(row.operator)}
                    value={row.operator}
                    onchange={(event) =>
                      setField(index, "operator", event.currentTarget.value)}
                  >
                    {#each CRITERIA_OPERATORS as operator (operator)}
                      <option value={operator}>{operator}</option>
                    {/each}
                  </select>
                </td>
                <td>
                  <div class="cell">
                    <input
                      aria-label={`Criterion ${index + 1} target`}
                      aria-invalid={message(index, "target") !== "" ? "true" : undefined}
                      aria-describedby={message(index, "target") !== ""
                        ? `criterion-${index}-target-error`
                        : undefined}
                      type="text"
                      inputmode="decimal"
                      placeholder="1.2"
                      data-field={`criteria[${index}].target`}
                      data-value={JSON.stringify(row.target)}
                      value={row.target}
                      oninput={(event) =>
                        setField(index, "target", event.currentTarget.value)}
                    />
                    {#if message(index, "target") !== ""}
                      <span
                        class="field-error"
                        id={`criterion-${index}-target-error`}
                        role="alert"
                      >
                        {message(index, "target")}
                      </span>
                    {/if}
                  </div>
                </td>
                <td>
                  <input
                    aria-label={`Criterion ${index + 1} unit`}
                    placeholder={row.metric === "" ? "ratio" : metricUnit(row.metric)}
                    data-field={`criteria[${index}].unit`}
                    data-value={JSON.stringify(row.unit)}
                    value={row.unit}
                    oninput={(event) =>
                      setField(index, "unit", event.currentTarget.value)}
                  />
                </td>
                <td class="actions">
                  <button
                    type="button"
                    class="ghost"
                    aria-label={`Remove criterion ${index + 1}`}
                    onclick={() => remove(index)}
                  >
                    Remove
                  </button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      {#if issues.length > 0}
        <p class="field-error" role="alert">
          {issues.length} criterion {issues.length === 1 ? "field needs" : "fields need"}
          attention before preflight.
        </p>
      {/if}
    {/if}
  {:else}
    <label>
      <span class="muted small">Green criteria JSON</span>
      <textarea
        rows="6"
        aria-label="Green criteria JSON"
        aria-invalid={jsonError !== null ? "true" : undefined}
        spellcheck="false"
        placeholder={'{"criteria": [{"metric": "profit_factor", "operator": "gte", "target": 1.2, "unit": "ratio"}]}'}
        data-field="green-criteria"
        data-value={JSON.stringify(json)}
        bind:value={json}
      ></textarea>
    </label>
    {#if jsonError}
      <p class="field-error" role="alert">{jsonError}</p>
    {:else}
      <p class="muted small">
        A structured object is scoreable. A legacy object such as
        <code>{'{"return_target": 0.1}'}</code> is recorded but not scored.
      </p>
    {/if}
  {/if}
</div>

<style>
  .criteria {
    display: grid;
    gap: var(--space-2);
  }

  .head {
    align-items: center;
  }

  .head button.selected {
    border-color: var(--accent);
    color: var(--accent);
  }

  .cell {
    display: grid;
    gap: var(--space-1);
  }

  .field-error {
    color: var(--error-text);
    font-size: var(--text-xs);
  }

  td.actions {
    white-space: nowrap;
    text-align: right;
  }

  code {
    color: var(--text);
  }
</style>
