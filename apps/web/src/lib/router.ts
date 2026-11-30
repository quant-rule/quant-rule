/** The pure hash parser used by the browser router. */

import { SECTIONS, type Section } from "./capabilities";

/** One parsed location. */
export interface Route {
  section: Section;
  id: string | null;
}

const DEFAULT_SECTION: Section = "connection";

/** Parse one hash value; a section id outside the table falls back to Connection. */
export function parseHash(hashValue: string): Route {
  const hash = hashValue.replace(/^#\/?/, "");
  const [rawSection, rawId] = hash.split("/");
  const section = SECTIONS.some((item) => item.id === rawSection)
    ? (rawSection as Section)
    : DEFAULT_SECTION;
  const id = rawId === undefined || rawId === "" ? null : decodeURIComponent(rawId);
  return { section, id };
}
