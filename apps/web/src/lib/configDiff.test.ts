import { describe, expect, it } from "bun:test";

import { configDiffRows } from "./configDiff";
import type { ConfigDetail } from "./types";

function detail(references: ConfigDetail["references"]): ConfigDetail {
  return {
    summary: {
      config_id: "cfg",
      name: "config",
      profile_id: "default",
      created_at: "2026-12-10T00:00:00Z",
      config_hash: null,
    },
    created_at: "2026-12-10T00:00:00Z",
    run: null,
    data: null,
    model: null,
    execution: null,
    portfolio: null,
    strategy: null,
    references,
  } as unknown as ConfigDetail;
}

describe("configDiffRows", () => {
  it("reports no change when the references are equal", () => {
    const reference: ConfigDetail["references"][number] = {
      kind: "strategy_pack",
      id: "sha256:1",
      hash: "sha256:1",
    };
    expect(
      configDiffRows(detail([reference]), detail([{ ...reference }])),
    ).toEqual([]);
  });

  it("reports a reference-only change", () => {
    const rows = configDiffRows(
      detail([{ kind: "strategy_pack", id: "sha256:1", hash: "sha256:1" }]),
      detail([{ kind: "strategy_pack", id: "sha256:2", hash: "sha256:2" }]),
    );
    expect(rows.length).toBeGreaterThan(0);
    expect(rows.every((row) => row.path.startsWith("sections.references"))).toBe(true);
    expect(rows.some((row) => row.path === "sections.references[0].id")).toBe(true);
  });
});
