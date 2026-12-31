import {
  call,
  callReadiness,
  errorText,
  setContractBlock,
  setMutationBlock,
  setToken,
} from "./api";
import {
  authFailureState,
  blocksData,
  canMutate,
  classify,
  connectionUsable,
  mutationBlockReason,
  type ConnectionState,
  EXPECTED_API,
} from "./connection";
import { rememberToken, storedToken } from "./token";
import { clearProfileScope, loadProfileScope } from "./profileScope.svelte";
import type { AuthMode, AuthStatus, HealthReport, VersionInfo } from "./types";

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
/** The last gateway mode observed by an authorization check. */
let authorizationMode: AuthMode | null = null;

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
 * Drop the authorization credential the gateway rejected.
 *
 * The 401 handler calls this for a request under an active token or account
 * session so a rejected bearer token cannot remain in storage and a missing
 * session cannot leave stale data on screen. Accounts mode enters `signed_out`;
 * token mode enters `unauthorized`.
 */
export function invalidateToken(): void {
  rememberToken(null);
  setToken(null);
  clearProfileScope();
  scopeSync += 1;
  if (authorizationMode === "accounts") {
    apply({
      ...current,
      state: "signed_out",
      error: "Sign in to this accounts gateway.",
      tokenStored: false,
    });
    return;
  }
  apply({
    ...current,
    state: "unauthorized",
    error: "This gateway requires a bearer token.",
    tokenStored: false,
  });
}

/** Read the public auth mode; an unavailable report leaves the old probe path. */
async function loadAuthorizationMode(): Promise<AuthMode | null> {
  try {
    const status = await call<AuthStatus>("/auth/status");
    return status.mode;
  } catch {
    return null;
  }
}

/**
 * Prove the active authorization mode.
 *
 * Token and open modes probe a gated route; accounts mode probes the session
 * route so missing or expired cookies are reported as signed out rather than
 * as a bearer-token failure. A non-401 failure is not an authorization verdict:
 * `/version` and `/health` already describe whether the gateway is reachable,
 * so it is left to the screen that owns the route.
 */
async function provesAuthorization(
  mode: AuthMode | null,
): Promise<{ state: "signed_out" | "unauthorized"; error: unknown } | null> {
  const path = mode === "accounts" ? "/auth/session" : "/profiles";
  try {
    await call<unknown>(path);
    return null;
  } catch (error) {
    const state = authFailureState(mode, error);
    return state === null ? null : { state, error };
  }
}

/**
 * Ask the gateway what it is.
 *
 * A failed call is a state, not an exception: the screen shows `unreachable`
 * and no stale data. A different API version is `mismatch`, not `connected`.
 * A `401` is `unauthorized` in token mode and `signed_out` in accounts mode:
 * the connected identity is cleared, and the screen asks for the matching
 * credential instead of showing a stale badge.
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
    // The gateway leaves /version, /health, and /auth/status open even when a
    // credential is required, so only the mode's gated route proves access.
    const mode = await loadAuthorizationMode();
    authorizationMode = mode;
    const failure = await provesAuthorization(mode);
    if (failure !== null) {
      rememberToken(null);
      setToken(null);
      clearProfileScope();
      if (failure.state === "signed_out") {
        await commit(
          {
            state: "signed_out",
            version,
            health,
            error: `Sign in to this accounts gateway. ${errorText(failure.error)}`,
            tokenStored: false,
          },
          false,
        );
        return;
      }
      await commit(
        {
          state: "unauthorized",
          version: null,
          health: null,
          error: `This gateway requires a bearer token. ${errorText(failure.error)}`,
          tokenStored: false,
        },
        false,
      );
      return;
    }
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
    const failureState = authFailureState(authorizationMode, error);
    if (failureState === "signed_out") {
      setContractBlock(null);
      rememberToken(null);
      setToken(null);
      clearProfileScope();
      await commit(
        {
          state: "signed_out",
          version: null,
          health: null,
          error: `Sign in to this accounts gateway. ${errorText(error)}`,
          tokenStored: false,
        },
        false,
      );
      return;
    }
    if (failureState === "unauthorized") {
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
