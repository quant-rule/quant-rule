/**
 * Form fields derived from a generated `CommandSpec`.
 *
 * The screen supplies presentation (labels, placeholders, a submit label); the
 * contract supplies every option and positional, its type, requiredness,
 * default, enum values, and bounds. A missing or mistyped field is therefore a
 * generated-surface defect, not a screen decision.
 */

import type { CommandSpec } from "./generated/contract";

/** One value a control holds before the payload is built. */
export type FormValue = string | boolean | File | null;

/** Every rendered field's current value, keyed by field name. */
export type FormValues = Record<string, FormValue>;

/** The control one field renders. */
export type ControlKind = "text" | "number" | "enum" | "boolean" | "file" | "json";

/** One option or positional rendered by the form. */
export interface FormField {
  readonly name: string;
  readonly label: string;
  readonly kind: "option" | "positional";
  readonly type: string;
  readonly control: ControlKind;
  readonly required: boolean;
  readonly defaultValue: string | null;
  readonly values: readonly string[];
  readonly min: number | null;
  readonly max: number | null;
  readonly lookup: string | null;
}

/** The payload a submit handler receives, split by the contract's two kinds. */
export interface FormPayload {
  readonly options: Record<string, string | boolean>;
  readonly positionals: Record<string, string | File>;
}

/** A stable label for a field name. */
export function labelFor(name: string): string {
  const spaced = name.replace(/[-_]/g, " ");
  return spaced.length === 0 ? name : spaced[0]!.toUpperCase() + spaced.slice(1);
}

function controlFor(
  type: string,
  kind: "value" | "flag",
  values: readonly string[],
): ControlKind {
  if (kind === "flag") {
    return "boolean";
  }
  if (type === "file") {
    return "file";
  }
  if (type === "enum" || values.length > 0) {
    return "enum";
  }
  if (type === "integer" || type === "number") {
    return "number";
  }
  if (type === "json") {
    return "json";
  }
  return "text";
}

/**
 * Every field the form renders, positionals first and options second.
 *
 * `only` restricts the set to named fields while keeping the contract's order
 * and metadata; a screen that composes one option separately passes one name.
 */
export function formFields(
  command: CommandSpec,
  only?: readonly string[],
): FormField[] {
  const wanted = only === undefined ? null : new Set(only);
  const fields: FormField[] = [];
  for (const positional of command.positionals) {
    if (wanted !== null && !wanted.has(positional.name)) {
      continue;
    }
    fields.push({
      name: positional.name,
      label: labelFor(positional.name),
      kind: "positional",
      type: positional.type,
      control: controlFor(positional.type, "value", positional.values),
      required: positional.required,
      defaultValue: null,
      values: positional.values,
      min: null,
      max: null,
      lookup: positional.lookup,
    });
  }
  for (const option of command.options) {
    if (wanted !== null && !wanted.has(option.name)) {
      continue;
    }
    fields.push({
      name: option.name,
      label: labelFor(option.name),
      kind: "option",
      type: option.type,
      control: controlFor(option.type, option.kind, option.values),
      required: option.required,
      defaultValue: option.default,
      values: option.values,
      min: option.min,
      max: option.max,
      lookup: option.lookup,
    });
  }
  return fields;
}

/** The value a field holds before the user edits it. */
export function initialValues(fields: readonly FormField[]): FormValues {
  const values: FormValues = {};
  for (const field of fields) {
    if (field.control === "boolean") {
      values[field.name] = false;
    } else if (field.defaultValue !== null) {
      values[field.name] = field.defaultValue;
    } else {
      values[field.name] = "";
    }
  }
  return values;
}

/** Merge the current values over the contract defaults. */
export function effectiveValues(
  fields: readonly FormField[],
  current: FormValues,
  defaults: FormValues = initialValues(fields),
): FormValues {
  const values: FormValues = {};
  for (const field of fields) {
    const raw = current[field.name];
    values[field.name] = raw === undefined ? (defaults[field.name] ?? "") : raw;
  }
  return values;
}

/** Whether a required field is still empty. */
export function isBlank(value: FormValue): boolean {
  return value === null || value === "" || value === undefined;
}

/** Whether every required field carries a value. */
export function complete(fields: readonly FormField[], values: FormValues): boolean {
  return fields.every((field) => !field.required || !isBlank(values[field.name]));
}

/** Split the values into the option and positional maps the command accepts. */
export function formPayload(
  fields: readonly FormField[],
  values: FormValues,
): FormPayload {
  const options: Record<string, string | boolean> = {};
  const positionals: Record<string, string | File> = {};
  for (const field of fields) {
    const raw = values[field.name];
    if (field.kind === "option") {
      options[field.name] =
        typeof raw === "boolean" ? raw : typeof raw === "string" ? raw : "";
    } else if (raw instanceof File) {
      positionals[field.name] = raw;
    } else {
      positionals[field.name] = typeof raw === "string" ? raw : "";
    }
  }
  return { options, positionals };
}
