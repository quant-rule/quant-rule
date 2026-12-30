/**
 * The generated renderers emit every field a `ViewSpec` declares.
 *
 * `RecordTable` renders `tableCells` and `RecordDetail` renders `detailRows`
 * one cell/row per field, so these assertions cover the DOM's `data-field` map:
 * a scalar, a nested object, and an array of object items.
 */
import { describe, expect, it } from "bun:test";

import { VIEWS } from "./generated/contract";
import {
  defaultDisplay,
  detailRows,
  directionOf,
  formatNumber,
  getPath,
  jsonValue,
  tableCells,
  tableColumns,
} from "./recordView";

const DIGEST = "sha256:" + "a".repeat(64);

const DATASET = {
  summary: {
    data_version: DIGEST,
    name: "candles.csv",
    candles: 4,
    first_bar: 1_704_067_200,
    last_bar: 1_704_067_260,
    bytes: 128,
    archived_at: null,
    allowed_actions: ["archive"],
  },
  object_key: "datasets/" + "b".repeat(64),
  sha256: DIGEST,
  quality: {
    rows_read: 8,
    accepted: 4,
    rejected: 4,
    duplicates: 1,
    out_of_order: 1,
    invalid: 2,
    skipped: [
      { line: 4, reason: "duplicate" },
      { line: 5, reason: "misaligned" },
    ],
  },
  created_at: "2026-11-13T00:00:00Z",
  allowed_actions: ["archive", "erase"],
};

const STAGE = {
  stage_run_id: "stg-1",
  kind: "model",
  state: "succeeded",
  owner: "default",
  config_id: "cfg_valid",
  input: {
    kind: "model_artifacts",
    selection_digest: DIGEST,
    model_artifact_ids: [DIGEST],
  },
  provenance: {
    data_version: DIGEST,
    config_hash: DIGEST,
    model_version: "1.8.0",
    image_digest: DIGEST,
  },
  artifact: {
    artifact_id: DIGEST,
    files: [{ name: "events.csv", bytes: 12, sha256: DIGEST }],
  },
  submitted_at: "2026-11-13T00:00:00Z",
  error: null,
  attempts: 1,
  cited: false,
  evidence: false,
  allowed_actions: ["fetch"],
};

describe("RecordDetail rows", () => {
  it("emits every field path of a nested object and an array of objects", () => {
    const paths = detailRows(VIEWS.DatasetRecord, DATASET).map((row) => row.path);

    for (const field of VIEWS.DatasetRecord.fields) {
      expect(paths, `DatasetRecord.${field.name}`).toContain(field.name);
    }
    for (const field of VIEWS.DatasetSummary.fields) {
      expect(paths, `DatasetSummary.${field.name}`).toContain(`summary.${field.name}`);
    }
    for (const field of VIEWS.QualityReport.fields) {
      expect(paths, `QualityReport.${field.name}`).toContain(`quality.${field.name}`);
    }
    for (const field of VIEWS.SkippedRow.fields) {
      expect(paths, `SkippedRow.${field.name}`).toContain(
        `quality.skipped[0].${field.name}`,
      );
      expect(paths, `SkippedRow.${field.name} second item`).toContain(
        `quality.skipped[1].${field.name}`,
      );
    }
  });

  it("emits every field path of a nested object and an array view", () => {
    const rows = detailRows(VIEWS.StageRunDetail, STAGE);
    const paths = rows.map((row) => row.path);

    for (const field of VIEWS.StageRunDetail.fields) {
      expect(paths, `StageRunDetail.${field.name}`).toContain(field.name);
    }
    for (const field of VIEWS.StageInput.fields) {
      expect(paths, `StageInput.${field.name}`).toContain(`input.${field.name}`);
    }
    for (const field of VIEWS.StageArtifact.fields) {
      expect(paths, `StageArtifact.${field.name}`).toContain(`artifact.${field.name}`);
    }
    for (const field of VIEWS.ArtifactRef.fields) {
      expect(paths, `ArtifactRef.${field.name}`).toContain(
        `artifact.files[0].${field.name}`,
      );
    }
  });

  it("keeps every value raw in data-value and formatted only in the text", () => {
    const rows = detailRows(VIEWS.DatasetRecord, DATASET);
    for (const row of rows) {
      expect(row.dataValue).toBe(jsonValue(row.value));
    }
    const candles = rows.find((row) => row.path === "summary.candles");
    expect(candles?.dataValue).toBe("4");
    expect(candles?.display).toBe("4");
    const skipped = rows.find((row) => row.path === "quality.skipped");
    expect(skipped?.dataValue).toBe(JSON.stringify(DATASET.quality.skipped));
    expect(skipped?.display).toBe("2 items");
  });

  it("marks the array field so a screen can keep its detail test id", () => {
    const rows = detailRows(
      VIEWS.DatasetRecord,
      DATASET,
      { testIds: { "quality.skipped": "dataset-skipped" } },
    );
    expect(rows.find((row) => row.path === "quality.skipped")?.testId).toBe(
      "dataset-skipped",
    );
  });
});

describe("RecordTable cells", () => {
  it("emits one cell for every field in contract order", () => {
    const cells = tableCells(VIEWS.DatasetSummary, DATASET.summary);
    expect(cells.map((cell) => cell.field)).toEqual(
      VIEWS.DatasetSummary.fields.map((field) => field.name),
    );
    for (const cell of cells) {
      expect(cell.dataValue).toBe(jsonValue(cell.value));
    }
    expect(cells.find((cell) => cell.field === "allowed_actions")?.dataValue).toBe(
      JSON.stringify(["archive"]),
    );
    expect(cells.find((cell) => cell.field === "candles")?.display).toBe("4");
  });

  it("names every column from the contract", () => {
    const columns = tableColumns(VIEWS.DatasetSummary);
    expect(columns.map((column) => column.field.name)).toEqual(
      VIEWS.DatasetSummary.fields.map((field) => field.name),
    );
    expect(columns.find((column) => column.field.name === "data_version")?.label).toBe(
      "Data version",
    );
  });

  it("renders the baseline model_version field in the table and detail", () => {
    const baseline = {
      baseline_id: "MODEL-2026-11-04-04..05",
      tier: "model",
      model_version: "model:price-core@2026-12-25",
      run_id: "MODEL-2026-11-04-04..05",
      improvement_id: null,
      accepted_by: "Human",
      accepted_on: "2026-11-04",
      scope: "1m",
      supersedes: null,
      created_at: "2026-11-04T00:00:00Z",
    };
    const rows = detailRows(VIEWS.BaselineRecord, baseline);
    const detail = rows.find((row) => row.path === "model_version");
    expect(detail?.value).toBe("model:price-core@2026-12-25");
    expect(detail?.dataValue).toBe(JSON.stringify("model:price-core@2026-12-25"));
    expect(detail?.display).toBe("model:price-core@2026-12-25");
    const cells = tableCells(VIEWS.BaselineRecord, baseline);
    expect(cells.find((cell) => cell.field === "model_version")?.display).toBe(
      "model:price-core@2026-12-25",
    );
  });

  it("renders partition coverage instruments in the contract view", () => {
    const coverage = {
      partition: "model_confirmation",
      from: "2023-01-01",
      to: "2023-12-31",
      overlap_from: null,
      overlap_to: null,
      overlap_days: 0,
      covered: false,
      instruments: ["EURUSD", "XAUUSD"],
    };
    const cells = tableCells(VIEWS.PartitionCoverage, coverage);
    expect(cells.find((cell) => cell.field === "partition")?.display).toBe(
      "model_confirmation",
    );
    expect(cells.find((cell) => cell.field === "instruments")?.value).toEqual([
      "EURUSD",
      "XAUUSD",
    ]);
  });

  it("applies a screen formatter without changing the raw value", () => {
    const cells = tableCells(
      VIEWS.DatasetSummary,
      DATASET.summary,
      { first_bar: (value) => `bar ${String(value)}` },
    );
    const cell = cells.find((item) => item.field === "first_bar");
    expect(cell?.display).toBe("bar 1704067200");
    expect(cell?.dataValue).toBe("1704067200");
  });

  it("reads a dotted field name as a nested path", () => {
    const nested = {
      name: "Synthetic",
      fields: [
        {
          name: "summary.name",
          type: "string",
          nullable: false,
          values: [],
          format: null,
          direction: null,
          item_view: null,
          view: null,
        },
      ],
    };
    const cells = tableCells(nested, { summary: { name: "candles.csv" } });
    expect(cells[0]?.field).toBe("summary.name");
    expect(cells[0]?.display).toBe("candles.csv");
    expect(cells[0]?.dataValue).toBe(JSON.stringify("candles.csv"));
  });
});

describe("field access", () => {
  it("reads a dotted path and an indexed path", () => {
    expect(getPath({ summary: { name: "candles.csv" } }, "summary.name")).toBe(
      "candles.csv",
    );
    expect(getPath({ events: [{ code: 7 }] }, "events[0].code")).toBe(7);
    expect(getPath({ summary: null }, "summary.name")).toBeUndefined();
  });

  it("renders a missing value as null and a recorded zero as zero", () => {
    expect(jsonValue(undefined)).toBe("null");
    expect(jsonValue(0)).toBe("0");
    expect(defaultDisplay(null)).toBe("none");
    expect(defaultDisplay(0)).toBe("0");
    expect(defaultDisplay(false)).toBe("false");
  });
});

describe("numeric formats", () => {
  it("formats the contract's six presentation kinds without changing the value", () => {
    expect(formatNumber("percent", 0.1234)).toBe("12.34%");
    expect(formatNumber("currency", 1234.5)).toBe("1,234.50");
    expect(formatNumber("currency", -1234.5)).toBe("-1,234.50");
    expect(formatNumber("bps", 12.345)).toBe("12.35 bps");
    expect(formatNumber("r", 1.2)).toBe("1.20R");
    expect(formatNumber("duration", 1_234)).toBe("1.2s");
    expect(formatNumber("duration", 125_000)).toBe("2m 5s");
    expect(formatNumber("signed", 12.3)).toBe("+12.30");
    expect(formatNumber("signed", -12.3)).toBe("-12.30");
    expect(formatNumber("signed", 0)).toBe("+0.00");
    expect(formatNumber("percent", null)).toBe("—");
    expect(formatNumber(null, 0.5)).toBeNull();
  });

  it("reads direction-of-good from the generated field metadata", () => {
    const metrics = VIEWS.RunMetrics.fields;
    const total = metrics.find((field) => field.name === "total_return");
    const drawdown = metrics.find((field) => field.name === "max_drawdown");
    expect(total === undefined ? null : directionOf(total)).toBe("higher");
    expect(drawdown === undefined ? null : directionOf(drawdown)).toBe("lower");
  });

  it("uses the format in table cells and keeps the raw value in data-value", () => {
    const cells = tableCells(VIEWS.RunMetrics, {
      total_return: 0.1234,
      max_drawdown: 0.05,
    });
    const total = cells.find((cell) => cell.field === "total_return");
    const drawdown = cells.find((cell) => cell.field === "max_drawdown");
    expect(total?.display).toBe("12.34%");
    expect(total?.dataValue).toBe("0.1234");
    expect(drawdown?.display).toBe("5.00%");
  });
});
