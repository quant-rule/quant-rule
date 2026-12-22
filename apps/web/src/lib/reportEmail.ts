/**
 * The on-demand report email.
 *
 * The recipient is the signed-in account's verified email; the client never
 * sends an address. A repeated request for the same run is idempotent.
 */

import { call } from "./api";

/** One attachment candidate the server considered for the email. */
export interface ReportEmailAttachment {
  name: string;
  kind: "run_report_pdf" | "config_file" | "run_artifact" | "delivery_manifest";
  content_type: string;
  bytes: number;
  sha256: string;
  included: boolean;
  reason: string | null;
}

/**
 * The server's receipt for one report-email request.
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

/** Email the published report and its attachments to the signed-in account. */
export async function sendReportEmail(runId: string): Promise<ReportEmailReceipt> {
  return call<ReportEmailReceipt>(`/runs/${encodeURIComponent(runId)}/email`, {
    method: "POST",
  });
}
