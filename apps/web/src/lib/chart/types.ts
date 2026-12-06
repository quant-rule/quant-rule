/**
 * The simulation chart's input and output types.
 *
 * The series endpoint returns numbers and codes only. The chart keeps those
 * shapes verbatim and maps a code to a word at render time through
 * `labels.generated.ts`; it never invents a reading.
 */

/** Whether a mark records an entry or an exit. */
export type MarkAction = "entry" | "exit";

/** Whether a mark is a good or bad example; the oracle may also be neutral. */
export type MarkQuality = "good" | "bad" | "neutral";

/** The direction a mark refers to. */
export type Side = "long" | "short";

/** Who produced a mark. */
export type MarkOrigin = "human" | "oracle";

/** One candle in a simulation window. */
export interface ChartCandle {
  /** The position inside the returned slice. */
  bar: number;
  /** The bundle bar identity. */
  absolute_bar: number;
  /** The bar open time, RFC 3339 UTC. */
  time: string;
  /** The mark-window position, null for a read-only context candle. */
  window_bar: number | null;
  /** Whether the candle is context. */
  context: boolean;
  /** Whether the mark command accepts the candle. */
  markable: boolean;
  open: number;
  high: number;
  low: number;
  close: number;
  /** A missing volume is null and is distinct from zero. */
  volume: number | null;
  /** The bar open time, when the series publishes one. */
  time_utc?: string | number | null;
  /** The bar open time, when the series publishes one. */
  bar_time?: string | number | null;
  /** The bar open time in Unix seconds, when the series publishes it. */
  timestamp?: string | number | null;
}

/** One published event, in the model's numeric record shape. */
export interface ChartEvent {
  event_code: number;
  event_type: number;
  event_subtype_code: number;
  source_code: number;
  occurred_bar_index: number;
  available_bar_index: number;
  /** -1 bearish, 0 neutral, +1 bullish. */
  direction_code: number;
}

/** One confirmed swing level. */
export interface ChartLevel {
  reference_code: number;
  scale_code: number;
  kind_code: number;
  price: number;
  occurred_bar_index: number;
  available_bar_index: number;
}

/** The one indicator panel a window carries. */
export interface IndicatorPanel {
  indicator_code: number;
  values: (number | null)[];
}

/** The series for one chart window, as the endpoint publishes it. */
export interface ChartSeries {
  sim_id: string;
  chart: number;
  timeframe_secs: number;
  window_bars: number;
  context_bars: number;
  marking_start: number;
  marking_end: number;
  context_start: number | null;
  context_end: number | null;
  marking_offset: number;
  window_bar_offset: number;
  candles: ChartCandle[];
  ema_fast: (number | null)[];
  ema_mid: (number | null)[];
  ema_slow: (number | null)[];
  panel: IndicatorPanel;
  events: ChartEvent[];
  levels: ChartLevel[];
  /**
   * An optional parallel bar-time series. The contract publishes time per
   * candle when it adds it; a service that publishes a parallel array is read
   * the same way rather than guessed from the bar index.
   */
  times?: (string | number | null)[];
  bar_times?: (string | number | null)[];
  timestamps?: (string | number | null)[];
}

/** The fields a human supplies for one mark. */
export interface MarkDraft {
  chart: number;
  bar: number;
  action: MarkAction;
  quality: MarkQuality;
  side: Side;
  note: string;
}

/** One acknowledged or loaded mark. */
export interface ChartMark extends MarkDraft {
  mark_id: string;
  origin: MarkOrigin;
  marked_time_utc?: string;
}

/** A request to open and focus one bar, used by a review jump. */
export interface ChartFocus {
  chart: number;
  bar: number;
  /** A counter so the same bar can be focused twice in a row. */
  nonce: number;
}
