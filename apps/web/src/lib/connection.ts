import { ApiError, CONTRACT_MISMATCH } from "./api";
import { CONTRACT_HASH } from "./generated/contract";
import type { AuthMode, HealthReport, VersionInfo } from "./types";

export { CONTRACT_MISMATCH };

/** The API contract this client was built against. */
export const EXPECTED_API = "quantrule.api/v1";

/** What the client knows about the gateway. */
export type ConnectionState =
  | "unknown"
  | "connected"
  | "degraded"
  | "mismatch"
  | "contract_mismatch"
  | "unreachable"
  /** The token-mode gateway refused the call for want of a bearer token. */
  | "unauthorized"
  /** The accounts gateway has no valid sign-in session. */
  | "signed_out";

/** Whether a connection state blocks app content and data calls. */
export function blocksData(state: ConnectionState): boolean {
  return state === "mismatch" || state === "contract_mismatch";
}

/** Whether the gateway can be read from: connected or degraded. */
export function connectionUsable(state: ConnectionState): boolean {
  return state === "connected" || state === "degraded";
}

/** The reason a connection state blocks mutations, or null when writes are allowed. */
export function mutationBlockReason(state: ConnectionState): string | null {
  switch (state) {
    case "connected":
    case "degraded":
      return null;
    case "unknown":
      return "The gateway connection is not established.";
    case "unreachable":
      return "The gateway is unreachable.";
    case "unauthorized":
      return "This gateway requires a bearer token.";
    case "signed_out":
      return "Sign in to this accounts gateway to make changes.";
    case "mismatch":
    case "contract_mismatch":
      return "The gateway contract does not match this client.";
  }
}

/** Whether mutations are allowed in the given connection state. */
export function canMutate(state: ConnectionState): boolean {
  return mutationBlockReason(state) === null;
}

/** The verdict for one gateway answer. */
export interface Classification {
  state: ConnectionState;
  error: string | null;
}

/**
 * The state for one failed call.
 *
 * Only a `401` means the token is missing or wrong. Any other failure is the
 * gateway being unreachable or refusing for a reason the screen reports itself.
 */
export function classifyFailure(error: unknown): "unauthorized" | "unreachable" {
  return error instanceof ApiError && error.status === 401
    ? "unauthorized"
    : "unreachable";
}

/**
 * The connection state for a failed authorization probe.
 *
 * A `401` in accounts mode is a signed-out session, not a rejected bearer
 * token. Any non-401 failure is not an authorization verdict and stays with
 * the screen that owns the route.
 */
export function authFailureState(
  mode: AuthMode | null,
  error: unknown,
): "signed_out" | "unauthorized" | null {
  if (classifyFailure(error) !== "unauthorized") {
    return null;
  }
  return mode === "accounts" ? "signed_out" : "unauthorized";
}

/**
 * Classify a gateway answer.
 *
 * A version mismatch outranks a degraded service: the shapes may still parse,
 * but the client cannot trust a contract it was not built against.
 */
export function classify(version: VersionInfo, health: HealthReport): Classification {
  if (version.api !== EXPECTED_API) {
    return {
      state: "mismatch",
      error: `The gateway speaks ${version.api}; this client expects ${EXPECTED_API}.`,
    };
  }
  // A reported client-contract hash is the generated surface the bundle was
  // built from. A mismatch is a blocking error, never a connected state; a
  // gateway that reports no hash is governed by the API-version check above.
  if (
    version.client_contract !== undefined &&
    version.client_contract !== "" &&
    version.client_contract !== CONTRACT_HASH
  ) {
    return {
      state: "contract_mismatch",
      error: `${CONTRACT_MISMATCH}: the gateway reports client contract ${version.client_contract}; this client was built against ${CONTRACT_HASH}.`,
    };
  }
  if (health.state !== "healthy") {
    return { state: "degraded", error: null };
  }
  return { state: "connected", error: null };
}
