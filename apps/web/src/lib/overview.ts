/**
 * The trader-overview transport seam.
 *
 * The overview is one server read model of existing records. The browser
 * renders the rows and counts; it never aggregates the run, research, or
 * dataset stores itself.
 */

import { call } from "./api";
import type { BaselineRecord, ImprovementState, ImprovementTier } from "./research";
import type { RunState } from "./types";

export interface OverviewRun {
  run_id: string;
  status: RunState;
  config_id: string;
  data_version: string;
  submitted_at: string;
  elapsed_ms: number | null;
  digest: string | null;
  total_return: number | null;
  max_drawdown: number | null;
  trades: number | null;
  profit_factor: number | null;
}

export interface OverviewResearch {
  improvement_id: string;
  tier: ImprovementTier;
  state: ImprovementState;
  submitted_at: string | null;
}

export interface OverviewDataset {
  data_version: string;
  name: string;
  candles: number;
  first_bar: number;
  last_bar: number;
  bytes: number;
}

export interface OverviewCounts {
  active_runs: number;
  recent_results: number;
  pending_decisions: number;
  baselines: number;
  datasets: number;
}

export interface Overview {
  counts: OverviewCounts;
  active_runs: OverviewRun[];
  recent_results: OverviewRun[];
  pending_decisions: OverviewResearch[];
  baselines: BaselineRecord[];
  latest_datasets: OverviewDataset[];
}

/** Read the trader overview for the active profile. */
export async function fetchOverview(): Promise<Overview> {
  return call<Overview>("/overview");
}
