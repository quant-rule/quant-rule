import type { ProfileSummary } from "./types";

/** The active profile and whether the server listed it. */
export interface ProfileChoice {
  active: string;
  unknown: boolean;
}

/**
 * Resolve the profile a client should use.
 *
 * A stored profile is kept even when the server no longer lists it, so the
 * server's `profile.not_found` reaches the screen instead of being hidden by a
 * silent fallback. With no stored profile, `default` is preferred; a server
 * without it uses the first listed profile.
 */
export function chooseProfile(
  items: ProfileSummary[],
  preferred: string | null,
): ProfileChoice {
  if (preferred !== null) {
    return {
      active: preferred,
      unknown: !items.some((item) => item.profile_id === preferred),
    };
  }
  const active = items.some((item) => item.profile_id === "default")
    ? "default"
    : (items[0]?.profile_id ?? "default");
  return { active, unknown: false };
}

/**
 * Derive the shell's profile id from a display name.
 *
 * The algorithm is deliberately identical to the shell: ASCII alphanumerics
 * lower-case, every other run becomes one hyphen, and the result is capped at
 * 64 characters. The browser must not invent a different id for the same name.
 */
export function profileIdFromName(name: string): string {
  let slug = "";
  let pending = false;
  for (const character of name) {
    if (/[A-Za-z0-9]/.test(character)) {
      if (pending && slug !== "") {
        slug += "-";
      }
      pending = false;
      slug += character.toLowerCase();
    } else {
      pending = true;
    }
  }
  if (slug.length > 64) {
    slug = slug.slice(0, 64).replace(/-+$/, "");
  }
  return slug;
}
