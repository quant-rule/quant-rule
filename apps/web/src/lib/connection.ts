import { ApiError, CONTRACT_MISMATCH } from "./api";
import { CONTRACT_HASH } from "./generated/contract";
import type { HealthReport, VersionInfo } from "./types";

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
  /** The gateway refused the call for want of a bearer token. */
  | "unauthorized";

/** Whether a connection state blocks app content and data calls. */
export function blocksData(state: ConnectionState): boolean {
  return state === "mismatch" || state === "contract_mismatch";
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
