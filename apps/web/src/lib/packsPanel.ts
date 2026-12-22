/**
 * Shared presentation data and download helpers for the Packs and Signals tabs.
 *
 * The tab controllers own the flows; this module keeps the labels, formatters,
 * and safe download naming in one place.
 */

import { bytes, shortId, submitted } from "./runs";
import type { Formatters, Labels } from "./recordView";
import type { PackRecord } from "./packs";

/** One pack record with the server-owned action list attached. */
export type PackRecordRow = PackRecord & { allowed_actions?: readonly string[] };
/** The lifecycle actions that need a confirmation dialog. */
export type LifecycleAction = "freeze" | "retire";
/** The two research-artifact tabs. */
export type Tab = "packs" | "signals";

/** Labels for the pack summary table. */
export const PACK_LABELS: Labels = {
  pack_id: "Pack",
  kind: "Kind",
  state: "State",
  name: "Name",
  version: "Version",
  owner: "Owner",
  bytes: "Bytes",
  created_at: "Created (UTC)",
  validated_at: "Validated (UTC)",
  frozen_at: "Frozen (UTC)",
  retired_at: "Retired (UTC)",
  allowed_actions: "Allowed actions",
};

/** Formatters for the pack summary table. */
export const PACK_FORMATTERS: Formatters = {
  pack_id: (value) => shortId(String(value)),
  bytes: (value) => bytes(Number(value)),
  created_at: (value) => submitted(String(value)),
  validated_at: (value) =>
    value === null || value === undefined ? "none" : submitted(String(value)),
  frozen_at: (value) =>
    value === null || value === undefined ? "none" : submitted(String(value)),
  retired_at: (value) =>
    value === null || value === undefined ? "none" : submitted(String(value)),
};

/** Labels for the pack detail view. */
export const PACK_DETAIL_LABELS: Labels = {
  summary: "Summary",
  "summary.pack_id": "Pack id",
  "summary.kind": "Kind",
  "summary.state": "State",
  "summary.name": "Name",
  "summary.version": "Version",
  "summary.owner": "Owner",
  "summary.bytes": "Bytes",
  "summary.created_at": "Created (UTC)",
  "summary.validated_at": "Validated (UTC)",
  "summary.frozen_at": "Frozen (UTC)",
  "summary.retired_at": "Retired (UTC)",
  "summary.allowed_actions": "Allowed actions",
  object_key: "Object key",
  sha256: "SHA-256",
  validations: "Validations",
  validator: "Validator",
  valid: "Valid",
  message: "Message",
  created_at: "Created (UTC)",
  events: "Lifecycle events",
  from: "From",
  to: "To",
  action: "Action",
  reason: "Reason",
  allowed_actions: "Allowed actions",
};

/** Formatters for the pack detail view. */
export const PACK_DETAIL_FORMATTERS: Formatters = {
  "summary.pack_id": (value) => String(value),
  "summary.bytes": (value) => bytes(Number(value)),
  "summary.created_at": (value) => submitted(String(value)),
  "summary.validated_at": (value) =>
    value === null || value === undefined ? "none" : submitted(String(value)),
  "summary.frozen_at": (value) =>
    value === null || value === undefined ? "none" : submitted(String(value)),
  "summary.retired_at": (value) =>
    value === null || value === undefined ? "none" : submitted(String(value)),
  valid: (value) => (value === true ? "yes" : "no"),
  message: (value) => (value === null || value === undefined ? "none" : String(value)),
  reason: (value) => (value === null || value === undefined ? "none" : String(value)),
  from: (value) => (value === null || value === undefined ? "—" : String(value)),
  created_at: (value) => submitted(String(value)),
};

/** Labels for the signal summary table. */
export const SIGNAL_LABELS: Labels = {
  artifact_id: "Signal",
  kind: "Kind",
  bytes: "Bytes",
  created_at: "Created (UTC)",
};

/** Formatters for the signal summary table. */
export const SIGNAL_FORMATTERS: Formatters = {
  artifact_id: (value) => shortId(String(value)),
  bytes: (value) => bytes(Number(value)),
  created_at: (value) => submitted(String(value)),
};

/** Labels for the signal detail view. */
export const SIGNAL_DETAIL_LABELS: Labels = {
  summary: "Summary",
  "summary.artifact_id": "Signal id",
  "summary.kind": "Kind",
  "summary.bytes": "Bytes",
  "summary.created_at": "Created (UTC)",
  object_key: "Object key",
  sha256: "SHA-256",
};

/** Formatters for the signal detail view. */
export const SIGNAL_DETAIL_FORMATTERS: Formatters = {
  "summary.artifact_id": (value) => String(value),
  "summary.bytes": (value) => bytes(Number(value)),
  "summary.created_at": (value) => submitted(String(value)),
};

/** Make one id safe as a file stem across supported browsers. */
export function safeFileStem(value: string): string {
  const cleaned = value
    .replace(/[<>:"/\\|?*\u0000-\u001f]/g, "-")
    .replace(/[. ]+$/g, "")
    .trim()
    .slice(0, 80);
  const base = cleaned === "" ? "artifact" : cleaned;
  return /^(con|prn|aux|nul|com[1-9]|lpt[1-9])$/i.test(base) ? `_${base}` : base;
}

/** Build the stable download stem for one pack or signal id. */
export function downloadStem(prefix: string, id: string): string {
  const hex = id.replace(/^sha256:/i, "");
  const token = /^[0-9a-f]+$/i.test(hex) ? hex.slice(0, 16) : id;
  return `${prefix}-${safeFileStem(token)}`;
}
