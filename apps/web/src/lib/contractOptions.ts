/**
 * Contract option access for browser controls.
 *
 * A control reads its default, enum values, and bounds here so the browser and
 * the shell parser apply the same generated command contract.
 */
import { commandById, type CommandId, type OptionSpec } from "./generated/contract";

/** The option specification of one command, when the contract names it. */
export function option(commandId: CommandId, name: string): OptionSpec | undefined {
  return commandById(commandId)?.options.find((item) => item.name === name);
}

/** The declared default, or null when the contract has no default. */
export function optionDefault(commandId: CommandId, name: string): string | null {
  return option(commandId, name)?.default ?? null;
}

/** The declared enum values, in contract order. */
export function optionValues(commandId: CommandId, name: string): readonly string[] {
  return option(commandId, name)?.values ?? [];
}

/** The declared numeric minimum, or null. */
export function optionMin(commandId: CommandId, name: string): number | null {
  return option(commandId, name)?.min ?? null;
}

/** The declared numeric maximum, or null. */
export function optionMax(commandId: CommandId, name: string): number | null {
  return option(commandId, name)?.max ?? null;
}
