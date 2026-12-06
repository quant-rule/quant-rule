/**
 * The profile-scoped client boundary.
 *
 * Every row the browser shows belongs to one profile: datasets, configs, runs,
 * simulation runs, diagnostic stage runs, improvement runs, baselines,
 * invalidations, packs, and signal artifacts. Selecting another profile or losing
 * the gateway clears every scoped store before any new read starts, so a slow or
 * failed request cannot leave the previous profile's rows on screen. The stores
 * keep their own generation counter; this module is only the one place that
 * decides when a scope ends.
 *
 * Panel-local selections (an open run, an open simulation, an inspection
 * result) are cleared by the panel that owns them when `scopeRevision`
 * changes; the revision also changes when the gateway is lost, so a panel
 * clears even though the active profile id did not move.
 */

import { load as loadConfigs, reset as resetConfigs } from "./configs.svelte";
import { load as loadDatasets, reset as resetDatasets } from "./datasets.svelte";
import { load as loadPacks, reset as resetPacks } from "./packs.svelte";
import { load as loadProfiles, reset as resetProfiles, select } from "./profiles.svelte";
import { load as loadResearch, reset as resetResearch } from "./research.svelte";
import { load as loadRuns, reset as resetRuns } from "./runs.svelte";
import { load as loadSignals, reset as resetSignals } from "./signals.svelte";
import { load as loadSimulations, reset as resetSimulations } from "./simulation.svelte";
import { load as loadStages, reset as resetStages } from "./stages.svelte";

/** A counter that changes whenever the active profile scope ends. */
let revision = $state(0);

/** The current scope revision; panel-local state compares against it. */
export function scopeRevision(): number {
  return revision;
}

/** Drop every profile-scoped row. */
export function clearProfileScope(): void {
  revision += 1;
  resetDatasets();
  resetConfigs();
  resetRuns();
  resetResearch();
  resetSimulations();
  resetStages();
  resetPacks();
  resetSignals();
  resetProfiles();
}

/** Read every profile-scoped resource for the active profile. */
export async function loadProfileScope(): Promise<void> {
  await Promise.all([
    loadDatasets(),
    loadConfigs(),
    loadRuns(),
    loadResearch(),
    loadSimulations(),
    loadStages(),
    loadPacks(),
    loadSignals(),
    loadProfiles(),
  ]);
}

/** Select a profile, drop the previous profile's rows, then read the new ones. */
export async function switchProfile(profile: string): Promise<void> {
  await select(profile);
  clearProfileScope();
  await loadProfileScope();
}
