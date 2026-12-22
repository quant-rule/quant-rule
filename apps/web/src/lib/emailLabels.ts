/** Presentation labels for server email attachment codes. */

export type EmailAttachmentKind =
  | "run_report_pdf"
  | "config_file"
  | "run_artifact"
  | "delivery_manifest"
  | "research_comparison_pdf"
  | "simulation_review_pdf";

export const EMAIL_ATTACHMENT_KIND_LABELS: Readonly<Record<EmailAttachmentKind, string>> = {
  run_report_pdf: "Run report PDF (required)",
  config_file: "Configuration",
  run_artifact: "Run artifact",
  delivery_manifest: "Delivery manifest",
  research_comparison_pdf: "Research comparison PDF (required)",
  simulation_review_pdf: "Simulation review PDF (required)",
};

export const EMAIL_OMISSION_REASON_LABELS: Readonly<Record<string, string>> = {
  message_cap: "Message size cap",
  unavailable: "Unavailable at send time",
  hash_mismatch: "Hash mismatch",
};

export function attachmentKindLabel(kind: string): string {
  return EMAIL_ATTACHMENT_KIND_LABELS[kind as EmailAttachmentKind] ?? kind;
}

export function omissionReasonLabel(reason: string | null): string {
  if (reason === null || reason.length === 0) return "—";
  return EMAIL_OMISSION_REASON_LABELS[reason] ?? reason;
}

export function exactBytes(bytes: number): string {
  return `${bytes.toLocaleString("en-US")} bytes`;
}
