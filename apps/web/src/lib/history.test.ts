import { afterEach, describe, expect, it } from "bun:test";
import { readFileSync } from "node:fs";

import {
  archive,
  canArchive,
  erase,
  HISTORY_KINDS,
  list,
  previewAction,
  previewText,
} from "./history";

const originalFetch = globalThis.fetch;

afterEach(() => {
  globalThis.fetch = originalFetch;
});

function respond(body: unknown): void {
  globalThis.fetch = (async () =>
    new Response(JSON.stringify(body), {
      status: 200,
      headers: { "content-type": "application/json" },
    })) as unknown as typeof fetch;
}

describe("history kinds", () => {
  it("lists every runtime kind and refuses stage archive", () => {
    expect(HISTORY_KINDS.map((kind) => kind.id)).toEqual([
      "run",
      "stage",
      "research",
      "simulation",
      "dataset",
    ]);
    expect(canArchive("stage")).toBe(false);
    expect(canArchive("run")).toBe(true);
    expect(canArchive("dataset")).toBe(true);
  });
});

describe("history list", () => {
  it("normalizes a run and carries its archived state", async () => {
    respond([
      {
        run_id: "sha256:" + "a".repeat(64),
        status: "failed",
        config_id: "cfg",
        data_version: "sha256:" + "b".repeat(64),
        submitted_at: "2026-11-20T00:00:00Z",
        elapsed_ms: null,
        archived_at: "2026-11-20T01:00:00Z",
      },
    ]);
    const rows = await list("run", true);
    expect(rows).toEqual([
      {
        kind: "run",
        id: "sha256:" + "a".repeat(64),
        state: "failed",
        timestamp: "2026-11-20T00:00:00Z",
        archived_at: "2026-11-20T01:00:00Z",
        bytes: null,
        allowed_actions: [],
      },
    ]);
  });

  it("bounds every list limit and never slices a negative dataset limit", async () => {
    const requested: string[] = [];
    globalThis.fetch = (async (input: RequestInfo | URL) => {
      requested.push(String(input));
      return new Response(JSON.stringify([]), {
        status: 200,
        headers: { "content-type": "application/json" },
      });
    }) as unknown as typeof fetch;
    await list("run", false, -5);
    await list("simulation", false, 0);
    await list("run", false, 9999);
    const rows = await list("dataset", false, -5);
    expect(rows).toEqual([]);
    expect(requested[0]).toContain("/runs?limit=50");
    expect(requested[1]).toContain("/simulation/runs?limit=50");
    expect(requested[2]).toContain("/runs?limit=200");
  });

  it("reads the dataset history filter", async () => {
    let requested = "";
    globalThis.fetch = (async (input: RequestInfo | URL) => {
      requested = String(input);
      return new Response(
        JSON.stringify([
          {
            data_version: "sha256:" + "c".repeat(64),
            name: "candles.csv",
            candles: 10,
            first_bar: 1,
            last_bar: 10,
            bytes: 128,
            archived_at: "2026-11-20T00:00:00Z",
          },
        ]),
        { status: 200, headers: { "content-type": "application/json" } },
      );
    }) as unknown as typeof fetch;
    const rows = await list("dataset", true);
    expect(requested).toContain("/api/v1/catalog/datasets?include_archived=true");
    expect(rows[0]?.archived_at).toBe("2026-11-20T00:00:00Z");
    expect(rows[0]?.bytes).toBe(128);
  });
});

describe("history actions", () => {
  it("archives through the kind path", async () => {
    let requested = "";
    globalThis.fetch = (async (input: RequestInfo | URL) => {
      requested = String(input);
      return new Response(JSON.stringify({ sim_id: "sim-1" }), {
        status: 200,
        headers: { "content-type": "application/json" },
      });
    }) as unknown as typeof fetch;
    await archive("simulation", "sim-1");
    expect(requested).toContain("/api/v1/simulation/runs/sim-1/archive");
  });

  it("refuses an erase when the confirmation differs", async () => {
    let called = false;
    globalThis.fetch = (async () => {
      called = true;
      return new Response("{}", { status: 200 });
    }) as unknown as typeof fetch;
    await expect(erase("run", "sha256:a", "sha256:b")).rejects.toThrow(
      "confirmation",
    );
    expect(called).toBe(false);
  });
});


describe("history preview", () => {
  it("describes the dry-run intent without calling the server", () => {
    let called = false;
    globalThis.fetch = (async () => {
      called = true;
      return new Response("{}", { status: 200 });
    }) as unknown as typeof fetch;

    const result = previewAction("archive", "run", "sha256:" + "a".repeat(64));
    expect(result).toEqual({
      kind: "run",
      id: "sha256:" + "a".repeat(64),
      dry_run: true,
      bytes: null,
    });
    expect(previewText("archive", "run", result.id)).toBe(
      `would archive run ${result.id}`,
    );
    expect(previewText("erase", "dataset", "sha256:" + "b".repeat(64))).toContain(
      "would erase dataset",
    );
    expect(called).toBe(false);
  });
});

describe("history parity fixture", () => {
  it("names the same five kinds the browser renders", () => {
    const fixture = JSON.parse(
      readFileSync(
        new URL("../../../../tests/fixtures/client-parity/api.json", import.meta.url),
        "utf8",
      ),
    ) as { history_kinds: string[] };
    expect(HISTORY_KINDS.map((kind) => kind.id) as string[]).toEqual(
      fixture.history_kinds,
    );
  });
});

describe("history list without an explicit limit", () => {
  it("requests the contract default for every kind and caps datasets", async () => {
    const requested: string[] = [];
    const datasets = Array.from({ length: 51 }, (_, index) => ({
      data_version: "sha256:" + String(index).padStart(64, "0"),
      name: `candles-${index}.csv`,
      candles: 10,
      first_bar: 1,
      last_bar: 10,
      bytes: 128,
      archived_at: null,
    }));
    globalThis.fetch = (async (input: RequestInfo | URL) => {
      const url = String(input);
      requested.push(url);
      const body = url.includes("/catalog/datasets") ? datasets : [];
      return new Response(JSON.stringify(body), {
        status: 200,
        headers: { "content-type": "application/json" },
      });
    }) as unknown as typeof fetch;
    for (const kind of HISTORY_KINDS.map((item) => item.id)) {
      const rows = await list(kind, false);
      if (kind === "dataset") {
        expect(rows).toHaveLength(50);
      } else {
        expect(rows).toEqual([]);
      }
    }
    expect(requested).toHaveLength(5);
    for (const url of requested) {
      const parsed = new URL(url, "http://quantrule.test");
      if (parsed.pathname.endsWith("/catalog/datasets")) {
        continue;
      }
      expect(parsed.searchParams.get("limit")).toBe("50");
    }
    expect(requested.some((url) => url.includes("/catalog/datasets"))).toBe(true);
  });
});
