<script lang="ts">
  import { onMount } from "svelte";
  import ColorLegend from "./lib/ColorLegend.svelte";
  import CommandPalette from "./lib/CommandPalette.svelte";
  import ConfigsPanel from "./lib/ConfigsPanel.svelte";
  import ConnectionBadge from "./lib/ConnectionBadge.svelte";
  import ConnectionPanel from "./lib/ConnectionPanel.svelte";
  import DashboardPanel from "./lib/DashboardPanel.svelte";
  import GuideDrawer from "./lib/GuideDrawer.svelte";
  import { closeGuide, guide, openGuide } from "./lib/guide.svelte";
  import DatasetsPanel from "./lib/DatasetsPanel.svelte";
  import LoginPanel from "./lib/LoginPanel.svelte";
  import HelpPanel from "./lib/HelpPanel.svelte";
  import HistoryPanel from "./lib/HistoryPanel.svelte";
  import InspectPanel from "./lib/InspectPanel.svelte";
  import OperationsPanel from "./lib/OperationsPanel.svelte";
  import OverviewPanel from "./lib/OverviewPanel.svelte";
  import PacksPanel from "./lib/PacksPanel.svelte";
  import ProgrammePanel from "./lib/ProgrammePanel.svelte";
  import ResearchPanel from "./lib/ResearchPanel.svelte";
  import RunsPanel from "./lib/RunsPanel.svelte";
  import ProfileHubPanel from "./lib/ProfileHubPanel.svelte";
  import ProfileSwitcher from "./lib/ProfileSwitcher.svelte";
  import SimulationRunsPanel from "./lib/SimulationRunsPanel.svelte";
  import Toasts from "./lib/Toasts.svelte";
  import WorkbenchPanel from "./lib/WorkbenchPanel.svelte";
  import { GROUPS, SECTIONS } from "./lib/capabilities";
  import { auth, clear as clearAuth, loadSession, loadStatus, logout } from "./lib/auth.svelte";
  import { onUnauthorized, setToken } from "./lib/api";
  import { clearProfileScope } from "./lib/profileScope.svelte";
  import { connection, initialise } from "./lib/connection.svelte";
  import { fetchOverview, type OverviewCounts } from "./lib/overview";
  import { guideFor } from "./lib/docs";
  import { load as loadProfiles, profiles, select as selectProfile } from "./lib/profiles.svelte";
  import { rememberToken } from "./lib/token";
  import { navigate, route } from "./lib/router.svelte";
  import { transport } from "./lib/transport";

  const grouped = GROUPS.map((group) => ({
    group,
    items: SECTIONS.filter((item) => item.group === group),
  }));

  const section = $derived(route().section);
  const activeSection = $derived(SECTIONS.find((item) => item.id === section));
  const recordId = $derived(route().id);
  const recordTab = $derived(route().query.get("tab"));
  const authView = $derived(auth());
  let openId = $state("");
  let paletteOpen = $state(false);
  let legendOpen = $state(false);
  let accountMenu = $state(false);
  let counts = $state<OverviewCounts | null>(null);
  let loadedProfile = $state("");
  let authReady = $state(false);
  let theme = $state<"ink" | "paper">("ink");
  let openGroups = $state<Record<string, boolean>>({
    Home: true,
    Data: true,
    Design: true,
    Backtest: true,
    Results: true,
    Research: true,
    System: true,
  });
  const activeProfile = $derived(
    profiles().items.find((item) => item.profile_id === profiles().active),
  );
  const link = $derived(connection());
  const accounts = $derived(auth().status?.mode === "accounts");
  const unhealthy = $derived(
    (link.health !== null && link.health.state !== "healthy") ||
      ["degraded", "unreachable", "mismatch", "contract_mismatch", "unauthorized"].includes(
        link.state,
      ),
  );
  const userLabel = $derived(
    authView.session?.user.email ?? "single-user deployment",
  );
  const profileLabel = $derived(
    activeProfile === undefined
      ? profiles().active
      : activeProfile.name.trim() === ""
        ? activeProfile.profile_id
        : activeProfile.name,
  );
  function toggleGroup(group: string): void {
    openGroups = { ...openGroups, [group]: !openGroups[group] };
    saveGroups();
  }

  /** The generated group badge: running work, pending decisions, or health. */
  function groupBadge(group: string): string | null {
    if (group === "Backtest" && (counts?.active_runs ?? 0) > 0) {
      return String(counts?.active_runs);
    }
    if (group === "Research" && (counts?.pending_decisions ?? 0) > 0) {
      return String(counts?.pending_decisions);
    }
    if (group === "System" && unhealthy) return "!";
    return null;
  }

  async function loadCounts(): Promise<void> {
    try {
      counts = (await fetchOverview()).counts;
    } catch {
      // A badge is decoration; the screen keeps its own error state.
      counts = null;
    }
  }

  /** The guide for the active screen or record tab. */
  function guidePanel(): string {
    return guideFor(section, route().query.get("tab"));
  }

  function saveGroups(): void {
    try {
      localStorage.setItem("quantrule.nav.groups", JSON.stringify(openGroups));
    } catch {
      // A private or full store keeps the groups for this session only.
    }
  }

  async function signOut(): Promise<void> {
    await logout();
    clearAuth();
    clearProfileScope();
    accountMenu = false;
  }
  $effect(() => {
    if (activeSection !== undefined && !openGroups[activeSection.group]) {
      openGroups = { ...openGroups, [activeSection.group]: true };
    }
  });
  $effect(() => {
    document.documentElement.dataset.theme = theme === "paper" ? "light" : "ink";
  });
  $effect(() => {
    const active = profiles().active;
    if (active !== "" && active !== loadedProfile) {
      loadedProfile = active;
      void loadCounts();
    }
  });
  const fixture = __FIXTURE_HOST__
    ? new URLSearchParams(window.location.search).get("fixture")
    : null;

  async function signedIn(): Promise<void> {
    const session = auth().session;
    if (session !== null) {
      await selectProfile(session.default_profile);
    }
    await initialise();
    await loadProfiles();
    await loadCounts();
    authReady = true;
  }

  function shortcut(event: KeyboardEvent): void {
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
      event.preventDefault();
      paletteOpen = !paletteOpen;
      return;
    }
    const target = event.target;
    const typing =
      target instanceof HTMLElement &&
      (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.tagName === "SELECT");
    if (event.key === "?" && !typing && !event.metaKey && !event.ctrlKey) {
      event.preventDefault();
      if (guide.open) closeGuide();
      else openGuide(guidePanel());
    }
  }

  function toggleTheme(): void {
    theme = theme === "ink" ? "paper" : "ink";
    try {
      localStorage.setItem("quantrule.theme", theme);
    } catch {
      // A private or full store keeps the theme for this session only.
    }
  }

  onMount(() => {
    try {
      const stored = localStorage.getItem("quantrule.theme");
      if (stored === "paper") theme = "paper";
      const groups = localStorage.getItem("quantrule.nav.groups");
      if (groups !== null) {
        const parsed = JSON.parse(groups) as Record<string, boolean>;
        openGroups = { ...openGroups, ...parsed };
      }
    } catch {
      // Keep the default Ink theme and the default open groups.
    }
    if (fixture === "simulation-chart") {
      return;
    }
    onUnauthorized(() => {
      clearAuth();
      clearProfileScope();
    });
    void (async () => {
      const status = await loadStatus();
      if (status?.mode === "accounts") {
        // An account session is an HttpOnly cookie. A token left in storage by
        // an older deployment would take precedence and fail the bearer check.
        rememberToken(null);
        setToken(null);
        if (await loadSession()) {
          await signedIn();
        } else {
          authReady = true;
        }
        return;
      }
      await initialise();
      await loadProfiles();
      authReady = true;
    })();
  });
</script>

<svelte:window onkeydown={shortcut} />

{#if fixture === "simulation-chart"}
  {#await import("./lib/SimulationChartHarness.svelte") then harness}
    <harness.default />
  {/await}
{:else if !authReady}
  <main class="boot" data-testid="auth-status" data-field="mode" data-value="loading">
    <div class="notice">Connecting to the gateway…</div>
  </main>
{:else if authView.status?.mode === "accounts" && authView.session === null}
  <LoginPanel onSignedIn={() => void signedIn()} />
{:else}
<div class="app">
  <aside class="sidebar">
    <div class="brand">
      <div class="mark">Q</div>
      <div>
        <strong>Quant Rule</strong>
        <div class="muted small">Trading edge research</div>
      </div>
    </div>

    <div class="user-menu">
      <div class="user-chip">
        <button
          class="user-main"
          type="button"
          data-testid="user-chip"
          onclick={() => navigate("profile")}
          title="Open the account and profile hub"
        >
          <span class="avatar">{(userLabel[0] ?? "Q").toUpperCase()}</span>
          <span class="user-copy">
            <strong>{userLabel}</strong>
            <small>{profileLabel} · {accounts ? "account" : "single-user"}</small>
          </span>
        </button>
        <button
          class="caret-button"
          type="button"
          data-testid="user-menu-open"
          aria-expanded={accountMenu}
          aria-haspopup="menu"
          onclick={() => (accountMenu = !accountMenu)}
          title="Account menu"
        >
          <span aria-hidden="true">{accountMenu ? "−" : "+"}</span>
        </button>
      </div>
      {#if accountMenu}
        <div class="user-dropdown" role="menu" data-testid="user-menu">
          <button type="button" role="menuitem" onclick={() => { accountMenu = false; navigate("profile"); }}>Profile hub</button>
          <button type="button" role="menuitem" onclick={() => { accountMenu = false; navigate("profile", undefined, new URLSearchParams({ tab: "identity" })); }}>Identity</button>
          <button type="button" role="menuitem" onclick={() => { accountMenu = false; navigate("profile", undefined, new URLSearchParams({ tab: "sessions" })); }}>Sessions</button>
          <button type="button" role="menuitem" onclick={() => { accountMenu = false; legendOpen = true; }}>Colour legend</button>
          {#if accounts}
            <button type="button" role="menuitem" data-testid="user-signout" onclick={() => void signOut()}>Sign out</button>
          {/if}
        </div>
      {/if}
    </div>

    <div class="global-block">
      <ProfileSwitcher />
      <div class="global-actions">
        <button type="button" class="ghost" onclick={() => navigate("help")}>Docs</button>
        <button type="button" class="ghost" onclick={() => navigate("profile")}>Profile</button>
      </div>
    </div>

    <nav aria-label="Sections" data-testid="nav-rail">
      {#each grouped as group (group.group)}
        <button
          class="group-toggle"
          type="button"
          aria-expanded={openGroups[group.group] ?? false}
          aria-label={`Toggle ${group.group} group`}
          data-testid={`nav-group-${group.group.toLowerCase()}`}
          onclick={() => toggleGroup(group.group)}
        >
          <span class="nav-label">
            <span>{group.group}</span>
            {#if groupBadge(group.group)}
              <span class="nav-badge" data-testid={`nav-group-badge-${group.group.toLowerCase()}`}>{groupBadge(group.group)}</span>
            {/if}
          </span>
          <span class="glyph">{openGroups[group.group] ? "−" : "+"}</span>
        </button>
        {#if openGroups[group.group]}
          <div class="group-items">
            {#each group.items as item (item.id)}
              <button
                class:active={section === item.id}
                aria-current={section === item.id ? "page" : undefined}
                onclick={() => navigate(item.id)}
              >
                <span>{item.label}</span>
                <small>{item.hint}</small>
              </button>
            {/each}
          </div>
        {/if}
      {/each}
    </nav>

    <div class="foot">
      {#if section !== "connection"}
        <button type="button" class="rail-status" data-testid="rail-status" onclick={() => navigate("connection")} title={link.error ?? "Gateway connection"}>
          <ConnectionBadge state={link.state} testId="rail-gateway" value="label" />
          <small class="muted">{link.error ?? "Gateway reachable; contract checked on connect."}</small>
        </button>
      {/if}
      <div class="row tight">
        <button type="button" class="ghost" data-testid="color-legend-open" onclick={() => (legendOpen = true)}>Colour legend</button>
        <span class="spacer"></span>
        <span class="muted small">
          {#if accounts}
            Private profiles · account session
          {:else}
            Single-user · accounts disabled
          {/if}
        </span>
      </div>
    </div>
  </aside>

  <main>
    {#if $transport.reconnecting || $transport.lastError !== null}
      <div class="reconnect" data-testid="reconnect-banner" role="status" aria-live="polite">
        <strong>{$transport.reconnecting ? "Reconnecting to the gateway" : "Gateway unavailable"}</strong>
        <span>{$transport.lastError ?? ""}</span>
      </div>
    {/if}

    <header class="topbar">
      <div class="title-block">
        <nav class="breadcrumbs" aria-label="Breadcrumb" data-testid="breadcrumb">
          <span>QuantRule</span>
          <span>/</span>
          <span>{activeSection?.group ?? "System"}</span>
          <span>/</span>
          {#if recordId}
            <span>{activeSection?.label ?? section}</span>
            <span>/</span>
            <span class="mono">{recordId.replace(/^sha256:/, "").slice(0, 8)}</span>
            <span>/</span>
            <strong>{(recordTab ?? "record").replaceAll("_", " ")}</strong>
          {:else}
            <strong>{activeSection?.label ?? section}</strong>
          {/if}
        </nav>
        <h1>{activeSection?.label ?? section}</h1>
      </div>
      <form
        class="open-id"
        onsubmit={(event) => {
          event.preventDefault();
          const id = openId.trim();
          if (id !== "") navigate(section, id);
          openId = "";
        }}
      >
        <input bind:value={openId} placeholder="Open record by id" aria-label="Open record by id" spellcheck="false" class="mono" />
        <button type="submit" disabled={openId.trim() === ""}>Open</button>
      </form>
      <button type="button" data-testid="panel-guide-open" aria-keyshortcuts="?" onclick={() => openGuide(guidePanel())}>
        Guide
      </button>
      <button type="button" data-testid="theme-toggle" onclick={toggleTheme}>
        {theme === "ink" ? "Paper" : "Ink"}
      </button>
      <button type="button" data-testid="command-palette-open" aria-keyshortcuts="Control+K Meta+K" onclick={() => (paletteOpen = true)}>
        Commands
      </button>
    </header>

    <section class="content">
      {#if section === "overview"}
        <OverviewPanel />
      {:else if section === "dashboard"}
        <DashboardPanel />
      {:else if section === "connection"}
        <ConnectionPanel />
      {:else if section === "profile"}
        <ProfileHubPanel />
      {:else if section === "workbench"}
        <WorkbenchPanel />
      {:else if section === "datasets"}
        <DatasetsPanel />
      {:else if section === "configs"}
        <ConfigsPanel onOpenRuns={() => navigate("runs")} />
      {:else if section === "runs"}
        <RunsPanel />
      {:else if section === "packs"}
        <PacksPanel />
      {:else if section === "programme"}
        <ProgrammePanel />
      {:else if section === "research"}
        <ResearchPanel />
      {:else if section === "operations"}
        <OperationsPanel />
      {:else if section === "simulation"}
        <SimulationRunsPanel />
      {:else if section === "history"}
        <HistoryPanel />
      {:else if section === "inspect"}
        <InspectPanel />
      {:else if section === "help"}
        <HelpPanel />
      {/if}
    </section>
  </main>
</div>
<CommandPalette open={paletteOpen} onClose={() => (paletteOpen = false)} />
<ColorLegend open={legendOpen} onClose={() => (legendOpen = false)} />
<GuideDrawer panel={guide.panel} open={guide.open} onClose={closeGuide} />
<Toasts />
{/if}

<style>
  .app {
    display: grid;
    grid-template-columns: 280px minmax(0, 1fr);
    min-height: 100vh;
  }

  .sidebar {
    background: var(--surface-sunken);
    border-right: 1px solid var(--line);
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }

  .brand {
    display: flex;
    gap: 0.65rem;
    align-items: center;
    padding: 0.35rem 0.2rem 0.8rem;
    border-bottom: 1px solid var(--line);
  }

  .mark {
    width: 34px;
    height: 34px;
    border: 2px solid var(--text);
    background: var(--text);
    color: var(--bg);
    display: grid;
    place-items: center;
    font-weight: 800;
  }

  .user-menu { position: relative; }
  .user-chip {
    display: flex;
    align-items: stretch;
    background: var(--panel);
    border: 1px solid var(--line);
  }
  .user-main {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    text-align: left;
    background: transparent;
    border-color: transparent;
    padding: 0.55rem;
    flex: 1;
    min-width: 0;
  }
  .caret-button {
    background: transparent;
    border-color: transparent;
    border-left: 1px solid var(--line);
    color: var(--muted);
    font-family: var(--mono);
    padding: 0 0.5rem;
  }
  .user-dropdown {
    position: absolute;
    inset: calc(100% + 0.25rem) 0 auto 0;
    z-index: 20;
    display: grid;
    background: var(--panel);
    border: 1px solid var(--line-strong);
    padding: 0.25rem;
  }
  .user-dropdown button {
    text-align: left;
    background: transparent;
    border-color: transparent;
    padding: 0.45rem 0.55rem;
  }
  .user-dropdown button:hover { background: var(--surface-sunken); }

  .avatar {
    width: 32px;
    height: 32px;
    display: grid;
    place-items: center;
    background: var(--text);
    color: var(--bg);
    font-weight: 800;
    flex: none;
  }

  .user-copy { display: grid; min-width: 0; }
  .user-copy strong { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 0.82rem; }
  .user-copy small { color: var(--muted); font-size: 0.7rem; }

  .global-block { display: grid; gap: 0.45rem; padding-bottom: 0.65rem; border-bottom: 1px solid var(--line); }
  .global-actions { display: flex; gap: 0.35rem; }
  .global-actions button { flex: 1; }

  nav { display: grid; gap: 0.15rem; }
  .group-toggle {
    display: flex;
    justify-content: space-between;
    align-items: center;
    background: transparent;
    border-color: transparent;
    padding: 0.5rem 0.55rem;
    color: var(--muted);
    text-transform: uppercase;
    letter-spacing: 0.08em;
    font-size: 0.68rem;
    font-weight: 700;
  }
  .group-toggle:hover { color: var(--text); }
  .glyph { font-family: var(--mono); font-size: 0.9rem; }
  .group-items { display: grid; gap: 0.1rem; margin: 0 0 0.35rem 0; }

  nav .group-items button {
    display: grid;
    gap: 0.1rem;
    background: transparent;
    border-color: transparent;
    border-left: 2px solid transparent;
    text-align: left;
    padding: 0.48rem 0.65rem;
  }

  nav .group-items button small { color: var(--muted); }
  .nav-label { display: flex; align-items: center; gap: 0.4rem; }
  .nav-badge { border: 1px solid var(--line-strong); padding: 0 0.3rem; font-family: var(--mono); font-size: 0.65rem; color: var(--text); }
  nav .group-items button.active { background: var(--panel); border-color: var(--line); border-left-color: var(--text); }
  nav .group-items button.active span { font-weight: 700; }

  .foot {
    margin-top: auto;
    border-top: 1px solid var(--line);
    padding-top: 0.8rem;
    display: grid;
    gap: 0.5rem;
  }
  .rail-status {
    display: grid;
    gap: 0.15rem;
    justify-items: start;
    text-align: left;
    background: transparent;
    border-color: transparent;
    padding: 0.2rem;
  }
  .rail-status small { text-align: left; }

  main { min-width: 0; display: flex; flex-direction: column; }

  .topbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 0.75rem;
    padding: 0.8rem 1.25rem;
    border-bottom: 2px solid var(--text);
    background: var(--panel);
  }

  .title-block { display: grid; gap: 0.15rem; min-width: 0; }
  .breadcrumbs { display: flex; gap: 0.35rem; align-items: center; color: var(--muted); font-size: 0.7rem; text-transform: uppercase; letter-spacing: 0.06em; white-space: nowrap; overflow: hidden; }
  .breadcrumbs strong { color: var(--text); }
  .topbar h1 { font-size: 1.05rem; text-transform: uppercase; letter-spacing: 0.06em; }

  .reconnect {
    display: flex;
    flex-wrap: wrap;
    gap: 0.5rem;
    align-items: baseline;
    padding: 0.6rem 1.25rem;
    background: var(--warn-surface);
    border-bottom: 1px solid var(--warn);
    color: var(--warn);
    font-size: 0.9rem;
  }

  .content { padding: 1.25rem; }

  .boot {
    min-height: 100vh;
    display: grid;
    place-items: center;
    padding: 1.5rem;
  }

  .open-id { display: flex; gap: 0.35rem; align-items: center; }
  .open-id input { font: inherit; color: inherit; background: var(--panel); border: 1px solid var(--line); padding: 0.35rem 0.5rem; width: 16rem; }

  @media (max-width: 800px) {
    .app { grid-template-columns: 1fr; }
    .sidebar { border-right: none; border-bottom: 2px solid var(--text); }
    .topbar { flex-wrap: wrap; }
    .open-id { display: none; }
    .foot { display: none; }
  }
</style>
