/**
 * Validation for the simulation chart's display-window controls.
 *
 * The shell rejects a non-integer candle/context count and a context count
 * above 10,000. The browser applies the same checks without silently
 * truncating or clamping the value the operator typed.
 */

export type WindowResult =
  | { readonly ok: true; readonly candles: number; readonly contextBars: number }
  | { readonly ok: false; readonly error: string };

export const MAX_CONTEXT_BARS = 10_000;

export function validateSimulationWindow(
  candles: unknown,
  contextBars: unknown,
  windowBars: number,
): WindowResult {
  const rawCandles = typeof candles === "number" ? candles : Number(candles);
  const rawContext = typeof contextBars === "number" ? contextBars : Number(contextBars);
  if (
    !Number.isInteger(rawCandles) ||
    !Number.isInteger(rawContext) ||
    candles === "" ||
    contextBars === ""
  ) {
    return { ok: false, error: "Candles and context must be whole numbers." };
  }
  if (rawCandles < 1 || rawCandles > windowBars) {
    return {
      ok: false,
      error: `Candles must be between 1 and ${windowBars}.`,
    };
  }
  if (rawContext < 0 || rawContext > MAX_CONTEXT_BARS) {
    return {
      ok: false,
      error: `Context bars must be between 0 and ${MAX_CONTEXT_BARS}.`,
    };
  }
  return { ok: true, candles: rawCandles, contextBars: rawContext };
}
