import { describe, expect, it } from "bun:test";
import { ApiError } from "./api";
import {
  classify,
  classifyFailure,
  blocksData,
  canMutate,
  connectionUsable,
  mutationBlockReason,
  CONTRACT_MISMATCH,
  EXPECTED_API,
} from "./connection";
import { CONTRACT_HASH } from "./generated/contract";
import type { HealthReport, VersionInfo } from "./types";

function version(api = EXPECTED_API): VersionInfo {
  return {
    product: "1.0.0",
    api,
    image_digest: "sha256:" + "a".repeat(64),
    contracts: [],
    client_contract: CONTRACT_HASH,
  };
}

function health(state: HealthReport["state"] = "healthy"): HealthReport {
  return {
    v: EXPECTED_API,
    service: "gateway",
    state,
    services: [],
    queue_depth: 0,
    workers: 1,
    image_digest: "sha256:" + "a".repeat(64),
  };
}

describe("classify", () => {
  it("reports a healthy matching gateway as connected", () => {
    expect(classify(version(), health())).toEqual({
      state: "connected",
      error: null,
    });
  });

  it("reports a different API as mismatch, with the expected version", () => {
    const verdict = classify(version("quantrule.api/v2"), health());
    expect(verdict.state).toBe("mismatch");
    expect(verdict.error).toContain("quantrule.api/v2");
    expect(verdict.error).toContain(EXPECTED_API);
  });

  it("reports a matching gateway with a down dependency as degraded", () => {
    expect(classify(version(), health("down"))).toEqual({
      state: "degraded",
      error: null,
    });
  });

  it("lets a mismatch outrank a degraded service", () => {
    expect(classify(version("quantrule.api/v2"), health("degraded")).state).toBe(
      "mismatch",
    );
  });

  it("blocks a stale client contract with the stable code and both hashes", () => {
    const stale = {
      ...version(),
      client_contract: "sha256:" + "f".repeat(64),
    };
    const verdict = classify(stale, health());
    expect(verdict.state).toBe("contract_mismatch");
    expect(verdict.error).toContain(CONTRACT_MISMATCH);
    expect(verdict.error).toContain(stale.client_contract);
    expect(verdict.error).toContain(CONTRACT_HASH);
  });

  it("treats an unreported client contract as governed by the API version", () => {
    const older: VersionInfo = {
      product: "1.0.0",
      api: EXPECTED_API,
      image_digest: "sha256:" + "a".repeat(64),
      contracts: [],
    };
    expect(classify(older, health()).state).toBe("connected");
  });
});

describe("blocksData", () => {
  it("blocks both contract mismatch states and leaves other states open", () => {
    expect(blocksData("mismatch")).toBe(true);
    expect(blocksData("contract_mismatch")).toBe(true);
    expect(blocksData("connected")).toBe(false);
    expect(blocksData("degraded")).toBe(false);
    expect(blocksData("unreachable")).toBe(false);
    expect(blocksData("unauthorized")).toBe(false);
    expect(blocksData("unknown")).toBe(false);
  });
});

describe("canMutate", () => {
  it("blocks writes for every blocked connection state", () => {
    for (const state of [
      "unknown",
      "unreachable",
      "unauthorized",
      "mismatch",
      "contract_mismatch",
    ] as const) {
      expect(canMutate(state), state).toBe(false);
      expect(mutationBlockReason(state), state).not.toBeNull();
    }
    expect(canMutate("connected")).toBe(true);
    expect(canMutate("degraded")).toBe(true);
    expect(mutationBlockReason("connected")).toBeNull();
    expect(connectionUsable("connected")).toBe(true);
    expect(connectionUsable("degraded")).toBe(true);
    expect(connectionUsable("unreachable")).toBe(false);
  });
});

describe("classifyFailure", () => {
  it("reports a 401 as token required", () => {
    expect(
      classifyFailure(new ApiError(401, "auth.unauthorized", "a bearer token is required")),
    ).toBe("unauthorized");
  });

  it("reports every other failure as unreachable", () => {
    expect(classifyFailure(new ApiError(500, "internal", "boom"))).toBe("unreachable");
    expect(classifyFailure(new Error("connection refused"))).toBe("unreachable");
  });
});
