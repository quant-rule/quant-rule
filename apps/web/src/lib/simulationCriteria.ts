/**
 * The simulation criteria form.
 *
 * The server records criteria as text, and when that text is a JSON object in
 * its documented shape it uses the values for window selection and the check.
 * The browser edits a small labelled set of those documented fields and
 * serializes them; it never invents a key the server does not accept.
 */

export interface SimulationCriteriaForm {
  window_bars: string | number;
  min_windows: string | number;
  max_windows: string | number;
  overlap_bars: string | number;
  horizon_bars: string | number;
  confirmation_bars: string | number;
  cost_bps: string | number;
  control: "" | "event" | "bars";
  panel: "" | "rsi" | "rvol" | "adx";
}

/** A form with every documented default left implicit. */
export function emptySimulationCriteria(): SimulationCriteriaForm {
  return {
    window_bars: "",
    min_windows: "",
    max_windows: "",
    overlap_bars: "",
    horizon_bars: "",
    confirmation_bars: "",
    cost_bps: "",
    control: "",
    panel: "",
  };
}

type IntegerKey =
  | "window_bars"
  | "min_windows"
  | "max_windows"
  | "overlap_bars"
  | "horizon_bars"
  | "confirmation_bars";

const WINDOW_KEYS: readonly IntegerKey[] = [
  "window_bars",
  "min_windows",
  "max_windows",
  "overlap_bars",
];

const CHECK_KEYS: readonly IntegerKey[] = ["horizon_bars", "confirmation_bars"];

/** The wire text for the edited form, or the first field that cannot encode. */
export function simulationCriteriaText(form: SimulationCriteriaForm): {
  text: string;
  error: string | null;
} {
  const window: Record<string, number> = {};
  const check: Record<string, number | string> = {};
  for (const key of [...WINDOW_KEYS, ...CHECK_KEYS]) {
    // A number input binds a number in Svelte, so coerce before trimming.
    const raw = String(form[key] ?? "").trim();
    if (raw === "") {
      continue;
    }
    const value = Number(raw);
    if (!Number.isInteger(value) || value < 0) {
      return { text: "", error: `${key.replaceAll("_", " ")} must be a non-negative whole number.` };
    }
    if (WINDOW_KEYS.includes(key)) {
      window[key] = value;
    } else {
      check[key] = value;
    }
  }
  const cost = String(form.cost_bps ?? "").trim();
  if (cost !== "") {
    const value = Number(cost);
    if (!Number.isFinite(value) || value < 0) {
      return { text: "", error: "Cost must be a finite, non-negative number of basis points." };
    }
    check.cost_bps = value;
  }
  if (form.control !== "") {
    check.control = form.control;
  }

  const document: Record<string, unknown> = {};
  if (Object.keys(window).length > 0) {
    document.window = window;
  }
  if (Object.keys(check).length > 0) {
    document.check = check;
  }
  if (form.panel !== "") {
    document.panel = form.panel;
  }
  return {
    text: Object.keys(document).length === 0 ? "" : JSON.stringify(document),
    error: null,
  };
}

/** Whether a field carries an incomplete or non-numeric value. */
export function simulationCriteriaInvalid(form: SimulationCriteriaForm): boolean {
  return simulationCriteriaText(form).error !== null;
}
