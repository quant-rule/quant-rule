<script lang="ts">
  import AccountPanel from "./AccountPanel.svelte";
  import PanelGuide from "./PanelGuide.svelte";
  import ProfilesPanel from "./ProfilesPanel.svelte";
  import Tabs from "./Tabs.svelte";

  type ProfileTab = "identity" | "profiles" | "sessions" | "notifications";
  let tab = $state<ProfileTab>("identity");
  const tabs = [
    { id: "identity", label: "Identity" },
    { id: "profiles", label: "Research profiles" },
    { id: "sessions", label: "Sessions" },
    { id: "notifications", label: "Notifications" },
  ];
</script>

<section class="stack" data-testid="profile-hub">
  <div class="row">
    <div class="stack tight">
      <h2>Profile</h2>
      <p class="muted">
        One place for the signed-in user, sessions and agent tokens, result-email
        preferences, and the research profiles that scope every record. A profile is
        an organisational scope; the user and session token are the security boundary.
      </p>
    </div>
    <PanelGuide panel="profile" />
  </div>
  <Tabs {tabs} active={tab} onSelect={(id) => (tab = id as ProfileTab)} panel={`profile-${tab}`} label="Profile views" />
  <div id={`profile-${tab}`} role="tabpanel">
    {#if tab === "identity"}
      <AccountPanel section="identity" />
    {:else if tab === "profiles"}
      <ProfilesPanel />
    {:else if tab === "sessions"}
      <AccountPanel section="sessions" />
    {:else}
      <AccountPanel section="notifications" />
    {/if}
  </div>
</section>
