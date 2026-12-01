/**
 * Read a generated option value from a filter bar's form state.
 *
 * The contract owns the enum values, the bounds, and the default. A screen
 * passes the value back only when the generated option names it, so a hand
 * written list cannot drift from the command it appears to filter by.
 */

import type { CommandSpec } from "./generated/contract";
import type { FormValues } from "./optionForm";

/** One optional enum or text option, or undefined when it is blank or unknown. */
export function optionText(
  command: CommandSpec,
  values: FormValues,
  name: string,
): string | undefined {
  const raw = values[name];
  if (typeof raw !== "string" || raw.trim() === "") {
    return undefined;
  }
  const option = command.options.find((item) => item.name === name);
  if (option === undefined || option.values.length === 0) {
    return raw.trim();
  }
  return option.values.includes(raw) ? raw : undefined;
}

/** The option's positive-integer value, bounded by the contract and defaulted from it. */
export function optionLimit(command: CommandSpec, values: FormValues): number {
  const option = command.options.find((item) => item.name === "limit");
  const parsed =
    typeof values.limit === "number"
      ? values.limit
      : typeof values.limit === "string"
        ? Number(values.limit)
        : Number.NaN;
  const fallback =
    option?.default === null || option?.default === undefined
      ? 1
      : Number(option.default);
  const min = option?.min ?? 1;
  const max = option?.max ?? Number.MAX_SAFE_INTEGER;
  return Number.isInteger(parsed) && parsed >= min ? Math.min(parsed, max) : fallback;
}
