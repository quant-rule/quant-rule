/**
 * The pure equivalent-command builder.
 *
 * The contract supplies the command name, positionals, and options; the form
 * supplies the current values. A file is never rendered as a client path: the
 * browser does not send one, so the preview keeps the positional placeholder.
 */

import type { CommandSpec } from "./generated/contract";
import type { FormValues } from "./optionForm";

const SAFE = /^[A-Za-z0-9_./:@%+=,-]+$/;

function shellValue(value: string): string {
  if (SAFE.test(value)) {
    return value;
  }
  return `'${value.replace(/'/g, `'\\''`)}'`;
}

function valueOf(values: FormValues, name: string): string {
  const raw = values[name];
  return typeof raw === "string" ? raw : "";
}

/** Build the equivalent `quantrule ...` command for the current form values. */
export function previewCommand(command: CommandSpec, values: FormValues): string {
  const parts = ["quantrule", command.name];
  for (const positional of command.positionals) {
    const raw = values[positional.name];
    if (raw instanceof File) {
      parts.push(`<${positional.name}>`);
      continue;
    }
    const value = valueOf(values, positional.name);
    parts.push(value === "" ? `<${positional.name}>` : shellValue(value));
  }
  for (const option of command.options) {
    const raw = values[option.name];
    if (option.kind === "flag") {
      if (raw === true) {
        parts.push(`--${option.name}`);
      }
      continue;
    }
    const value = valueOf(values, option.name);
    if (value !== "") {
      parts.push(`--${option.name}`, shellValue(value));
    }
  }
  return parts.join(" ");
}
