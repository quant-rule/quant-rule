/**
 * Presentation helpers for the simulation marks.
 *
 * These functions order and count the rows the server returned so the screen
 * can show the human set beside the oracle set. They do not pair marks, judge
 * agreement, or derive a rule: that comparison belongs to the service's
 * review, and the client never recomputes a server measurement.
 */

import type {
  ChartMark,
  MarkAction,
  MarkOrigin,
  MarkQuality,
  Side,
} from "./chart/types";

/** Marks per quality, side, and action. */
export interface MarkCounts {
  total: number;
  good: number;
  bad: number;
  neutral: number;
  long: number;
  short: number;
  entry: number;
  exit: number;
}

/** A stable empty count. */
export function emptyCounts(): MarkCounts {
  return {
    total: 0,
    good: 0,
    bad: 0,
    neutral: 0,
    long: 0,
    short: 0,
    entry: 0,
    exit: 0,
  };
}

/**
 * Count one origin's marks, or every mark when no origin is named.
 *
 * Counting is presentation: the table needs a total per side, and the service
 * remains the owner of the review itself.
 */
export function countMarks(
  marks: readonly ChartMark[],
  origin?: MarkOrigin,
): MarkCounts {
  const counts = emptyCounts();
  for (const mark of marks) {
    if (origin !== undefined && mark.origin !== origin) {
      continue;
    }
    counts.total += 1;
    if (mark.quality === "good") {
      counts.good += 1;
    } else if (mark.quality === "bad") {
      counts.bad += 1;
    } else {
      counts.neutral += 1;
    }
    if (mark.side === "long") {
      counts.long += 1;
    } else {
      counts.short += 1;
    }
    if (mark.action === "entry") {
      counts.entry += 1;
    } else {
      counts.exit += 1;
    }
  }
  return counts;
}

/** The marks of one window, in display order. */
export function marksForWindow(
  marks: readonly ChartMark[],
  chart: number,
): ChartMark[] {
  return sortMarks(marks.filter((mark) => mark.chart === chart));
}

/**
 * Order marks by window and bar, with the mark id as the tie-break.
 *
 * The order is fixed so the same server rows always render the same table,
 * whatever order the response carried.
 */
export function sortMarks(marks: readonly ChartMark[]): ChartMark[] {
  return [...marks].sort((left, right) => {
    if (left.chart !== right.chart) {
      return left.chart - right.chart;
    }
    if (left.bar !== right.bar) {
      return left.bar - right.bar;
    }
    return textOrder(left.mark_id, right.mark_id);
  });
}

function textOrder(left: string, right: string): number {
  if (left < right) {
    return -1;
  }
  return left > right ? 1 : 0;
}

/** The quality vocabulary a confusion matrix uses, in contract order. */
export const MARK_QUALITIES: readonly MarkQuality[] = ["good", "bad", "neutral"];

function qualityRank(quality: MarkQuality): number {
  return MARK_QUALITIES.indexOf(quality);
}

/** One human mark paired with an oracle mark on the same anchor. */
export interface ReviewPair {
  chart: number;
  bar: number;
  action: MarkAction;
  side: Side;
  human: ChartMark;
  oracle: ChartMark;
  agree: boolean;
}

/** One cell of the human-versus-oracle quality matrix. */
export interface ReviewCell {
  human: MarkQuality;
  oracle: MarkQuality;
  pairs: ReviewPair[];
}

/** Per-window agreement counts, for the review breakdown. */
export interface ReviewWindow {
  chart: number;
  human: number;
  oracle: number;
  matched: number;
  agreed: number;
  disagreed: number;
  humanOnly: number;
  oracleOnly: number;
}

/** The deterministic review of the two published mark sets. */
export interface ReviewMatrix {
  cells: ReviewCell[];
  matched: ReviewPair[];
  agreed: ReviewPair[];
  disagreed: ReviewPair[];
  humanOnly: ChartMark[];
  oracleOnly: ChartMark[];
  windows: ReviewWindow[];
}

function anchor(mark: ChartMark): string {
  return `${mark.chart}|${mark.bar}|${mark.action}|${mark.side}`;
}

function pairOrder(left: ReviewPair, right: ReviewPair): number {
  if (left.chart !== right.chart) return left.chart - right.chart;
  if (left.bar !== right.bar) return left.bar - right.bar;
  const action = textOrder(left.action, right.action);
  if (action !== 0) return action;
  return textOrder(left.side, right.side);
}

function markOrder(left: ChartMark, right: ChartMark): number {
  const quality = qualityRank(left.quality) - qualityRank(right.quality);
  return quality !== 0 ? quality : textOrder(left.mark_id, right.mark_id);
}

function markPosition(left: ChartMark, right: ChartMark): number {
  if (left.chart !== right.chart) return left.chart - right.chart;
  if (left.bar !== right.bar) return left.bar - right.bar;
  return textOrder(left.mark_id, right.mark_id);
}

/**
 * Pair the human and oracle marks on one anchor.
 *
 * An anchor is the window, bar, action, and side the mark names; the quality is
 * what the comparison is about. The pair is a presentation of two published
 * records, not a model measurement. The order is fixed so the matrix is stable
 * for the same rows.
 */
export function reviewMatrix(marks: readonly ChartMark[]): ReviewMatrix {
  const human = new Map<string, ChartMark[]>();
  const oracle = new Map<string, ChartMark[]>();
  for (const mark of marks) {
    const group = mark.origin === "human" ? human : oracle;
    const key = anchor(mark);
    const list = group.get(key);
    if (list === undefined) {
      group.set(key, [mark]);
    } else {
      list.push(mark);
    }
  }

  const keys = [...new Set([...human.keys(), ...oracle.keys()])];
  const matched: ReviewPair[] = [];
  const humanOnly: ChartMark[] = [];
  const oracleOnly: ChartMark[] = [];
  for (const key of keys) {
    const humanMarks = (human.get(key) ?? []).slice().sort(markOrder);
    const oracleMarks = (oracle.get(key) ?? []).slice().sort(markOrder);
    const unusedHuman: ChartMark[] = [];
    const unusedOracle: ChartMark[] = [];
    // Pair the same quality first so an anchor with several marks keeps its
    // agreements on the diagonal; only the remainder can be a disagreement.
    for (const quality of MARK_QUALITIES) {
      const left = humanMarks.filter((mark) => mark.quality === quality);
      const right = oracleMarks.filter((mark) => mark.quality === quality);
      const shared = Math.min(left.length, right.length);
      for (let index = 0; index < shared; index += 1) {
        const humanMark = left[index];
        const oracleMark = right[index];
        if (humanMark !== undefined && oracleMark !== undefined) {
          matched.push({
            chart: humanMark.chart,
            bar: humanMark.bar,
            action: humanMark.action,
            side: humanMark.side,
            human: humanMark,
            oracle: oracleMark,
            agree: true,
          });
        }
      }
      unusedHuman.push(...left.slice(shared));
      unusedOracle.push(...right.slice(shared));
    }
    const remaining = Math.min(unusedHuman.length, unusedOracle.length);
    for (let index = 0; index < remaining; index += 1) {
      const humanMark = unusedHuman[index];
      const oracleMark = unusedOracle[index];
      if (humanMark === undefined || oracleMark === undefined) {
        continue;
      }
      matched.push({
        chart: humanMark.chart,
        bar: humanMark.bar,
        action: humanMark.action,
        side: humanMark.side,
        human: humanMark,
        oracle: oracleMark,
        agree: false,
      });
    }
    humanOnly.push(...unusedHuman.slice(remaining));
    oracleOnly.push(...unusedOracle.slice(remaining));
  }

  matched.sort(pairOrder);
  humanOnly.sort(markPosition);
  oracleOnly.sort(markPosition);

  const cells: ReviewCell[] = [];
  for (const humanQuality of MARK_QUALITIES) {
    for (const oracleQuality of MARK_QUALITIES) {
      cells.push({ human: humanQuality, oracle: oracleQuality, pairs: [] });
    }
  }
  for (const pair of matched) {
    const cell = cells.find(
      (item) => item.human === pair.human.quality && item.oracle === pair.oracle.quality,
    );
    cell?.pairs.push(pair);
  }

  const windowMap = new Map<number, ReviewWindow>();
  const windowOf = (chart: number): ReviewWindow => {
    const found = windowMap.get(chart);
    if (found !== undefined) {
      return found;
    }
    const created: ReviewWindow = {
      chart,
      human: 0,
      oracle: 0,
      matched: 0,
      agreed: 0,
      disagreed: 0,
      humanOnly: 0,
      oracleOnly: 0,
    };
    windowMap.set(chart, created);
    return created;
  };
  for (const mark of marks) {
    const window = windowOf(mark.chart);
    if (mark.origin === "human") {
      window.human += 1;
    } else {
      window.oracle += 1;
    }
  }
  for (const pair of matched) {
    const window = windowOf(pair.chart);
    window.matched += 1;
    if (pair.agree) {
      window.agreed += 1;
    } else {
      window.disagreed += 1;
    }
  }
  for (const mark of humanOnly) {
    windowOf(mark.chart).humanOnly += 1;
  }
  for (const mark of oracleOnly) {
    windowOf(mark.chart).oracleOnly += 1;
  }

  return {
    cells,
    matched,
    agreed: matched.filter((pair) => pair.agree),
    disagreed: matched.filter((pair) => !pair.agree),
    humanOnly,
    oracleOnly,
    windows: [...windowMap.values()].sort((left, right) => left.chart - right.chart),
  };
}
