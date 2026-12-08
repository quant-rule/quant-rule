import { describe, expect, it } from "bun:test";
import { byDataVersion, byPackId } from "./recordOrder";

describe("contract table order", () => {
  it("sorts datasets by data_version", () => {
    const rows = [
      { data_version: "sha256:cc" },
      { data_version: "sha256:aa" },
      { data_version: "sha256:bb" },
    ];
    expect(rows.sort(byDataVersion).map((row) => row.data_version)).toEqual([
      "sha256:aa",
      "sha256:bb",
      "sha256:cc",
    ]);
  });

  it("sorts packs by pack_id", () => {
    const rows = [{ pack_id: "pack_b" }, { pack_id: "pack_a" }];
    expect(rows.sort(byPackId).map((row) => row.pack_id)).toEqual([
      "pack_a",
      "pack_b",
    ]);
  });
});
