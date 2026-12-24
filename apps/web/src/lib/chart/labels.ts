/**
 * Chart-only code-to-word mapping.
 *
 * The model publishes numeric codes; the generated table is the one place a
 * code becomes a word. An unknown code is shown as `unknown(<code>)` and never
 * guessed. The chart never edits or regenerates the table.
 */

import {
  DIVERGENCE_SUBTYPES,
  EVENTS,
  EVENT_TYPES,
  INDICATORS,
  LEVEL_SUBTYPES,
  SCALES,
  SIGNAL_SUBTYPES,
  SOURCES,
  codeLabel,
  unknownCode,
} from "../labels.generated";
import type { ChartEvent } from "./types";

/** The registry event name for a code, or its unknown form. */
export function eventName(code: number): string {
  return codeLabel(EVENTS, code);
}

/** The event type word for a code, or its unknown form. */
export function eventType(eventTypeCode: number): string {
  return codeLabel(EVENT_TYPES, eventTypeCode);
}

/** The subtype word for one event type and subtype code. */
export function eventSubtypeWord(
  eventTypeCode: number,
  subtypeCode: number,
): string {
  switch (eventTypeCode) {
    case 1:
      return codeLabel(LEVEL_SUBTYPES, subtypeCode);
    case 2:
      return codeLabel(DIVERGENCE_SUBTYPES, subtypeCode);
    case 3:
      return codeLabel(SIGNAL_SUBTYPES, subtypeCode);
    default:
      return unknownCode(subtypeCode);
  }
}

/** The subtype word for one event, using the table that belongs to its type. */
export function eventSubtype(event: ChartEvent): string {
  return eventSubtypeWord(event.event_type, event.event_subtype_code);
}

/**
 * The published event direction word.
 *
 * Events publish `-1` (down), `0` (neutral), or `+1` (up); the word describes
 * the measured path, not a trade side, and an unknown code is never guessed.
 */
export function directionName(code: number): string {
  switch (code) {
    case -1:
      return "down";
    case 0:
      return "neutral";
    case 1:
      return "up";
    default:
      return unknownCode(code);
  }
}

/** The source reading word for a code, or its unknown form. */
export function sourceName(code: number): string {
  return codeLabel(SOURCES, code);
}

/** One line naming the event type, subtype, and source. */
export function eventDetail(event: ChartEvent): string {
  return `${eventType(event.event_type)} · ${eventSubtype(event)} · ${sourceName(event.source_code)}`;
}

/** The indicator name for the one panel, or its unknown form. */
export function indicatorName(code: number): string {
  return INDICATORS[code] ?? unknownCode(code);
}

/** The pivot scale word for a confirmed level, or its unknown form. */
export function scaleName(code: number): string {
  return SCALES[code] ?? unknownCode(code);
}
