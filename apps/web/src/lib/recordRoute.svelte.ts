/**
 * The one binding between a panel's open record and the URL.
 *
 * A record is addressable: opening it writes the hash, a deep link opens it on
 * cold load, and Back and Forward move between records. The panel owns what
 * "open" means; this module owns the route.
 */

import type { Section } from "./capabilities";
import { navigate, recordId, route } from "./router.svelte";

/** The route binding a panel holds for its lifetime. */
export interface RecordRoute {
  /** Open one record and write it to the URL. */
  visited: (id: string, query?: URLSearchParams) => void;
  /** Return to the list, clearing the id from the URL; a supplied query is kept. */
  cleared: (query?: URLSearchParams) => void;
  /** The query the route carried when the panel mounted. */
  readonly query: URLSearchParams;
}

/**
 * Bind a panel's open function to the route.
 *
 * `open` is called for a deep link, for Back and Forward, and for the
 * open-by-id control. `visited` marks the id as seen before it navigates, so
 * the write does not trigger a second open.
 */
export function useRecordRoute(
  section: Section,
  open: (id: string) => void,
  close?: () => void,
): RecordRoute {
  const initial = route().query;
  let seen = $state<string | null>(null);

  $effect(() => {
    const id = recordId();
    if (id === null) {
      if (seen !== null) {
        seen = null;
        close?.();
      }
      return;
    }
    if (id !== seen) {
      seen = id;
      open(id);
    }
  });

  return {
    visited(id: string, query?: URLSearchParams) {
      seen = id;
      open(id);
      navigate(section, id, query);
    },
    cleared(query?: URLSearchParams) {
      // Keep `seen` until the hashchange drops recordId; clearing it first lets
      // the route effect observe the old id and reopen the record being closed.
      navigate(section, undefined, query);
    },
    query: initial,
  };
}
