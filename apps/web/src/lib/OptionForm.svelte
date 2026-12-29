<script lang="ts">
  /**
   * A form rendered from a generated `CommandSpec`.
   *
   * The contract supplies every option and positional; the screen supplies
   * presentation only. `value` is bindable, so a screen can read the current
   * values (for a row action) or receive them through `onSubmit`.
   */
  import CommandPreview from "./CommandPreview.svelte";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import type { CommandSpec } from "./generated/contract";
  import {
    complete,
    effectiveValues,
    formFields,
    formPayload,
    initialValues,
    type FormField,
    type FormPayload,
    type FormValue,
    type FormValues,
  } from "./optionForm";
  import { jsonValue } from "./recordView";
  import RecordPicker from "./RecordPicker.svelte";

  let {
    command,
    only,
    value = $bindable({}),
    labels,
    placeholders,
    previewValues,
    submitLabel = "Submit",
    disabled = false,
    resetKey = 0,
    onSubmit,
  }: {
    command: CommandSpec;
    only?: readonly string[];
    value?: FormValues;
    labels?: Readonly<Record<string, string>>;
    placeholders?: Readonly<Record<string, string>>;
    /** Values the form does not own but the equivalent command needs. */
    previewValues?: FormValues;
    submitLabel?: string | null;
    disabled?: boolean;
    resetKey?: number;
    onSubmit?: (payload: FormPayload, values: FormValues) => void;
  } = $props();

  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const fields = $derived(formFields(command, only));
  const defaults = $derived(initialValues(fields));
  const values = $derived(effectiveValues(fields, value, defaults));
  const previewInput = $derived({ ...values, ...previewValues });
  const canSubmit = $derived(!disabled && mutable && complete(fields, values));

  function current(field: FormField): FormValue {
    const raw = value[field.name];
    return raw === undefined ? (defaults[field.name] ?? "") : raw;
  }

  function set(field: FormField, next: FormValue): void {
    value = { ...value, [field.name]: next };
  }

  function dataValue(field: FormField): string {
    const raw = current(field);
    if (field.control === "file") {
      return jsonValue(raw instanceof File ? raw.name : null);
    }
    return jsonValue(raw);
  }

  function hint(field: FormField): string {
    const parts: string[] = [field.required ? "Required" : "Optional"];
    if (field.defaultValue !== null) {
      parts.push(`Default: ${field.defaultValue}`);
    }
    if (field.min !== null && field.max !== null) {
      parts.push(`${field.min}–${field.max}`);
    } else if (field.min !== null) {
      parts.push(`Min ${field.min}`);
    } else if (field.max !== null) {
      parts.push(`Max ${field.max}`);
    }
    if (field.values.length > 0) {
      parts.push(field.values.join(" | "));
    }
    return parts.join(" · ");
  }

  function placeholder(field: FormField): string {
    return placeholders?.[field.name] ?? (field.required ? "" : "Optional");
  }

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (!canSubmit) {
      return;
    }
    onSubmit?.(formPayload(fields, values), values);
  }
</script>

<form class="option-form" onsubmit={submit}>
  {#key resetKey}
    {#each fields as field (field.name)}
      {#if field.lookup !== null}
        <div class="field">
          <RecordPicker
            lookup={field.lookup}
            name={field.name}
            label={labels?.[field.name] ?? field.label}
            value={String(current(field))}
            required={field.required}
            onchange={(next) => set(field, next)}
          />
          <small class="hint">{hint(field)}</small>
        </div>
      {:else}
        <label class="field" class:flag={field.control === "boolean"}>
          <span class="field-label">
            {labels?.[field.name] ?? field.label}
            {#if field.required}<span class="required" aria-hidden="true">*</span>{/if}
          </span>
          {#if field.control === "enum"}
          <select
            data-field={field.name}
            data-value={dataValue(field)}
            aria-label={labels?.[field.name] ?? field.label}
            required={field.required}
            onchange={(event) => set(field, event.currentTarget.value)}
          >
            <option value="" selected={String(current(field)) === ""} disabled={field.required}>
              {field.required ? "Select…" : "Any"}
            </option>
            {#each field.values as option (option)}
              <option value={option} selected={String(current(field)) === option}>
                {option}
              </option>
            {/each}
          </select>
        {:else if field.control === "boolean"}
          <input
            type="checkbox"
            data-field={field.name}
            data-value={dataValue(field)}
            aria-label={labels?.[field.name] ?? field.label}
            checked={current(field) === true}
            onchange={(event) => set(field, event.currentTarget.checked)}
          />
        {:else if field.control === "file"}
          <input
            type="file"
            data-field={field.name}
            data-value={dataValue(field)}
            aria-label={labels?.[field.name] ?? field.label}
            required={field.required}
            onchange={(event) => set(field, event.currentTarget.files?.[0] ?? null)}
          />
        {:else if field.control === "json"}
          <textarea
            rows="4"
            data-field={field.name}
            data-value={dataValue(field)}
            aria-label={labels?.[field.name] ?? field.label}
            placeholder={placeholder(field)}
            spellcheck="false"
            value={String(current(field))}
            oninput={(event) => set(field, event.currentTarget.value)}
          ></textarea>
        {:else}
          <input
            type={field.control === "number" ? "number" : "text"}
            data-field={field.name}
            data-value={dataValue(field)}
            aria-label={labels?.[field.name] ?? field.label}
            required={field.required}
            min={field.min ?? undefined}
            max={field.max ?? undefined}
            placeholder={placeholder(field)}
            spellcheck="false"
            value={String(current(field))}
            oninput={(event) => set(field, event.currentTarget.value)}
          />
        {/if}
          <small class="hint">{hint(field)}</small>
        </label>
      {/if}
    {/each}
  {/key}
  {#if command.preview === "form"}
    <CommandPreview {command} values={previewInput} collapsible />
  {/if}
  {#if submitLabel !== null}
    <button type="submit" disabled={!canSubmit}>{submitLabel}</button>
  {/if}
</form>

<style>
  .option-form {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem 1rem;
    align-items: flex-end;
  }

  .field {
    display: grid;
    gap: 0.25rem;
    min-width: 12rem;
  }

  .field.flag {
    grid-auto-flow: column;
    justify-content: start;
    align-items: center;
    column-gap: 0.45rem;
  }

  .field-label {
    color: var(--muted);
    font-size: 0.78rem;
  }

  .required {
    color: var(--warn);
    margin-left: 0.15rem;
  }

  .hint {
    color: var(--muted);
    font-size: 0.72rem;
  }

  input,
  select,
  textarea {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.35rem 0.5rem;
  }

  textarea {
    min-width: 24rem;
    font-family: var(--mono);
  }

  button {
    align-self: flex-end;
  }
</style>
