<script lang="ts">
  import AccountPanel from "./AccountPanel.svelte";
  import ProfilesPanel from "./ProfilesPanel.svelte";
  import Tabs from "./Tabs.svelte";

  type ProfileTab = "account" | "profiles";
  let tab = $state<ProfileTab>("account");
  const tabs = [
    { id: "account", label: "Account and sessions" },
    { id: "profiles", label: "Research profiles" },
  ];
</script>

<section class="stack" data-testid="profile-hub">
  <div class="stack tight">
    <h2>Profile</h2>
    <p class="muted">
      One place for the signed-in user, sessions and agent tokens, result-email
      preferences, and the research profiles that scope every record. A profile is
      an organisational scope; the user and session token are the security boundary.
    </p>
  </div>
  <Tabs {tabs} active={tab} onSelect={(id) => (tab = id as ProfileTab)} panel={`profile-${tab}`} label="Profile views" />
  <div id={`profile-${tab}`} role="tabpanel">
    {#if tab === "account"}
      <AccountPanel />
    {:else}
      <ProfilesPanel />
    {/if}
  </div>
</section>
