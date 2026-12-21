/**
 * Account presentation helpers.
 *
 * These functions map published session fields to text without reading the
 * client clock, so a fixed server fixture renders the same DOM on every run.
 */
import type { SessionSummary } from "./types";

/** The server-reported expiry instant, rendered verbatim. */
export function expiryText(session: Pick<SessionSummary, "expires_at">): string {
  return session.expires_at;
}
