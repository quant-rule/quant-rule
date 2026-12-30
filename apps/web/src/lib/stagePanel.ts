/**
 * Shared presentation data for the Model, Strategy, and Portfolio stage tabs.
 *
 * The three tabs reuse one table/detail presentation and one set of test ids;
 * only the submit form and evidence views differ per stage.
 */

import { submitted } from "./runs";
import { stageShortId } from "./stage";
import type { Formatters, Labels } from "./recordView";
import type { StageRunDetail, StageRunSummary } from "./types";

/** One stage row with the server-owned action list attached. */
export type StageRow = StageRunSummary & { allowed_actions?: readonly string[] };
/** One stage detail with the server-owned action list attached. */
export type StageDetailRow = StageRunDetail & { allowed_actions?: readonly string[] };

/** The test-id prefix shared by one stage tab. */
export type StagePanelPrefix = "stage" | "strategy" | "portfolio";

/** The stable test ids shared by the stage tabs. */
export interface StagePanelTestIds {
  readonly table: string;
  readonly detail: string;
  readonly cancel: string;
  readonly delete: string;
  readonly fetch: string;
  readonly fetchAll: string;
  readonly cancelConfirm: string;
  readonly deleteConfirm: string;
}

/** Test ids for every stage tab, preserving the existing selectors. */
export const STAGE_PANEL_TEST_IDS: Readonly<
  Record<StagePanelPrefix, StagePanelTestIds>
> = {
  stage: {
    table: "stage-table",
    detail: "stage-detail",
    cancel: "stage-cancel",
    delete: "stage-delete",
    fetch: "stage-fetch",
    fetchAll: "stage-fetch-all",
    cancelConfirm: "stage-cancel-confirm",
    deleteConfirm: "stage-delete-confirm",
  },
  strategy: {
    table: "strategy-table",
    detail: "strategy-detail",
    cancel: "strategy-cancel",
    delete: "strategy-delete",
    fetch: "strategy-fetch",
    fetchAll: "strategy-fetch-all",
    cancelConfirm: "strategy-cancel-confirm",
    deleteConfirm: "strategy-delete-confirm",
  },
  portfolio: {
    table: "portfolio-table",
    detail: "portfolio-detail",
    cancel: "portfolio-cancel",
    delete: "portfolio-delete",
    fetch: "portfolio-fetch",
    fetchAll: "portfolio-fetch-all",
    cancelConfirm: "portfolio-cancel-confirm",
    deleteConfirm: "portfolio-delete-confirm",
  },
};

/** Labels shared by every stage summary table. */
export const STAGE_TABLE_LABELS: Labels = {
  stage_run_id: "Stage",
  kind: "Kind",
  state: "State",
  config_id: "Config",
  submitted_at: "Submitted (UTC)",
  artifact_id: "Artifact",
  cited: "Cited",
  evidence: "Evidence",
  allowed_actions: "Allowed actions",
};

/** Formatters shared by every stage summary table. */
export const STAGE_TABLE_FORMATTERS: Formatters = {
  stage_run_id: (value) => stageShortId(String(value)),
  submitted_at: (value) => submitted(String(value)),
  artifact_id: (value) =>
    value === null || value === undefined ? "none" : stageShortId(String(value)),
};

/** Labels shared by every stage detail view. */
export const STAGE_DETAIL_LABELS: Labels = {
  stage_run_id: "Stage",
  kind: "Kind",
  state: "State",
  owner: "Owner",
  config_id: "Config",
  input: "Input",
  "input.kind": "Input kind",
  "input.data_version": "Data version",
  "input.model_artifact_id": "Model artifact",
  "input.selection_digest": "Selection digest",
  "input.model_artifact_ids": "Model artifact ids",
  "input.decisions_artifact_id": "Decisions artifact",
  provenance: "Provenance",
  "provenance.data_version": "Data version",
  "provenance.config_hash": "Config hash",
  "provenance.model_version": "Model version",
  "provenance.image_digest": "Image digest",
  artifact: "Artifact",
  "artifact.artifact_id": "Artifact id",
  "artifact.files": "Files",
  submitted_at: "Submitted (UTC)",
  error: "Error",
  attempts: "Attempts",
  cited: "Cited",
  evidence: "Evidence",
  allowed_actions: "Allowed actions",
};

/** Formatters shared by every stage detail view. */
export const STAGE_DETAIL_FORMATTERS: Formatters = {
  submitted_at: (value) => submitted(String(value)),
  error: (value) => (value === null || value === undefined ? "none" : String(value)),
};
