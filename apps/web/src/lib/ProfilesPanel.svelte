<script lang="ts">
  import { onMount } from "svelte";
  import { VIEWS } from "./generated/contract";
  import { profileIdFromName } from "./profiles";
  import { create, load, profiles } from "./profiles.svelte";
  import { switchProfile } from "./profileScope.svelte";
  import type { ProfileSummary } from "./types";
  import { jsonValue } from "./recordView";
  import type { Formatters, Labels } from "./recordView";
  import RawJson from "./RawJson.svelte";
  import RecordTable from "./RecordTable.svelte";

  const view = $derived(profiles());
  let profileId = $state("");
  let name = $state("");
  const derivedId = $derived(profileId.trim() === "" ? profileIdFromName(name) : profileId.trim());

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
    if (name.trim() === "") {
      return;
    }
    const id = derivedId;
    if (id === "") {
      return;
    }
    if (await create(profileId, name.trim())) {
      profileId = "";
      name = "";
      await switchProfile(id);
    }
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Profiles</h2>
    <span class="badge">{view.items.length} total</span>
    <button data-testid="profiles-refresh" onclick={() => void load()} disabled={view.loading}>Refresh</button>
  </div>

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
      />
    </div>
    <RawJson value={view.items} label="Raw profile rows" />
  {/if}

  <form class="row" data-testid="profile-create" onsubmit={(event) => void submit(event)}>
    <input
      bind:value={profileId}
      placeholder="profile-id (optional)"
      aria-label="New profile id"
      pattern="[a-z0-9][a-z0-9-]*"
      data-field="profile_id"
      data-value={jsonValue(profileId)}
    />
    <input
      bind:value={name}
      placeholder="Name"
      aria-label="New profile name"
      data-field="name"
      data-value={jsonValue(name)}
    />
    <button type="submit" disabled={name.trim() === "" || derivedId === ""}>
      Create profile
    </button>
  </form>
  <p class="muted small">Profile id: <span class="mono">{derivedId === "" ? "derive one from the name" : derivedId}</span>. An explicit id must match the profile pattern.</p>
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
    border-radius: 8px;
    padding: 0.4rem 0.6rem;
    min-width: 12rem;
  }
</style>
