import { describe, expect, it } from "bun:test";
import { createHash } from "node:crypto";
import { ApiError } from "./api";
import {
  DocumentExportError,
  RESEARCH_COMPARISON_DOCUMENT_SCHEMA,
  RESEARCH_COMPARISON_PDF,
  RUN_REPORT_DOCUMENT_SCHEMA,
  RUN_REPORT_PDF,
  SIMULATION_REVIEW_DOCUMENT_SCHEMA,
  SIMULATION_REVIEW_PDF,
  documentErrorText,
  researchComparisonPdfPath,
  runReportPdfPath,
  sha256Hex,
  simulationReviewPdfPath,
  verifyDocumentResponse,
} from "./documentExport";

const PDF = new TextEncoder().encode("%PDF-1.7\nverified fixture\n").buffer;
const SHA = `sha256:${createHash("sha256").update(new Uint8Array(PDF)).digest("hex")}`;

function response(overrides: Record<string, string> = {}, bytes: ArrayBuffer = PDF, status = 200) {
  const headers = new Headers({
    "content-type": "application/pdf",
    "content-disposition": 'attachment; filename="run-report.pdf"',
    "x-quantrule-document-schema": RUN_REPORT_DOCUMENT_SCHEMA,
    "x-quantrule-renderer-version": "quantrule.pdf-renderer/v1",
    "x-quantrule-document-sha256": SHA,
    ...overrides,
  });
  return { headers, bytes, status };
}

describe("server document export paths", () => {
  it("uses the shared document endpoints and filenames", () => {
    expect(runReportPdfPath("sha256:" + "a".repeat(64))).toBe(
      `/runs/${encodeURIComponent("sha256:" + "a".repeat(64))}/report.pdf`,
    );
    expect(researchComparisonPdfPath("MODEL-2026-11-17-01")).toBe(
      "/research/runs/MODEL-2026-11-17-01/comparison.pdf",
    );
    expect(researchComparisonPdfPath("MODEL-2026-11-17-01", "b/1")).toBe(
      "/research/runs/MODEL-2026-11-17-01/comparison.pdf?baseline=b%2F1",
    );
    expect(simulationReviewPdfPath("sim/1")).toBe(
      "/simulation/runs/sim%2F1/review.pdf",
    );
    expect(RUN_REPORT_PDF).toBe("run-report.pdf");
    expect(RESEARCH_COMPARISON_PDF).toBe("research-comparison.pdf");
    expect(SIMULATION_REVIEW_PDF).toBe("simulation-review.pdf");
    expect(RUN_REPORT_DOCUMENT_SCHEMA).toBe("quantrule.run-report-document/v1");
    expect(RESEARCH_COMPARISON_DOCUMENT_SCHEMA).toBe(
      "quantrule.research-comparison-document/v1",
    );
    expect(SIMULATION_REVIEW_DOCUMENT_SCHEMA).toBe(
      "quantrule.simulation-review-document/v1",
    );
  });

  it("computes the lowercase hex SHA-256 of the received bytes", async () => {
    expect(`sha256:${await sha256Hex(PDF)}`).toBe(SHA);
  });

  it("verifies headers and returns a receipt with separate source and document ids", async () => {
    const verified = await verifyDocumentResponse("run_report", "run-1", response());
    expect(verified.receipt.kind).toBe("run_report");
    expect(verified.receipt.source_id).toBe("run-1");
    expect(verified.receipt.filename).toBe("run-report.pdf");
    expect(verified.receipt.sha256).toBe(SHA);
    expect(verified.receipt.saved_to).toBeNull();
    expect(verified.mediaType).toBe("application/pdf");
  });

  it("rejects a non-success status, wrong media type, and non-PDF bytes", async () => {
    await expect(verifyDocumentResponse("run_report", "run-1", response({}, PDF, 500))).rejects.toMatchObject({
      code: "document.http_status",
    });
    await expect(
      verifyDocumentResponse("run_report", "run-1", response({ "content-type": "text/plain" })),
    ).rejects.toMatchObject({ code: "document.media_type" });
    const plain = new TextEncoder().encode("not a pdf").buffer;
    await expect(
      verifyDocumentResponse("run_report", "run-1", response({}, plain)),
    ).rejects.toMatchObject({ code: "document.pdf_magic" });
  });

  it("rejects a wrong schema, missing renderer, wrong filename, and checksum mismatch", async () => {
    await expect(
      verifyDocumentResponse(
        "run_report",
        "run-1",
        response({ "x-quantrule-document-schema": "quantrule.other/v1" }),
      ),
    ).rejects.toMatchObject({ code: "document.schema" });
    await expect(
      verifyDocumentResponse(
        "run_report",
        "run-1",
        response({ "x-quantrule-renderer-version": "" }),
      ),
    ).rejects.toMatchObject({ code: "document.renderer" });
    await expect(
      verifyDocumentResponse(
        "run_report",
        "run-1",
        response({ "content-disposition": 'attachment; filename="other.pdf"' }),
      ),
    ).rejects.toMatchObject({ code: "document.filename" });
    await expect(
      verifyDocumentResponse(
        "run_report",
        "run-1",
        response({ "x-quantrule-document-sha256": `sha256:${"0".repeat(64)}` }),
      ),
    ).rejects.toMatchObject({ code: "document.checksum_mismatch" });
    await expect(
      verifyDocumentResponse(
        "run_report",
        "run-1",
        response({ "x-quantrule-document-sha256": "" }),
      ),
    ).rejects.toMatchObject({ code: "document.checksum_missing" });
  });

  it("uses the expected schema and filename per document kind", async () => {
    await expect(
      verifyDocumentResponse(
        "research_comparison",
        "MODEL-1",
        response({}, PDF),
      ),
    ).rejects.toBeInstanceOf(DocumentExportError);
    await expect(
      verifyDocumentResponse("simulation_review", "sim-1", response()),
    ).rejects.toMatchObject({ code: "document.schema" });
  });
});

describe("document export error text", () => {
  it("keeps stable codes for verification and server errors", () => {
    expect(
      documentErrorText(new DocumentExportError("document.checksum_mismatch", "bytes differ")),
    ).toBe("document.checksum_mismatch: bytes differ");
    expect(
      documentErrorText(new ApiError(500, "document.unavailable", "renderer unavailable")),
    ).toBe("document.unavailable: renderer unavailable");
    expect(documentErrorText(new Error("opaque failure"))).toBe("opaque failure");
  });
});
