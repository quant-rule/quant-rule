<script lang="ts">
  import { onMount } from "svelte";
  import CommandPreview from "./CommandPreview.svelte";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import { VIEWS } from "./generated/contract";
  import { requireCommand } from "./screens";
  import { profileIdFromName } from "./profiles";
  import { create, load, profiles, validProfileId } from "./profiles.svelte";
  import { switchProfile } from "./profileScope.svelte";
  import type { ProfileSummary } from "./types";
  import { jsonValue } from "./recordView";
  import type { Formatters, Labels } from "./recordView";
  import RawJson from "./RawJson.svelte";
  import RecordTable from "./RecordTable.svelte";

  const view = $derived(profiles());
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  let profileId = $state("");
  let name = $state("");
  let creating = $state(false);
  let pending = $state<string | null>(null);
  let nameInput = $state<HTMLInputElement | null>(null);
  const createSpec = requireCommand("profile.create");

  const explicitId = $derived(profileId.trim());
  const derivedId = $derived(explicitId === "" ? profileIdFromName(name) : explicitId);
  const invalidExplicit = $derived(explicitId !== "" && !validProfileId(explicitId));
  const duplicate = $derived(
    derivedId !== "" && view.items.some((item) => item.profile_id === derivedId),
  );
  const blockedReason = $derived(
    invalidExplicit
      ? "Use lowercase letters, digits, and hyphens; start with a letter or digit; at most 64 characters."
      : name.trim() === ""
        ? "Enter a name to derive a profile id."
        : derivedId === ""
          ? "A profile name needs a letter or digit."
          : null,
  );
  const showBlocked = $derived(
    (name.trim() !== "" || explicitId !== "") && blockedReason !== null,
  );

  const labels: Labels = {
    profile_id: "Profile",
    name: "Name",
    datasets: "Datasets",
    runs: "Runs",
    simulations: "Simulations",
  };

  const formatters: Formatters = {
    profile_id: (value) =>
      value === view.active ? `${String(value)} (active)` : String(value),
  };

  onMount(() => {
    void load();
  });

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (blockedReason !== null || creating || !mutable) {
      return;
    }
    const id = derivedId;
    creating = true;
    try {
      if (await create(profileId, name.trim())) {
        profileId = "";
        name = "";
        await switchProfile(id);
      }
    } finally {
      creating = false;
    }
  }

  async function useProfile(profile: ProfileSummary): Promise<void> {
    if (profile.profile_id === view.active || pending !== null) {
      return;
    }
    pending = profile.profile_id;
    try {
      await switchProfile(profile.profile_id);
    } finally {
      pending = null;
    }
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Research profiles</h2>
    <span class="badge">{view.items.length} total</span>
    <button data-testid="profiles-refresh" onclick={() => void load()} disabled={view.loading}>Refresh</button>
    <button type="button" data-testid="profile-create-open" onclick={() => nameInput?.focus()}>New profile</button>
  </div>
  <p class="muted">
    Research profiles are organisational scopes within your account, not separate
    sign-in identities.
  </p>

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if view.loading && view.items.length === 0}
    <div class="notice">Loading profiles…</div>
  {:else if view.items.length === 0}
    <div class="notice">No profiles. Create one.</div>
  {:else}
    <div data-testid="profile-table">
      <RecordTable
        view={VIEWS.ProfileSummary}
        rows={view.items}
        labels={labels}
        formatters={formatters}
        rowKey={(row) => (row as ProfileSummary).profile_id}
      >
        {#snippet actions(row)}
          {@const profile = row as ProfileSummary}
          <button
            type="button"
            data-testid="profile-row-use"
            aria-label={`Use profile ${profile.name.trim() === "" ? profile.profile_id : profile.name}`}
            title={profile.profile_id === view.active
              ? "This profile is already active."
              : `Use ${profile.profile_id} for every later read.`}
            disabled={profile.profile_id === view.active || pending !== null}
            onclick={() => void useProfile(profile)}
          >
            {profile.profile_id === view.active ? "Active" : pending === profile.profile_id ? "Switching…" : "Use"}
          </button>
        {/snippet}
      </RecordTable>
    </div>
    <RawJson value={view.items} label="Raw profile rows" />
  {/if}

  <form class="row" data-testid="profile-create" novalidate onsubmit={(event) => void submit(event)}>
    <input
      bind:value={profileId}
      placeholder="profile-id (optional)"
      aria-label="New profile id"
      maxlength="64"
      data-field="profile_id"
      data-value={jsonValue(profileId)}
      aria-invalid={invalidExplicit}
      aria-describedby="profile-id-help"
    />
    <input
      bind:this={nameInput}
      bind:value={name}
      placeholder="Name"
      aria-label="New profile name"
      data-field="name"
      data-value={jsonValue(name)}
      aria-describedby="profile-id-help"
    />
    <button type="submit" disabled={blockedReason !== null || creating || !mutable}>
      {creating ? "Creating…" : "Create profile"}
    </button>
  </form>
  <CommandPreview
    command={createSpec}
    values={{ name: name.trim(), id: derivedId }}
  />
  {#if showBlocked}
    <p class="notice error" role="alert">{blockedReason}</p>
  {/if}
  {#if duplicate && blockedReason === null}
    <p class="muted small">Profile <span class="mono">{derivedId}</span> already exists; creating it selects the existing profile.</p>
  {/if}
  <p class="muted small" id="profile-id-help">Profile id: <span class="mono">{derivedId === "" ? "derive one from the name" : derivedId}</span>. An explicit id must match the profile pattern.</p>
</section>

<style>
  section {
    max-width: 70rem;
    gap: 0.8rem;
  }

  form {
    flex-wrap: wrap;
  }

  input {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.4rem 0.6rem;
    min-width: 12rem;
  }
</style>
