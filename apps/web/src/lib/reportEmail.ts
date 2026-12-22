/**
 * On-demand self-email for published documents and side-effect-free previews.
 *
 * The recipient is always the signed-in account's verified email; the client
 * never sends an address. Repeated sends for the same document identity are
 * idempotent.
 */

import { call } from "./api";

export type EmailDocumentKind = "run_report" | "research_comparison" | "simulation_review";

/** One attachment candidate the server considered for the email. */
export interface ReportEmailAttachment {
  name: string;
  kind:
    | "run_report_pdf"
    | "config_file"
    | "run_artifact"
    | "delivery_manifest"
    | "research_comparison_pdf"
    | "simulation_review_pdf";
  content_type: string;
  bytes: number;
  sha256: string;
  included: boolean;
  reason: string | null;
}

/**
 * The server's receipt for one document-email request.
 *
 * `sent` means the configured mail transport accepted the message for
 * delivery; it is not proof of delivery or read.
 */
export interface ReportEmailReceipt {
  sent: boolean;
  recipient: string;
  email_id: string | null;
  sent_at: string | null;
  reason: string | null;
  message_bytes: number | null;
  attachments: ReportEmailAttachment[];
}

/** A side-effect-free server preview of the next document email. */
export interface ReportEmailPreview {
  document_kind: EmailDocumentKind;
  source_id: string;
  baseline_id: string | null;
  recipient: string;
  subject: string;
  body_text: string;
  message_bytes: number;
  attachments: ReportEmailAttachment[];
  already_sent: boolean;
}

function withBaseline(path: string, baselineId?: string | null): string {
  if (baselineId === undefined || baselineId === null || baselineId === "") return path;
  return `${path}?baseline=${encodeURIComponent(baselineId)}`;
}

/** Email the published run report and its attachments to the signed-in account. */
export async function sendReportEmail(runId: string): Promise<ReportEmailReceipt> {
  return call<ReportEmailReceipt>(`/runs/${encodeURIComponent(runId)}/email`, {
    method: "POST",
  });
}

/** Preview the run-report email without sending it. */
export async function previewReportEmail(runId: string): Promise<ReportEmailPreview> {
  return call<ReportEmailPreview>(`/runs/${encodeURIComponent(runId)}/email/preview`);
}

/** Email the research comparison PDF to the signed-in account. */
export async function sendResearchEmail(
  improvementId: string,
  baselineId?: string | null,
): Promise<ReportEmailReceipt> {
  return call<ReportEmailReceipt>(
    withBaseline(`/research/runs/${encodeURIComponent(improvementId)}/email`, baselineId),
    { method: "POST" },
  );
}

/** Preview the research comparison email without sending it. */
export async function previewResearchEmail(
  improvementId: string,
  baselineId?: string | null,
): Promise<ReportEmailPreview> {
  return call<ReportEmailPreview>(
    withBaseline(
      `/research/runs/${encodeURIComponent(improvementId)}/email/preview`,
      baselineId,
    ),
  );
}

/** Email the simulation review PDF to the signed-in account. */
export async function sendSimulationEmail(simId: string): Promise<ReportEmailReceipt> {
  return call<ReportEmailReceipt>(
    `/simulation/runs/${encodeURIComponent(simId)}/email`,
    { method: "POST" },
  );
}

/** Preview the simulation review email without sending it. */
export async function previewSimulationEmail(simId: string): Promise<ReportEmailPreview> {
  return call<ReportEmailPreview>(
    `/simulation/runs/${encodeURIComponent(simId)}/email/preview`,
  );
}
