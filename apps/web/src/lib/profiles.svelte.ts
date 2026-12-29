import { call, errorText, setProfile } from "./api";
import { chooseProfile, profileIdFromName } from "./profiles";
import type { ProfileSummary } from "./types";

const STORAGE_KEY = "quantrule.profile";

/** The profile-id shape the gateway accepts: lower-case, digits, no edge hyphen. */
const PROFILE_ID = /^[a-z0-9](?:[a-z0-9-]{0,62}[a-z0-9])?$/;

/** Whether an explicit profile id has the shape the gateway enforces. */
export function validProfileId(profileId: string): boolean {
  return PROFILE_ID.test(profileId);
}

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

const storedProfile = stored();
const saved =
  storedProfile !== null && validProfileId(storedProfile)
    ? storedProfile
    : null;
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
let pending: Promise<void> | null = null;
let pendingGeneration = -1;

/** Read the current profiles state. */
export function profiles(): Profiles {
  return current;
}

/** Load the profile list and resolve the active id against it. */
export function load(): Promise<void> {
  if (pending !== null && pendingGeneration === generation) {
    return pending;
  }
  const at = generation;
  const request = (async () => {
    current = { ...current, loading: true, error: null };
    try {
      const items = await call<ProfileSummary[]>("/profiles");
      if (at !== generation) {
        return;
      }
      const choice = chooseProfile(items, current.active);
      setProfile(choice.active);
      if (!choice.unknown) {
        remember(choice.active);
      }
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
  })();
  pending = request;
  pendingGeneration = at;
  void request.finally(() => {
    if (pending === request) {
      pending = null;
      pendingGeneration = -1;
    }
  });
  return request;
}

/** Drop every profile row while keeping the active id. */
export function reset(): void {
  generation += 1;
  current = { ...current, items: [], loading: false, error: null };
}

/** Select a profile for every later call.
 *
 * The id is remembered only after the profile list confirms it, so a typo or an
 * unknown id cannot survive a reload. */
export async function select(profile: string): Promise<void> {
  if (!validProfileId(profile)) {
    current = {
      ...current,
      error: `profile.invalid: profile ${profile} is not a valid profile id`,
    };
    return;
  }
  generation += 1;
  setProfile(profile);
  if (current.items.some((item) => item.profile_id === profile)) {
    remember(profile);
  }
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
  if (name.trim() === "") {
    current = { ...current, error: "profile.invalid: a profile name is required" };
    return false;
  }
  if (id === "") {
    current = { ...current, error: "profile.invalid: a profile name needs a letter or digit" };
    return false;
  }
  if (!validProfileId(id)) {
    current = {
      ...current,
      error:
        "profile.invalid: a profile id uses lowercase letters, digits, and hyphens, starts with a letter or digit, and is at most 64 characters",
    };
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
