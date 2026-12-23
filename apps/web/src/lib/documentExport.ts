/**
 * Server-generated PDF document downloads.
 *
 * The bytes come from the same published source, document specification, and
 * renderer as the CLI export and the email attachment. Before anything is saved
 * the browser verifies the server identity headers and the SHA-256 of the
 * received bytes, then returns a server-derived receipt. The browser never
 * renders or rewrites the PDF.
 */

import { ApiError, fetchBytesResponse } from "./api";

/** The fixed filenames the server document endpoints also publish. */
export const RUN_REPORT_PDF = "run-report.pdf";
export const RESEARCH_COMPARISON_PDF = "research-comparison.pdf";
export const SIMULATION_REVIEW_PDF = "simulation-review.pdf";

export const RUN_REPORT_DOCUMENT_SCHEMA = "quantrule.run-report-document/v1";
export const RESEARCH_COMPARISON_DOCUMENT_SCHEMA =
  "quantrule.research-comparison-document/v1";
export const SIMULATION_REVIEW_DOCUMENT_SCHEMA =
  "quantrule.simulation-review-document/v1";

export type DocumentKind =
  | "run_report"
  | "research_comparison"
  | "simulation_review";

/** The receipt shape shared with the shell `DocumentExport` view. */
export interface DocumentExportReceipt {
  kind: DocumentKind;
  source_id: string;
  document_schema: string;
  renderer_version: string;
  sha256: string;
  bytes: number;
  filename: string;
  saved_to: null;
}

export interface VerifiedDocumentExport {
  receipt: DocumentExportReceipt;
  mediaType: string;
  evidence: EvidenceDigest[];
  boundaryNote: string | null;
}

/** One published evidence digest shown separately from the PDF checksum. */
export interface EvidenceDigest {
  label: string;
  value: string | null;
  note: string;
}

/** A browser-side document verification failure with a stable local code. */
export class DocumentExportError extends Error {
  readonly code: string;

  constructor(code: string, message: string) {
    super(message);
    this.name = "DocumentExportError";
    this.code = code;
  }
}

/** The server PDF path for one run report. */
export function runReportPdfPath(runId: string): string {
  return `/runs/${encodeURIComponent(runId)}/report.pdf`;
}

/** The server PDF path for one research comparison. */
export function researchComparisonPdfPath(
  improvementId: string,
  baselineId?: string | null,
): string {
  const base = `/research/runs/${encodeURIComponent(improvementId)}/comparison.pdf`;
  return baselineId === undefined || baselineId === null || baselineId === ""
    ? base
    : `${base}?baseline=${encodeURIComponent(baselineId)}`;
}

/** The server PDF path for one simulation review. */
export function simulationReviewPdfPath(simId: string): string {
  return `/simulation/runs/${encodeURIComponent(simId)}/review.pdf`;
}

function expectedDocument(kind: DocumentKind): {
  schema: string;
  filename: string;
} {
  switch (kind) {
    case "run_report":
      return { schema: RUN_REPORT_DOCUMENT_SCHEMA, filename: RUN_REPORT_PDF };
    case "research_comparison":
      return {
        schema: RESEARCH_COMPARISON_DOCUMENT_SCHEMA,
        filename: RESEARCH_COMPARISON_PDF,
      };
    case "simulation_review":
      return {
        schema: SIMULATION_REVIEW_DOCUMENT_SCHEMA,
        filename: SIMULATION_REVIEW_PDF,
      };
  }
}

function hasPdfMagic(bytes: ArrayBuffer): boolean {
  const header = new Uint8Array(bytes, 0, Math.min(bytes.byteLength, 5));
  return (
    header.length === 5 &&
    header[0] === 0x25 &&
    header[1] === 0x50 &&
    header[2] === 0x44 &&
    header[3] === 0x46 &&
    header[4] === 0x2d
  );
}

function bytesToHex(bytes: ArrayBuffer): string {
  return [...new Uint8Array(bytes)]
    .map((byte) => byte.toString(16).padStart(2, "0"))
    .join("");
}

/** Compute the lowercase hex SHA-256 of the received bytes. */
export async function sha256Hex(bytes: ArrayBuffer): Promise<string> {
  if (typeof crypto === "undefined" || !crypto.subtle) {
    throw new DocumentExportError(
      "document.verification_unavailable",
      "SHA-256 verification is unavailable in this browser context",
    );
  }
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return bytesToHex(digest);
}

function dispositionFilename(value: string): string | null {
  const match = /^attachment;\s*filename="([^"]+)"$/i.exec(value.trim());
  if (match === null) {
    return null;
  }
  const name = match[1]!;
  if (name.length === 0 || name.includes("/") || name.includes("\\")) {
    return null;
  }
  return name;
}

export interface DocumentResponse {
  bytes: ArrayBuffer;
  headers: Headers;
  status: number;
}

/**
 * Validate one document response before saving it.
 *
 * Every check rejects before the caller receives bytes to save. The returned
 * receipt uses server headers and the verified digest; it never contains
 * client-invented metadata.
 */
export async function verifyDocumentResponse(
  kind: DocumentKind,
  sourceId: string,
  response: DocumentResponse,
): Promise<{ bytes: ArrayBuffer; receipt: DocumentExportReceipt; mediaType: string }> {
  if (response.status < 200 || response.status >= 300) {
    throw new DocumentExportError(
      "document.http_status",
      `the server answered ${response.status}`,
    );
  }
  const mediaType = (response.headers.get("content-type") ?? "")
    .split(";")[0]!
    .trim()
    .toLowerCase();
  if (mediaType !== "application/pdf") {
    throw new DocumentExportError(
      "document.media_type",
      "the server response is not application/pdf",
    );
  }
  if (!hasPdfMagic(response.bytes)) {
    throw new DocumentExportError(
      "document.pdf_magic",
      "the server did not return a PDF document",
    );
  }
  const expected = expectedDocument(kind);
  const schema = response.headers.get("x-quantrule-document-schema")?.trim() ?? "";
  if (schema !== expected.schema) {
    throw new DocumentExportError(
      "document.schema",
      "the document schema does not match the requested document",
    );
  }
  const renderer = response.headers.get("x-quantrule-renderer-version")?.trim() ?? "";
  if (renderer.length === 0) {
    throw new DocumentExportError(
      "document.renderer",
      "the server response has no renderer version",
    );
  }
  const disposition = response.headers.get("content-disposition") ?? "";
  const filename = dispositionFilename(disposition);
  if (filename !== expected.filename) {
    throw new DocumentExportError(
      "document.filename",
      "the download filename does not match the requested document",
    );
  }
  const declared = response.headers.get("x-quantrule-document-sha256")?.trim() ?? "";
  if (declared.length === 0) {
    throw new DocumentExportError(
      "document.checksum_missing",
      "the server response has no document checksum",
    );
  }
  const computed = `sha256:${await sha256Hex(response.bytes)}`;
  if (declared.toLowerCase() !== computed) {
    throw new DocumentExportError(
      "document.checksum_mismatch",
      "the server document checksum does not match the received bytes",
    );
  }
  return {
    bytes: response.bytes,
    mediaType,
    receipt: {
      kind,
      source_id: sourceId,
      document_schema: schema,
      renderer_version: renderer,
      sha256: computed,
      bytes: response.bytes.byteLength,
      filename,
      saved_to: null,
    },
  };
}

function saveBytes(bytes: ArrayBuffer, filename: string): void {
  const url = URL.createObjectURL(new Blob([bytes], { type: "application/pdf" }));
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  setTimeout(() => {
    anchor.remove();
    URL.revokeObjectURL(url);
  }, 0);
}

async function downloadPdf(
  kind: DocumentKind,
  sourceId: string,
  path: string,
  evidence: EvidenceDigest[],
  boundaryNote: string | null,
): Promise<VerifiedDocumentExport> {
  const response = await fetchBytesResponse(path);
  const verified = await verifyDocumentResponse(kind, sourceId, response);
  saveBytes(verified.bytes, verified.receipt.filename);
  return {
    receipt: verified.receipt,
    mediaType: verified.mediaType,
    evidence,
    boundaryNote,
  };
}

/** Download and verify the server-generated run report PDF. */
export async function downloadRunReportPdf(
  runId: string,
  evidence: EvidenceDigest[] = [],
): Promise<VerifiedDocumentExport> {
  return downloadPdf("run_report", runId, runReportPdfPath(runId), evidence, null);
}

/** Download and verify the server-generated research comparison PDF. */
export async function downloadResearchComparisonPdf(
  improvementId: string,
  baselineId?: string | null,
  evidence: EvidenceDigest[] = [],
): Promise<VerifiedDocumentExport> {
  return downloadPdf(
    "research_comparison",
    improvementId,
    researchComparisonPdfPath(improvementId, baselineId),
    evidence,
    null,
  );
}

/** Download and verify the server-generated simulation review PDF. */
export async function downloadSimulationReviewPdf(
  simId: string,
  evidence: EvidenceDigest[] = [],
): Promise<VerifiedDocumentExport> {
  return downloadPdf(
    "simulation_review",
    simId,
    simulationReviewPdfPath(simId),
    evidence,
    "Research plane — never evidence. A simulation has no run id and no canonical digest.",
  );
}

/** A readable browser verification failure. */
export function documentErrorText(error: unknown): string {
  if (error instanceof DocumentExportError || error instanceof ApiError) {
    return `${error.code}: ${error.message}`;
  }
  return error instanceof Error ? error.message : String(error);
}
