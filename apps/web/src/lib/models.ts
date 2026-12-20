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

export interface ElpmGridMetadata {
  k_min: number;
  k_max: number;
  anchor: number;
  multiplier: number;
  price_scale: number;
  mass_scale: number;
  boundary_count: number;
  bin_count: number;
  grid_hash: string;
}

export interface ElpmMassField {
  name: string;
  mass_units: string | null;
}

export interface ElpmDistributionRecord {
  side_code: number;
  leverage_scenario_id: string;
  price_bin_index: number;
  pressure_mass_units: string;
}

export interface ElpmReportView {
  schema: string;
  model_version: string;
  data_version: string;
  timeframe: string;
  timeframe_secs: number;
  as_of_bar_index: number;
  as_of_timestamp: number;
  available: boolean;
  unavailable_reason_code: number | null;
  distribution_coverage_code: number | null;
  reference_close: number | null;
  window_start_bar_index: number | null;
  window_end_bar_index: number | null;
  lookback: number;
  grid: ElpmGridMetadata;
  readings: ElpmMassField[];
  out_of_range: ElpmMassField[];
  distribution: ElpmDistributionRecord[];
  distribution_schema: string;
}

/** Read one ELPM diagnostic pressure report through the shared API. */
export async function fetchElpmReport(
  dataVersion: string,
  configId: string,
  timeframe: string,
  bar: number | null = null,
): Promise<ElpmReportView> {
  const params = new URLSearchParams({
    data_version: dataVersion,
    config_id: configId,
    timeframe,
  });
  if (bar !== null) {
    params.set("bar", String(bar));
  }
  return call<ElpmReportView>(`/model/elpm/report?${params.toString()}`);
}
