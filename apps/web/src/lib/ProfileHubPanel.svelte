<script lang="ts">
  import AccountPanel from "./AccountPanel.svelte";
  import PanelGuide from "./PanelGuide.svelte";
  import ProfilesPanel from "./ProfilesPanel.svelte";
  import Tabs from "./Tabs.svelte";
  import { navigate, route } from "./router.svelte";

  type ProfileTab =
    | "account"
    | "sessions"
    | "tokens"
    | "notifications"
    | "profiles";

  const TABS: { id: ProfileTab; label: string }[] = [
    { id: "account", label: "Account" },
    { id: "sessions", label: "Sessions" },
    { id: "tokens", label: "Agent access" },
    { id: "notifications", label: "Notifications" },
    { id: "profiles", label: "Research profiles" },
  ];

  const ALIASES: Record<string, ProfileTab> = {
    account: "account",
    identity: "account",
    sessions: "sessions",
    tokens: "tokens",
    "agent-access": "tokens",
    notifications: "notifications",
    profiles: "profiles",
  };

  function tabFromRoute(): ProfileTab {
    const requested = route().query.get("tab");
    return requested === null ? "account" : (ALIASES[requested] ?? "account");
  }

  let tab = $state<ProfileTab>(tabFromRoute());

  $effect(() => {
    tab = tabFromRoute();
  });

  function selectTab(next: ProfileTab): void {
    if (next === tab) return;
    tab = next;
    const query = new URLSearchParams(route().query);
    if (next === "account") query.delete("tab");
    else query.set("tab", next);
    navigate("profile", undefined, query);
  }
</script>

<section class="stack" data-testid="profile-hub">
  <div class="row">
    <div class="stack tight">
      <h2>Account</h2>
      <p class="muted">
        Manage your identity, sessions, agent access, notifications, and research
        profiles. A profile is an organisational scope within your account, not
        a separate sign-in identity.
      </p>
    </div>
    <PanelGuide panel="profile" />
  </div>
  <Tabs
    tabs={TABS}
    active={tab}
    onSelect={(id) => selectTab(id as ProfileTab)}
    panelPrefix="profile"
    label="Account views"
  />
  <div id={`profile-${tab}`} role="tabpanel" aria-labelledby={`tab-${tab}`}>
    {#if tab === "account"}
      <AccountPanel section="identity" />
    {:else if tab === "sessions"}
      <AccountPanel section="sessions" />
    {:else if tab === "tokens"}
      <AccountPanel section="tokens" />
    {:else if tab === "notifications"}
      <AccountPanel section="notifications" />
    {:else}
      <ProfilesPanel />
    {/if}
  </div>
</section>
