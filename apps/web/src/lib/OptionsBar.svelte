<script lang="ts">
  /**
   * A filter bar rendered from a generated `CommandSpec`.
   *
   * The contract supplies the option names, enum values, bounds, and defaults;
   * the screen supplies the section label and what to do when a value changes.
   * Every control carries the raw value in `data-value`, so the conformance
   * corpus can compare the filter with the same option on the shell.
   */
  import type { CommandSpec } from "./generated/contract";
  import {
    effectiveValues,
    formFields,
    initialValues,
    type FormField,
    type FormValue,
    type FormValues,
  } from "./optionForm";
  import { jsonValue } from "./recordView";

  let {
    command,
    only,
    values = $bindable<FormValues>({}),
    busy = false,
    prefix,
    testIds,
    onChange,
  }: {
    command: CommandSpec;
    only?: readonly string[];
    values?: FormValues;
    busy?: boolean;
    prefix: string;
    testIds?: Readonly<Record<string, string>>;
    onChange?: (values: FormValues) => void;
  } = $props();

  const fields = $derived(formFields(command, only));
  const defaults = $derived(initialValues(fields));
  const current = $derived(effectiveValues(fields, values, defaults));

  function aria(field: FormField): string {
    return `${prefix} ${field.name.replace(/[-_]/g, " ")}`;
  }

  function dataValue(field: FormField): string {
    return jsonValue(current[field.name]);
  }

  function set(field: FormField, next: FormValue): void {
    const updated = { ...values, [field.name]: next };
    values = updated;
    onChange?.(updated);
  }
</script>

<div class="row filters" aria-label={`${prefix} filters`}>
  {#each fields as field (field.name)}
    <label>
      <span class="muted small">{field.label}</span>
      {#if field.control === "enum"}
        <select
          data-field={field.name}
          data-value={dataValue(field)}
          data-testid={testIds?.[field.name]}
          aria-label={aria(field)}
          disabled={busy}
          value={String(current[field.name] ?? "")}
          onchange={(event) => set(field, event.currentTarget.value)}
        >
          <option value="">all</option>
          {#each field.values as option (option)}
            <option value={option}>{option}</option>
          {/each}
        </select>
      {:else if field.control === "boolean"}
        <input
          type="checkbox"
          data-field={field.name}
          data-value={dataValue(field)}
          data-testid={testIds?.[field.name]}
          aria-label={aria(field)}
          disabled={busy}
          checked={current[field.name] === true}
          onchange={(event) => set(field, event.currentTarget.checked)}
        />
      {:else}
        <input
          type={field.control === "number" ? "number" : "text"}
          data-field={field.name}
          data-value={dataValue(field)}
          data-testid={testIds?.[field.name]}
          aria-label={aria(field)}
          disabled={busy}
          min={field.min ?? undefined}
          max={field.max ?? undefined}
          class="mono"
          spellcheck="false"
          value={String(current[field.name] ?? "")}
          onchange={(event) => set(field, event.currentTarget.value)}
        />
      {/if}
    </label>
  {/each}
</div>

<style>
  .filters {
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  label {
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }

  select,
  input {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.25rem 0.45rem;
  }

  input[type="number"] {
    width: 5rem;
  }
</style>
