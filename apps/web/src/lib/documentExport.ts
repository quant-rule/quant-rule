/**
 * Server-generated PDF document downloads.
 *
 * The bytes come from the same published source, document specification, and
 * renderer as the CLI export and the email attachment. The browser saves the
 * received bytes unchanged; it never renders or rewrites a PDF.
 */

import { fetchBytes } from "./api";

/** The fixed filenames the server document endpoints also publish. */
export const RUN_REPORT_PDF = "run-report.pdf";
export const RESEARCH_COMPARISON_PDF = "research-comparison.pdf";
export const SIMULATION_REVIEW_PDF = "simulation-review.pdf";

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

async function downloadPdf(path: string, filename: string): Promise<void> {
  const bytes = await fetchBytes(path);
  if (!hasPdfMagic(bytes)) {
    throw new Error("the server did not return a PDF document");
  }
  saveBytes(bytes, filename);
}

/** Download the server-generated run report PDF. */
export async function downloadRunReportPdf(runId: string): Promise<void> {
  await downloadPdf(runReportPdfPath(runId), RUN_REPORT_PDF);
}

/** Download the server-generated research comparison PDF. */
export async function downloadResearchComparisonPdf(
  improvementId: string,
  baselineId?: string | null,
): Promise<void> {
  await downloadPdf(
    researchComparisonPdfPath(improvementId, baselineId),
    RESEARCH_COMPARISON_PDF,
  );
}

/** Download the server-generated simulation review PDF. */
export async function downloadSimulationReviewPdf(simId: string): Promise<void> {
  await downloadPdf(simulationReviewPdfPath(simId), SIMULATION_REVIEW_PDF);
}
