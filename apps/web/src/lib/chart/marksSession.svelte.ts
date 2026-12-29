/**
 * The simulation chart's mark-capture session.
 *
 * It owns quick-mark selection, the manual form values, busy/error/status,
 * posted ids, and undo. The chart component passes getters/setters for its
 * window state and receives the reactive fields through getters.
 */
import { errorText } from "../api";
import { actionState, type ActionRecord } from "../actions";
import { connection } from "../connection.svelte";
import { canMutate } from "../connection";
import {
  markClassForKey,
  markClassLabel,
  type MarkClassKey,
} from "./markClasses";
import {
  appendMark,
  draftForSelection,
  lastSessionMark,
  removeMarkById,
} from "./marks";
import { markableWindowBar } from "./interaction";
import type { ChartMark, ChartSeries, MarkAction, MarkQuality, Side } from "./types";
import { deleteMark, postMark } from "../simulation";

  /** The chart state and callbacks the mark session reads and writes. */
  export interface MarkSessionOptions {
    readonly series: () => ChartSeries;
    readonly simulationId: () => string;
    readonly record: () => ActionRecord | null;
    readonly marks: () => ChartMark[];
    readonly setMarks: (marks: ChartMark[]) => void;
    readonly activeBar: () => number | null;
    readonly hoverBar: () => number | null;
    readonly manualChart: () => number;
    readonly manualBar: () => number;
    readonly setManualChart: (chart: number) => void;
    readonly setManualBar: (bar: number) => void;
    readonly note: () => string;
    readonly setNote: (note: string) => void;
    readonly onMarksChanged?: () => void;
    readonly onMarkPosted?: () => void;
  }

  /** Create one chart's mark-capture session. */
  export function createSimulationMarkSession(options: MarkSessionOptions) {
    let selectedKey = $state<MarkClassKey | null>(null);
    let manualAction = $state<MarkAction>("entry");
    let manualQuality = $state<MarkQuality>("neutral");
    let manualSide = $state<Side>("long");
    let busy = $state(false);
    let error = $state<string | null>(null);
    let status = $state<string | null>(null);
    let postedIds = $state<string[]>([]);

    const link = $derived(connection());
    const mutationAllowed = $derived(canMutate(link.state));
    const canMark = $derived(
      actionState(options.record(), "mark") === "enabled" && mutationAllowed,
    );
    const canUnmark = $derived(
      actionState(options.record(), "unmark") === "enabled" && mutationAllowed,
    );
    const undoable = $derived(lastSessionMark(options.marks(), postedIds));

    function reset(): void {
      selectedKey = null;
      error = null;
      status = null;
    }

    async function captureSelection(
      selection: { action: MarkAction; quality: MarkQuality; side: Side },
      key: MarkClassKey | null,
      label: string,
      chart: number,
      bar: number | null,
    ): Promise<void> {
      const series = options.series();
      if (!canMark) {
        error = "This run is not accepting marks.";
        status = null;
        return;
      }
      if (busy) {
        return;
      }
      if (!Number.isInteger(chart) || chart < 0) {
        error = "The chart must be a non-negative whole number.";
        status = null;
        return;
      }
      if (bar === null || !Number.isInteger(bar) || bar < 0) {
        error = "Point at a bar, click one, or use the arrow keys before choosing a mark.";
        status = null;
        return;
      }
      if (chart === series.chart && bar >= series.window_bars) {
        error = `Bar ${bar} is outside window ${chart}, which has ${series.window_bars} bars.`;
        status = null;
        return;
      }
      if (
        chart === series.chart &&
        !series.candles.some(
          (candle) => candle.markable && candle.window_bar === bar,
        )
      ) {
        error = `Bar ${bar} is not displayed in this candle view.`;
        status = null;
        return;
      }
      selectedKey = key;
      const draft = draftForSelection(selection, chart, bar, options.note());
      busy = true;
      error = null;
      status = null;
      try {
        const ack = await postMark(options.simulationId(), draft);
        const next = appendMark(options.marks(), {
          ...draft,
          mark_id: ack.mark_id,
          origin: "human",
          ...(ack.marked_time_utc === undefined
            ? {}
            : { marked_time_utc: ack.marked_time_utc }),
        });
        options.setMarks(next);
        postedIds = [...postedIds, ack.mark_id];
        options.setNote("");
        options.setManualBar(bar);
        status = `${label} at window ${chart}, bar ${bar}.`;
        options.onMarksChanged?.();
        options.onMarkPosted?.();
      } catch (failure) {
        // The selected class, bar, and note stay put so the user can correct and retry.
        error = errorText(failure);
      } finally {
        busy = false;
      }
    }

    function capture(key: MarkClassKey): void {
      const markClass = markClassForKey(key);
      if (markClass !== null) {
        const selected = options.hoverBar() ?? options.activeBar();
        const bar = selected === null
          ? options.manualBar()
          : markableWindowBar(options.series(), selected);
        if (bar === null) {
          error = "Context bars are read-only. Point at a marking bar to mark it.";
          status = null;
          return;
        }
        void captureSelection(
          markClass,
          key,
          markClass.label,
          options.series().chart,
          bar,
        );
      }
    }

    function captureManual(event: SubmitEvent): void {
      event.preventDefault();
      const selection = {
        action: manualAction,
        quality: manualQuality,
        side: manualSide,
      };
      const chart = Number(options.manualChart());
      const bar = Number(options.manualBar());
      void captureSelection(
        selection,
        null,
        markClassLabel(selection),
        chart,
        bar,
      );
    }

    async function undo(): Promise<void> {
      if (!canUnmark || busy) {
        return;
      }
      const last = lastSessionMark(options.marks(), postedIds);
      if (last === null) {
        error = "No mark from this session to undo.";
        status = null;
        return;
      }
      busy = true;
      error = null;
      status = null;
      try {
        await deleteMark(options.simulationId(), last.mark_id);
        const next = removeMarkById(options.marks(), last.mark_id);
        options.setMarks(next);
        postedIds = postedIds.filter((id) => id !== last.mark_id);
        status = `Removed ${last.mark_id}.`;
        options.onMarksChanged?.();
        options.onMarkPosted?.();
      } catch (failure) {
        error = errorText(failure);
      } finally {
        busy = false;
      }
    }

    return {
      get selectedKey() {
        return selectedKey;
      },
      get manualAction() {
        return manualAction;
      },
      set manualAction(value: MarkAction) {
        manualAction = value;
      },
      get manualQuality() {
        return manualQuality;
      },
      set manualQuality(value: MarkQuality) {
        manualQuality = value;
      },
      get manualSide() {
        return manualSide;
      },
      set manualSide(value: Side) {
        manualSide = value;
      },
      get busy() {
        return busy;
      },
      get error() {
        return error;
      },
      get status() {
        return status;
      },
      get canMark() {
        return canMark;
      },
      get canUnmark() {
        return canUnmark;
      },
      get undoable() {
        return undoable;
      },
      reset,
      capture,
      captureManual,
      undo,
    };
  }
