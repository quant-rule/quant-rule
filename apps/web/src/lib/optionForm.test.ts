/**
 * The generated form derives every option and positional from the contract.
 *
 * These tests use real contract entries so a missing option, default, bound, or
 * enum value fails here before a screen can quietly omit it.
 */
import { describe, expect, it } from "bun:test";

import { requireCommand } from "./screens";
import {
  complete,
  effectiveValues,
  formFields,
  formPayload,
  initialValues,
  type FormValues,
} from "./optionForm";

describe("form fields", () => {
  it("renders the upload positionals and options with their contract metadata", () => {
    const fields = formFields(requireCommand("dataset.upload"));
    expect(fields.map((field) => field.name)).toEqual([
      "csv-path",
      "name",
      "tolerant",
    ]);

    const file = fields[0]!;
    expect(file.kind).toBe("positional");
    expect(file.control).toBe("file");
    expect(file.required).toBe(true);

    const name = fields[1]!;
    expect(name.kind).toBe("option");
    expect(name.control).toBe("text");
    expect(name.required).toBe(false);
    expect(name.defaultValue).toBeNull();

    const tolerant = fields[2]!;
    expect(tolerant.control).toBe("boolean");
    expect(tolerant.required).toBe(false);
  });

  it("renders a default and a bound integer", () => {
    const fields = formFields(requireCommand("run.list"));
    expect(fields.map((field) => field.name)).toEqual(["status", "limit"]);

    const status = fields[0]!;
    expect(status.control).toBe("enum");
    expect(status.values).toEqual([
      "queued",
      "running",
      "succeeded",
      "failed",
      "cancelled",
    ]);
    expect(status.required).toBe(false);

    const limit = fields[1]!;
    expect(limit.control).toBe("number");
    expect(limit.defaultValue).toBe("50");
    expect(limit.min).toBe(1);
    expect(limit.max).toBe(200);
    expect(limit.required).toBe(false);
  });

  it("carries the contract lookup source for a reference field", () => {
    const submit = formFields(requireCommand("run.submit"));
    expect(submit.find((field) => field.name === "model-artifact")?.lookup).toBe(
      "model-artifact",
    );
    const research = formFields(requireCommand("research.create"));
    expect(research.find((field) => field.name === "data-version")?.lookup).toBe(
      "dataset",
    );
    expect(research.find((field) => field.name === "config")?.lookup).toBe("config");
  });

  it("keeps a required option and its lower bound", () => {
    const fields = formFields(requireCommand("stage.explain"));
    const bar = fields.find((field) => field.name === "bar");
    expect(bar?.control).toBe("number");
    expect(bar?.required).toBe(true);
    expect(bar?.min).toBe(0);
    expect(bar?.max).toBeNull();
  });

  it("restricts a composed form without changing the field metadata", () => {
    const fields = formFields(requireCommand("run.submit"), ["model-artifact"]);
    expect(fields.map((field) => field.name)).toEqual(["model-artifact"]);
    expect(fields[0]!.kind).toBe("option");
    expect(fields[0]!.control).toBe("text");
  });
});

describe("form values", () => {
  it("starts from the contract defaults", () => {
    const fields = formFields(requireCommand("run.list"));
    const values = initialValues(fields);
    expect(values.status).toBe("");
    expect(values.limit).toBe("50");
  });

  it("merges the current values over the defaults", () => {
    const fields = formFields(requireCommand("run.list"));
    expect(effectiveValues(fields, {})).toEqual({ status: "", limit: "50" });
    expect(effectiveValues(fields, { status: "failed", limit: "10" })).toEqual({
      status: "failed",
      limit: "10",
    });
  });

  it("requires a value only for a required field", () => {
    const fields = formFields(requireCommand("stage.explain"));
    expect(complete(fields, initialValues(fields))).toBe(false);
    expect(
      complete(fields, { stage_run_id: "stg-1", bar: "0" }),
    ).toBe(true);
    expect(complete(fields, { stage_run_id: "stg-1", bar: "" })).toBe(false);
  });

  it("splits options and positionals into the submit payload", () => {
    const fields = formFields(requireCommand("dataset.upload"));
    const file = new File(["date,open\n"], "candles.csv");
    const values: FormValues = {
      "csv-path": file,
      name: "btc-1m",
      tolerant: true,
    };
    const payload = formPayload(fields, values);
    expect(payload.options).toEqual({ name: "btc-1m", tolerant: true });
    expect(payload.positionals["csv-path"]).toBe(file);
  });

  it("keeps a false flag and an empty optional value in the payload", () => {
    const fields = formFields(requireCommand("dataset.upload"));
    const file = new File(["date,open\n"], "candles.csv");
    const payload = formPayload(fields, {
      "csv-path": file,
      name: "",
      tolerant: false,
    });
    expect(payload.options).toEqual({ name: "", tolerant: false });
  });
});
