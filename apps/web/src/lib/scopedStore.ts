/**
 * The generation and reset guard for one profile-scoped browser store.
 *
 * The store keeps its reactive `$state` snapshot; this helper owns the
 * generation counter so a profile reset invalidates every in-flight response
 * before it can write into the new scope.
 */

/** The guard shared by every profile-scoped browser store. */
export interface ScopedStore<T> {
  /** Read the current snapshot. */
  read(): T;
  /** Replace the snapshot for the current scope. */
  write(next: T): void;
  /** End the current scope and restore a fresh initial snapshot. */
  reset(): void;
  /** Capture the active generation before an async request starts. */
  begin(): number;
  /** Whether a response captured at `at` still belongs to the active scope. */
  isCurrent(at: number): boolean;
  /** The active generation, for paired selection checks. */
  generation(): number;
}

/**
 * Create the generation and reset guard for one profile-scoped store.
 *
 * `read` and `write` connect the guard to the store's reactive snapshot, and
 * `initial` builds the snapshot restored on reset. A reset increments the
 * generation before restoring the snapshot, so every request begun before it
 * becomes stale.
 */
export function createScopedStore<T>(
  read: () => T,
  write: (next: T) => void,
  initial: () => T,
): ScopedStore<T> {
  let generation = 0;
  return {
    read,
    write,
    reset() {
      generation += 1;
      write(initial());
    },
    begin() {
      return generation;
    },
    isCurrent(at: number) {
      return at === generation;
    },
    generation() {
      return generation;
    },
  };
}
