import { describe, expect, it } from "bun:test";

import { descriptionNodes } from "./description";
import { VIEWS } from "./generated/contract";

const RUN = {
  run_id: "sha256:run",
  status: "succeeded",
  owner: "default",
  stages: [
    { name: "data", state: "done", elapsed_ms: 12 },
    { name: "model", state: "done", elapsed_ms: 40 },
  ],
  model_artifact_id: null,
  provenance: {
    data_version: "sha256:data",
    config_hash: "sha256:config",
    config_hash_unavailable: null,
    model_version: "M1.3",
    image_digest: "sha256:image",
    image_digest_unavailable: null,
  },
  artifacts: [{ name: "manifest.json", bytes: 10, sha256: "sha256:manifest" }],
  digest: "sha256:digest",
  error: null,
};

describe("the description nodes", () => {
  it("renders an array of records as a table node, not numbered rows", () => {
    const nodes = descriptionNodes(VIEWS.RunDetail!, RUN);
    const stages = nodes.find((node) => node.path === "stages");
    expect(stages?.kind).toBe("table");
    if (stages?.kind === "table") {
      expect(stages.view.name).toBe("StageProgress");
      expect(stages.rows).toHaveLength(2);
    }
  });

  it("keeps a nested object as a titled group", () => {
    const nodes = descriptionNodes(VIEWS.RunDetail!, RUN);
    const provenance = nodes.find((node) => node.path === "provenance");
    expect(provenance?.kind).toBe("group");
    if (provenance?.kind === "group") {
      expect(provenance.nodes.map((node) => node.path)).toContain("provenance.data_version");
    }
  });

  it("marks an identifier so the screen can offer a copy action", () => {
    const nodes = descriptionNodes(VIEWS.RunDetail!, RUN);
    const run = nodes.find((node) => node.path === "run_id");
    expect(run?.kind).toBe("pair");
    if (run?.kind === "pair") {
      expect(run.identifier).toBe(true);
    }
  });

  it("hides an unavailable reason while the value is present", () => {
    const nodes = descriptionNodes(VIEWS.RunDetail!, RUN);
    const provenance = nodes.find((node) => node.path === "provenance");
    if (provenance?.kind !== "group") throw new Error("provenance is not a group");
    const paths = provenance.nodes.map((node) => node.path);
    expect(paths).toContain("provenance.config_hash");
    expect(paths).not.toContain("provenance.config_hash_unavailable");
  });

  it("shows the unavailable reason when the value is missing", () => {
    const missing = {
      ...RUN,
      provenance: { ...RUN.provenance, config_hash: null, config_hash_unavailable: "not_recorded" },
    };
    const nodes = descriptionNodes(VIEWS.RunDetail!, missing);
    const provenance = nodes.find((node) => node.path === "provenance");
    if (provenance?.kind !== "group") throw new Error("provenance is not a group");
    expect(provenance.nodes.map((node) => node.path)).toContain("provenance.config_hash_unavailable");
  });

  it("carries the raw value in data-value for every pair", () => {
    const nodes = descriptionNodes(VIEWS.RunDetail!, RUN);
    for (const node of nodes) {
      if (node.kind === "pair") expect(node.dataValue).not.toBe("");
    }
  });
});
