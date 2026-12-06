/**
 * The on-demand report email.
 *
 * The recipient is the signed-in account's verified email; the client never
 * sends an address. A repeated request for the same run is idempotent.
 */

import { call } from "./api";

/** The server's receipt for one report-email request. */
export interface ReportEmailReceipt {
  sent: boolean;
  recipient: string;
  email_id: string | null;
  sent_at: string | null;
  reason: string | null;
}

/** Email the published report and its attachments to the signed-in account. */
export async function sendReportEmail(runId: string): Promise<ReportEmailReceipt> {
  return call<ReportEmailReceipt>(`/runs/${encodeURIComponent(runId)}/email`, {
    method: "POST",
  });
}
