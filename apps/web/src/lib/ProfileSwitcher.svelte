<script lang="ts">
  /**
   * The active-profile switcher.
   *
   * The value is the stable profile id, because that is what every request
   * carries. The visible text is the human name, with the id kept beside it when
   * the two differ, so a profile is recognizable without losing the identifier
   * the gateway checks.
   */
  import { profiles } from "./profiles.svelte";
  import { switchProfile } from "./profileScope.svelte";
  import type { ProfileSummary } from "./types";

  const view = $derived(profiles());

  function label(profile: ProfileSummary): string {
    const name = profile.name.trim();
    return name === "" || name === profile.profile_id
      ? profile.profile_id
      : `${name} (${profile.profile_id})`;
  }

  async function change(event: Event): Promise<void> {
    const value = (event.currentTarget as HTMLSelectElement).value;
    await switchProfile(value);
  }
</script>

<label class="switcher">
  <span class="muted small">Profile</span>
  <select data-testid="profile-use" value={view.active} onchange={(event) => void change(event)} aria-label="Active profile">
    {#if view.items.length === 0 || !view.items.some((profile) => profile.profile_id === view.active)}
      <option value={view.active}>{view.active} (unknown)</option>
    {/if}
    {#each view.items as profile (profile.profile_id)}
      <option value={profile.profile_id}>{label(profile)}</option>
    {/each}
  </select>
  {#if view.error}
    <span class="badge error" title={view.error}>profile error</span>
  {/if}
</label>

<style>
  .switcher {
    display: flex;
    align-items: center;
    gap: 0.4rem;
  }

  select {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.35rem 0.6rem;
  }
</style>
