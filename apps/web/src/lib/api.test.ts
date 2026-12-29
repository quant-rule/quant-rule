import { afterEach, describe, expect, it } from "bun:test";
import {
  ApiError,
  call,
  CLIENT_CONTRACT_HEADER,
  currentProfile,
  currentToken,
  DEFAULT_PROFILE,
  MUTATION_BLOCKED,
  onUnauthorized,
  setMutationBlock,
  setProfile,
  setToken,
  uploadDataset,
} from "./api";
import { CONTRACT_HASH } from "./generated/contract";

const original = globalThis.fetch;
const TOKEN = "qr_browser_token_0123456789abcdef";

afterEach(() => {
  globalThis.fetch = original;
  onUnauthorized(null);
  setMutationBlock(null);
  setProfile(DEFAULT_PROFILE);
  setToken(null);
});

interface Seen {
  url: string;
  init: RequestInit;
}

function capture(status: number, body: unknown): Seen[] {
  const seen: Seen[] = [];
  globalThis.fetch = (async (input: Parameters<typeof fetch>[0], init?: RequestInit) => {
    seen.push({ url: String(input), init: init ?? {} });
    return new Response(JSON.stringify(body), {
      status,
      headers: { "content-type": "application/json" },
    });
  }) as unknown as typeof fetch;
  return seen;
}

function file(): File {
  return new File(
    [
      "date,open,high,low,close,volume\n2024-01-01 00:00:00+00:00,100,101,99,100.5,10\n",
    ],
    "candles.csv",
    { type: "text/csv" },
  );
}

describe("call", () => {
  it("parses a successful response", async () => {
    capture(200, { product: "1.0.0" });
    const value = await call<{ product: string }>("/version");
    expect(value.product).toBe("1.0.0");
  });

  it("turns an error envelope into an ApiError", async () => {
    capture(404, { v: "quantrule.api/v1", error: { code: "run.not_found", message: "missing" } });
    await expect(call("/runs/x")).rejects.toBeInstanceOf(ApiError);
  });

  it("keeps the stable code", async () => {
    capture(409, { error: { code: "run.conflict", message: "already finished" } });
    try {
      await call("/runs/x/cancel");
      throw new Error("expected a failure");
    } catch (error) {
      expect((error as ApiError).code).toBe("run.conflict");
      expect((error as ApiError).status).toBe(409);
    }
  });

  it("sends the active profile", async () => {
    const seen = capture(200, {});
    await call("/version");
    const headers = new Headers(seen[0]?.init.headers);
    expect(headers.get("X-QuantRule-Profile")).toBe(DEFAULT_PROFILE);
    expect(headers.get(CLIENT_CONTRACT_HEADER)).toBe(CONTRACT_HASH);
    expect(currentProfile()).toBe(DEFAULT_PROFILE);

    setProfile("alpha");
    await call("/version");
    const switched = new Headers(seen[1]?.init.headers);
    expect(switched.get("X-QuantRule-Profile")).toBe("alpha");
  });

  it("sends the bearer token when one is set", async () => {
    const seen = capture(200, {});
    setToken(TOKEN);
    await call("/version");
    const headers = new Headers(seen[0]?.init.headers);
    expect(headers.get("authorization")).toBe(`Bearer ${TOKEN}`);
    expect(currentToken()).toBe(TOKEN);
    expect(seen[0]?.url).toBe("/api/v1/version");
  });

  it("omits the header when the token is cleared", async () => {
    const seen = capture(200, {});
    setToken(TOKEN);
    await call("/version");
    setToken(null);
    await call("/version");
    expect(new Headers(seen[0]?.init.headers).get("authorization")).toBe(
      `Bearer ${TOKEN}`,
    );
    expect(new Headers(seen[1]?.init.headers).get("authorization")).toBeNull();
    expect(currentToken()).toBeNull();
  });

  it("notifies one global 401 handler", async () => {
    let calls = 0;
    onUnauthorized(() => {
      calls += 1;
    });
    capture(401, { error: { code: "auth.required", message: "sign in" } });
    await expect(call("/account")).rejects.toBeInstanceOf(ApiError);
    expect(calls).toBe(1);
  });

  it("keeps the token out of the URL and the error message", async () => {
    const seen = capture(401, {
      error: { code: "auth.unauthorized", message: "a bearer token is required" },
    });
    setToken(TOKEN);
    try {
      await call("/profiles");
      throw new Error("expected a failure");
    } catch (error) {
      const failure = error as ApiError;
      expect(failure.code).toBe("auth.unauthorized");
      expect(failure.status).toBe(401);
      expect(failure.message).not.toContain(TOKEN);
      expect(`${failure.name}: ${failure.message}`).not.toContain(TOKEN);
    }
    expect(seen[0]?.url).toBe("/api/v1/profiles");
    expect(JSON.stringify(seen[0]?.url)).not.toContain(TOKEN);
  });
});

describe("mutation gate", () => {
  it("refuses mutating calls while blocked and allows reads", async () => {
    const seen = capture(200, {});
    setMutationBlock("The gateway is unreachable.");
    await expect(call("/runs", { method: "POST", body: "{}" })).rejects.toMatchObject({
      code: MUTATION_BLOCKED,
      status: 0,
    });
    await expect(call("/runs/x", { method: "DELETE" })).rejects.toMatchObject({
      code: MUTATION_BLOCKED,
    });
    await expect(call("/runs/x", { method: "PATCH" })).rejects.toMatchObject({
      code: MUTATION_BLOCKED,
    });
    await expect(uploadDataset(file())).rejects.toMatchObject({
      code: MUTATION_BLOCKED,
    });
    expect(seen).toEqual([]);

    await call("/runs");
    expect(seen.length).toBe(1);
    setMutationBlock(null);
    await call("/runs", { method: "POST", body: "{}" });
    expect(seen.length).toBe(2);
  });

  it("keeps the auth entry routes open while blocked", async () => {
    const seen = capture(202, { requested: true });
    setMutationBlock("This gateway requires a bearer token.");
    await call("/auth/request", { method: "POST", body: "{}" });
    await call("/auth/verify", { method: "POST", body: "{}" });
    expect(seen.length).toBe(2);
  });
});

describe("uploadDataset", () => {
  it("sends the file as CSV and returns the record", async () => {
    const seen = capture(201, {
      summary: {
        data_version: "sha256:" + "a".repeat(64),
        name: "candles.csv",
        candles: 1,
        first_bar: 1_704_067_200,
        last_bar: 1_704_067_200,
        bytes: 64,
      },
      object_key: "datasets/aaa",
      sha256: "sha256:" + "a".repeat(64),
      created_at: "2026-11-13T00:00:00Z",
    });

    const upload = file();
    const record = await uploadDataset(upload);

    expect(seen[0]?.url).toBe("/api/v1/catalog/datasets?name=candles.csv");
    const headers = new Headers(seen[0]?.init.headers);
    expect(headers.get("content-type")).toBe("text/csv");
    expect(headers.get("X-QuantRule-Profile")).toBe(DEFAULT_PROFILE);
    expect(headers.get(CLIENT_CONTRACT_HEADER)).toBe(CONTRACT_HASH);
    expect(headers.get("authorization")).toBeNull();
    expect(seen[0]?.init.body).toBe(upload);
    expect(record.summary.candles).toBe(1);
  });

  it("uses the tolerant route when asked", async () => {
    const seen = capture(201, {
      summary: {
        data_version: "sha256:" + "a".repeat(64),
        name: "candles.csv",
        candles: 1,
        first_bar: 1_704_067_200,
        last_bar: 1_704_067_200,
        bytes: 64,
      },
      object_key: "datasets/aaa",
      sha256: "sha256:" + "a".repeat(64),
      quality: null,
      created_at: "2026-11-13T00:00:00Z",
    });
    await uploadDataset(file(), { tolerant: true });
    expect(seen[0]?.url).toBe("/api/v1/catalog/datasets/tolerant?name=candles.csv");
  });

  it("keeps the stable code on a rejected upload", async () => {
    capture(400, {
      error: { code: "dataset.invalid", message: "line 2: high is below low" },
    });
    try {
      await uploadDataset(file());
      throw new Error("expected a failure");
    } catch (error) {
      expect((error as ApiError).code).toBe("dataset.invalid");
      expect((error as ApiError).status).toBe(400);
    }
  });
});
