/** The read-only programme and charter context. */

import { call } from "./api";
import type { BaselineRecord, ImprovementRunSummary, ImprovementTier } from "./research";

export interface ProgrammePartition {
  name: string;
  from: string;
  to: string;
  use: string;
}

export interface ProgrammeCell {
  cell_id: string;
  hypothesis: string;
  family: string;
  primary: boolean;
}

export interface ProgrammeBudget {
  max_parallel_cells: number;
  iteration_cap: number;
  holdout: "closed" | "final";
}

export interface ProgrammeLinks {
  runs: ImprovementRunSummary[];
  baselines: BaselineRecord[];
  iterations_used: number;
}

export interface Programme {
  schema: string;
  programme_id: string;
  title: string;
  status: string;
  premise: string;
  economic_rationale: string;
  tier: ImprovementTier;
  frozen: string[];
  partitions: ProgrammePartition[];
  budget: ProgrammeBudget;
  cells: ProgrammeCell[];
  charter: string;
  adr: string;
  links: ProgrammeLinks;
}

/** Read the current programme for the active profile. */
export async function fetchProgramme(): Promise<Programme> {
  return call<Programme>("/programme");
}
