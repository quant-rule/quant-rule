/**
 * The migrated screens are wired to the generated contract.
 *
 * These assertions cover what a unit test can see without a DOM: the submit
 * forms and filter bars take their fields, defaults, and enum values from the
 * generated command specs, and every record view the screens render declares
 * the server-owned `allowed_actions` field.
 */
import { describe, expect, it } from "bun:test";

import { optionLimit, optionText } from "./commandFilters";
import { VIEWS } from "./generated/contract";
import { formFields, initialValues } from "./optionForm";
import { tableCells } from "./recordView";
import { requireCommand } from "./screens";

describe("stage screens", () => {
  it("take the submit positionals from the generated stage.run commands", () => {
    const model = formFields(requireCommand("stage.run.model"));
    expect(model.map((field) => field.name)).toEqual(["data_version", "config_id"]);
    expect(model.every((field) => field.kind === "positional" && field.required)).toBe(true);

    const strategy = formFields(requireCommand("stage.run.strategy"));
    expect(strategy.map((field) => field.name)).toEqual([
      "model_artifact_id",
      "config_id",
    ]);

    const portfolio = formFields(requireCommand("stage.run.portfolio"));
    expect(portfolio.map((field) => field.name)).toEqual([
      "decisions_artifact_id",
      "config_id",
    ]);
    for (const command of [
      "stage.run.model",
      "stage.run.strategy",
      "stage.run.portfolio",
    ] as const) {
      expect(requireCommand(command).options).toEqual([]);
    }
  });

  it("take the filter options and the 50-row default from stage.list", () => {
    const fields = formFields(requireCommand("stage.list"));
    expect(fields.map((field) => field.name)).toEqual(["kind", "status", "limit"]);
    expect(fields.find((field) => field.name === "kind")?.values).toEqual([
      "model",
      "strategy",
      "portfolio",
    ]);
    expect(fields.find((field) => field.name === "status")?.values).toEqual([
      "queued",
      "running",
      "succeeded",
      "failed",
      "cancelled",
    ]);
    const limit = fields.find((field) => field.name === "limit");
    expect(limit?.defaultValue).toBe("50");
    expect(limit?.min).toBe(1);
    expect(limit?.max).toBe(200);
    expect(initialValues(fields).limit).toBe("50");
  });

  it("render allowed_actions on the stage summary and detail", () => {
    for (const view of [VIEWS.StageRunSummary, VIEWS.StageRunDetail]) {
      expect(view.fields.map((field) => field.name)).toContain("allowed_actions");
    }
    const summary = {
      stage_run_id: "sha256:" + "a".repeat(64),
      kind: "model",
      state: "running",
      config_id: "cfg",
      submitted_at: "2026-12-01T00:00:00Z",
      artifact_id: null,
      cited: false,
      evidence: false,
      allowed_actions: ["cancel", "delete"],
    };
    const cells = tableCells(VIEWS.StageRunSummary, summary);
    expect(cells.find((cell) => cell.field === "allowed_actions")?.value).toEqual([
      "cancel",
      "delete",
    ]);
  });
});

describe("runs screens", () => {
  it("take the status filter and the 50-row default from run.list", () => {
    const fields = formFields(requireCommand("run.list"));
    expect(fields.map((field) => field.name)).toEqual(["status", "limit"]);
    expect(fields.find((field) => field.name === "status")?.values).toEqual([
      "queued",
      "running",
      "succeeded",
      "failed",
      "cancelled",
    ]);
    expect(initialValues(fields).limit).toBe("50");
  });

  it("render allowed_actions on the run summary and detail", () => {
    for (const view of [VIEWS.RunSummary, VIEWS.RunDetail]) {
      expect(view.fields.map((field) => field.name)).toContain("allowed_actions");
    }
  });
});

describe("generated filter values", () => {
  it("accepts only a value the generated enum names", () => {
    const stage = requireCommand("stage.list");
    expect(optionText(stage, { kind: "portfolio" }, "kind")).toBe("portfolio");
    expect(optionText(stage, { kind: "all" }, "kind")).toBeUndefined();
    expect(optionText(stage, { kind: "" }, "kind")).toBeUndefined();
    expect(optionText(stage, {}, "kind")).toBeUndefined();
  });

  it("takes the limit default, minimum, and maximum from the command", () => {
    const run = requireCommand("run.list");
    expect(optionLimit(run, {})).toBe(50);
    expect(optionLimit(run, { limit: "" })).toBe(50);
    expect(optionLimit(run, { limit: "0" })).toBe(50);
    expect(optionLimit(run, { limit: "20" })).toBe(20);
    expect(optionLimit(run, { limit: "9999" })).toBe(200);
  });
});

describe("research artifact screens", () => {
  it("take the pack filters from pack.list", () => {
    const fields = formFields(requireCommand("pack.list"));
    expect(fields.map((field) => field.name)).toEqual(["kind", "state"]);
    expect(fields.find((field) => field.name === "kind")?.values).toEqual([
      "strategy",
      "portfolio",
      "execution",
    ]);
    expect(fields.find((field) => field.name === "state")?.values).toEqual([
      "draft",
      "validated",
      "frozen",
      "retired",
    ]);
  });

  it("take the signal limit from signal.list and default it to 50", () => {
    const fields = formFields(requireCommand("signal.list"));
    expect(fields.map((field) => field.name)).toEqual(["limit"]);
    expect(initialValues(fields).limit).toBe("50");
  });

  it("take the signal create options from signal.create", () => {
    const fields = formFields(requireCommand("signal.create"));
    expect(fields.map((field) => field.name)).toEqual([
      "model-artifact",
      "data-version",
      "config",
      "strategy-pack",
    ]);
    expect(fields.every((field) => field.kind === "option" && field.required)).toBe(
      true,
    );
  });

  it("render allowed_actions on the pack summary and record", () => {
    for (const view of [VIEWS.PackSummary, VIEWS.PackRecord]) {
      expect(view.fields.map((field) => field.name)).toContain("allowed_actions");
    }
  });

  it("renders the signal detail through the artifact view", () => {
    expect(VIEWS.ArtifactRecord.fields.map((field) => field.name)).toEqual([
      "summary",
      "object_key",
      "sha256",
    ]);
    expect(VIEWS.ArtifactSummary.fields.map((field) => field.name)).toEqual([
      "artifact_id",
      "kind",
      "bytes",
      "created_at",
    ]);
  });
});
