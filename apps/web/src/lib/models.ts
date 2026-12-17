/** Model roster, claim grades, baselines, and strategy model selection reads. */

import { call } from "./api";
import type { BaselineRecord } from "./research";

export interface ModelClaimGrade {
  claim_id: string;
  subject: string;
  kind: string;
  claim_type: string;
  metric: string | null;
  trust_grade: string | null;
  acceptance_status: string;
  predictive_status: string;
  eligible: boolean;
  model_version: string;
  owner_model: string;
  timeframes: string[];
}

export interface ModelRoster {
  line: string;
  area: string;
  executable: boolean;
  indicators: string[];
  owned_events: string[];
  computation_inputs: string[];
  claims: ModelClaimGrade[];
  eligible_claims: number;
  total_claims: number;
}

export interface ModelPortfolioView {
  schema: string;
  registry_version: string;
  models: ModelRoster[];
  baselines: BaselineRecord[];
}

export interface SelectedModel {
  model_id: string;
  owner_model: string | null;
  baseline_ref: string;
  executable: boolean;
  claim_ids: string[];
  claims: ModelClaimGrade[];
  eligible_claims: number;
  total_claims: number;
}

export interface ModelSelectionView {
  schema: string;
  config_id: string;
  strategy_id: string | null;
  selection_digest: string;
  selected_models: SelectedModel[];
}

/** Read the model portfolio roster for the active profile. */
export async function fetchModels(): Promise<ModelPortfolioView> {
  return call<ModelPortfolioView>("/models");
}

/** Read one configuration's declared model selection. */
export async function fetchModelSelection(configId: string): Promise<ModelSelectionView> {
  return call<ModelSelectionView>(`/models/selection/${encodeURIComponent(configId)}`);
}
