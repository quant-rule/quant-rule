import { call, errorText, setProfile } from "./api";
import { chooseProfile, profileIdFromName } from "./profiles";
import type { ProfileSummary } from "./types";

const STORAGE_KEY = "quantrule.profile";

function stored(): string | null {
  try {
    return localStorage.getItem(STORAGE_KEY);
  } catch {
    // A browser in a restricted mode has no storage; the default still works.
    return null;
  }
}

function remember(profile: string): void {
  try {
    localStorage.setItem(STORAGE_KEY, profile);
  } catch {
    // Persistence is a convenience, not a requirement.
  }
}

const saved = stored();
if (saved !== null) {
  setProfile(saved);
}

/** What the profile switcher knows. */
export interface Profiles {
  items: ProfileSummary[];
  active: string;
  loading: boolean;
  error: string | null;
}

let current = $state<Profiles>({
  items: [],
  active: saved ?? "default",
  loading: false,
  error: null,
});

/** A counter that makes an in-flight read from a previous scope stale. */
let generation = 0;

/** Read the current profiles state. */
export function profiles(): Profiles {
  return current;
}

/** Load the profile list and resolve the active id against it. */
export async function load(): Promise<void> {
  const at = generation;
  current = { ...current, loading: true, error: null };
  try {
    const items = await call<ProfileSummary[]>("/profiles");
    if (at !== generation) {
      return;
    }
    const choice = chooseProfile(items, current.active);
    setProfile(choice.active);
    remember(choice.active);
    current = {
      items,
      active: choice.active,
      loading: false,
      error: choice.unknown
        ? `profile.not_found: profile ${choice.active} is unknown`
        : null,
    };
  } catch (error) {
    if (at !== generation) {
      return;
    }
    current = { ...current, items: [], loading: false, error: errorText(error) };
  }
}

/** Drop every profile row while keeping the active id. */
export function reset(): void {
  generation += 1;
  current = { ...current, items: [], loading: false, error: null };
}

/** Select a profile for every later call. */
export async function select(profile: string): Promise<void> {
  generation += 1;
  setProfile(profile);
  remember(profile);
  current = { ...current, active: profile, error: null };
}

/** Clear every profile row and return to the default id. */
export function clear(): void {
  generation += 1;
  setProfile("default");
  try {
    localStorage.removeItem(STORAGE_KEY);
  } catch {
    // A restricted browser has no storage to clear.
  }
  current = { items: [], active: "default", loading: false, error: null };
}

/** Create a profile and select it. Returns whether the server accepted it. */
export async function create(profileId: string, name: string): Promise<boolean> {
  const id = profileId.trim() === "" ? profileIdFromName(name) : profileId.trim();
  if (id === "") {
    current = { ...current, error: "profile.invalid: a profile name needs a letter or digit" };
    return false;
  }
  try {
    await call<ProfileSummary>("/profiles", {
      method: "POST",
      body: JSON.stringify({ profile_id: id, name }),
    });
    await select(id);
    await load();
    return true;
  } catch (error) {
    current = { ...current, error: errorText(error) };
    return false;
  }
}
