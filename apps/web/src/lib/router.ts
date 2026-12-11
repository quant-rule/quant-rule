/** The pure hash parser used by the browser router. */

import { SECTIONS, type Section } from "./capabilities";

/** One parsed location. */
export interface Route {
  section: Section;
  id: string | null;
  /** The URL-backed filter, sort, page, and column state. */
  query: URLSearchParams;
}

const DEFAULT_SECTION: Section = "overview";

/** Old section links that now live inside the Profile hub. */
const REDIRECTS: Readonly<Record<string, Section>> = {
  account: "profile",
  profiles: "profile",
};

/** Parse one hash value; a section id outside the table falls back to Overview. */
export function parseHash(hashValue: string): Route {
  const hash = hashValue.replace(/^#\/?/, "");
  const [path, queryText = ""] = hash.split("?");
  const [rawSection, rawId] = (path ?? "").split("/");
  const target = REDIRECTS[rawSection] ?? rawSection;
  const section = SECTIONS.some((item) => item.id === target)
    ? (target as Section)
    : DEFAULT_SECTION;
  let id: string | null = null;
  if (rawId !== undefined && rawId !== "") {
    try {
      id = decodeURIComponent(rawId);
    } catch {
      // A malformed escape is not a reason to make the app unusable. Keep the
      // literal segment and let the record read decide whether it exists.
      id = rawId;
    }
  }
  return { section, id, query: new URLSearchParams(queryText) };
}
