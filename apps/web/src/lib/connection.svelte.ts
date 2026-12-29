import {
  call,
  callReadiness,
  errorText,
  setContractBlock,
  setMutationBlock,
  setToken,
} from "./api";
import {
  blocksData,
  canMutate,
  classify,
  classifyFailure,
  connectionUsable,
  mutationBlockReason,
  type ConnectionState,
  EXPECTED_API,
} from "./connection";
import { rememberToken, storedToken } from "./token";
import { clearProfileScope, loadProfileScope } from "./profileScope.svelte";
import type { HealthReport, VersionInfo } from "./types";

export { EXPECTED_API };
export type { ConnectionState };

export interface Connection {
  state: ConnectionState;
  version: VersionInfo | null;
  health: HealthReport | null;
  error: string | null;
  /** Whether this browser holds a token, so the screen can offer to forget it. */
  tokenStored: boolean;
}

let current = $state<Connection>({
  state: "unknown",
  version: null,
  health: null,
  error: null,
  tokenStored: false,
});
setMutationBlock(mutationBlockReason("unknown"));

/** Read the current connection. */
export function connection(): Connection {
  return current;
}

/** A counter that makes a recovery scope load stale. */
let scopeSync = 0;

function apply(next: Connection): void {
  current = next;
  setMutationBlock(mutationBlockReason(next.state));
}

/**
 * Publish one connection state and reload the profile scope on recovery.
 *
 * An initial `unknown -> usable` transition is left to the boot path so the
 * startup profile read happens once. Entering a token or recovering from a
 * lost gateway, token rejection, or contract mismatch reloads the profile
 * list and scoped resources; every scoped store keeps its own generation guard.
 */
async function commit(next: Connection, syncScope: boolean): Promise<void> {
  const previous = current.state;
  apply(next);
  if (!connectionUsable(next.state)) {
    scopeSync += 1;
    return;
  }
  if (syncScope && !connectionUsable(previous) && previous !== "unknown") {
    const at = ++scopeSync;
    await loadProfileScope();
    if (at !== scopeSync) {
      return;
    }
  }
}

/**
 * Apply the token stored in this browser, then ask the gateway what it is.
 *
 * Run once from the app mount before any screen loads data, so every request
 * already carries the stored token.
 */
export async function initialise(): Promise<void> {
  setToken(storedToken());
  await refresh();
}

/**
 * Store a token in this browser and try it.
 *
 * The input is never placed in a URL, a header label, or a rendered message;
 * only the request header carries it. Returns whether the gateway answered
 * without a `401` or a transport failure, so the screen can keep the field for
 * correction when the token was not accepted.
 */
export async function useToken(value: string): Promise<boolean> {
  const token = rememberToken(value);
  setToken(token);
  await refresh();
  return token !== null && canMutate(current.state);
}

/** Forget the stored token and re-check the gateway without one. */
export async function forgetToken(): Promise<void> {
  rememberToken(null);
  setToken(null);
  await refresh();
}

/**
 * Drop a bearer token the gateway rejected and enter `unauthorized`.
 *
 * The 401 handler calls this for a request under an active token so a
 * rejected credential cannot remain in storage or leave the header connected.
 */
export function invalidateToken(): void {
  rememberToken(null);
  setToken(null);
  clearProfileScope();
  scopeSync += 1;
  apply({
    ...current,
    state: "unauthorized",
    error: "This gateway requires a bearer token.",
    tokenStored: false,
  });
}

/**
 * Prove the bearer token is accepted by calling one gated route.
 *
 * A `401` is the answer the connection screen owns. Any other failure is not an
 * authorization verdict: `/version` and `/health` already describe whether the
 * gateway itself is reachable, so it is left to the screen that owns the route.
 */
async function provesAuthorization(): Promise<void> {
  try {
    await call<unknown>("/profiles");
  } catch (error) {
    if (classifyFailure(error) === "unauthorized") {
      throw error;
    }
  }
}

/**
 * Ask the gateway what it is.
 *
 * A failed call is a state, not an exception: the screen shows `unreachable`
 * and no stale data. A different API version is `mismatch`, not `connected`.
 * A `401` is `unauthorized`: the connected identity is cleared, and the screen
 * asks for the token instead of showing a stale badge.
 */
export async function refresh(): Promise<void> {
  try {
    // `/ready` is the dependency authority. Its `503` report is parsed as data
    // so a required upstream outage renders degraded instead of unreachable.
    const [version, health] = await Promise.all([
      call<VersionInfo>("/version"),
      callReadiness<HealthReport>("/ready"),
    ]);
    const verdict = classify(version, health);
    if (blocksData(verdict.state)) {
      // A contract the client was not built against is not trusted data: block
      // every data route before proving authorization or loading any screen.
      clearProfileScope();
      setContractBlock(verdict.error);
      await commit(
        {
          state: verdict.state,
          version,
          health,
          error: verdict.error,
          tokenStored: storedToken() !== null,
        },
        false,
      );
      return;
    }
    setContractBlock(null);
    // The gateway leaves /version and /health open even when a token is
    // required, so only a gated route proves the bearer token was accepted.
    await provesAuthorization();
    await commit(
      {
        state: verdict.state,
        version,
        health,
        error: verdict.error,
        tokenStored: storedToken() !== null,
      },
      true,
    );
  } catch (error) {
    if (classifyFailure(error) === "unauthorized") {
      setContractBlock(null);
      rememberToken(null);
      setToken(null);
      clearProfileScope();
      await commit(
        {
          state: "unauthorized",
          version: null,
          health: null,
          error: `This gateway requires a bearer token. ${errorText(error)}`,
          tokenStored: false,
        },
        false,
      );
      return;
    }
    setContractBlock(null);
    clearProfileScope();
    await commit(
      {
        state: "unreachable",
        version: null,
        health: null,
        error: error instanceof Error ? error.message : String(error),
        tokenStored: storedToken() !== null,
      },
      false,
    );
  }
}
