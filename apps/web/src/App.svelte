<script lang="ts">
  import { onMount, tick } from "svelte";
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
  import { GROUPS, SECTIONS, firstScreenInGroup, groupOf, screensInGroup } from "./lib/capabilities";
  import { auth, clear as clearAuth, loadSession, loadStatus, logout } from "./lib/auth.svelte";
  import { onUnauthorized, setToken } from "./lib/api";
  import { clearProfileScope } from "./lib/profileScope.svelte";
  import { connection, initialise, invalidateToken } from "./lib/connection.svelte";
  import { blocksData } from "./lib/connection";
  import { fetchOverview, type OverviewCounts } from "./lib/overview";
  import { guideFor } from "./lib/docs";
  import { clear as clearProfiles, load as loadProfiles, profiles, select as selectProfile } from "./lib/profiles.svelte";
  import { notify } from "./lib/toast.svelte";
  import { rememberToken } from "./lib/token";
  import { navigate, route } from "./lib/router.svelte";
  import { transport } from "./lib/transport";

  const section = $derived(route().section);
  const activeSection = $derived(SECTIONS.find((item) => item.id === section));
  const activeGroup = $derived(groupOf(section) ?? "System");
  const activeScreens = $derived(screensInGroup(activeGroup));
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
  let density = $state<"comfortable" | "compact">("comfortable");
  let primaryNav = $state<HTMLElement | null>(null);
  let screenNav = $state<HTMLElement | null>(null);
  const activeProfile = $derived(
    profiles().items.find((item) => item.profile_id === profiles().active),
  );
  const link = $derived(connection());
  const contractBlocked = $derived(blocksData(link.state));
  const accounts = $derived(auth().status?.mode === "accounts");
  const unhealthy = $derived(
    (link.health !== null && link.health.state !== "healthy") ||
      ["degraded", "unreachable", "mismatch", "contract_mismatch", "unauthorized", "signed_out"].includes(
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
  /** Open the first screen in a group; the active group is already there. */
  function selectGroup(group: string): void {
    if (group === activeGroup) return;
    const first = firstScreenInGroup(group);
    if (first !== undefined) navigate(first);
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
    const state = connection().state;
    if (state === "unknown" || blocksData(state)) {
      return;
    }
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

  async function signOut(): Promise<void> {
    const confirmed = await logout();
    if (!confirmed) {
      notify(
        "Sign-out was not confirmed; the session is still active. Try again.",
        "error",
      );
      return;
    }
    clearAuth();
    clearProfiles();
    clearProfileScope();
    invalidateToken();
    accountMenu = false;
  }
  $effect(() => {
    document.documentElement.dataset.theme = theme === "paper" ? "light" : "ink";
  });
  $effect(() => {
    document.documentElement.dataset.density = density;
  });
  $effect(() => {
    if (!authReady) return;
    const group = activeGroup;
    const active = section;
    const primary = primaryNav;
    const screens = screenNav;
    void tick().then(() => {
      revealIn(primary, `[data-testid="nav-group-${group.toLowerCase()}"]`);
      revealIn(screens, `[data-testid="nav-screen-${active}"]`);
    });
  });
  $effect(() => {
    const state = link.state;
    const active = profiles().active;
    if (
      state === "unknown" ||
      blocksData(state) ||
      active === "" ||
      active === loadedProfile
    ) {
      return;
    }
    loadedProfile = active;
    void loadCounts();
  });
  const fixture = __FIXTURE_HOST__
    ? new URLSearchParams(window.location.search).get("fixture")
    : null;

  async function signedIn(refreshConnection = true): Promise<void> {
    const session = auth().session;
    if (session !== null) {
      await selectProfile(session.default_profile);
    }
    if (refreshConnection) {
      await initialise();
    }
    if (blocksData(connection().state)) {
      authReady = true;
      return;
    }
    if (profiles().items.length === 0) {
      await loadProfiles();
    }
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

  function toggleDensity(): void {
    density = density === "compact" ? "comfortable" : "compact";
    try {
      localStorage.setItem("quantrule.density", density);
    } catch {
      // A private or full store keeps the density for this session only.
    }
  }

  /** Keep the active destination visible in a narrow scrolling strip. */
  function revealIn(container: HTMLElement | null, selector: string): void {
    if (container === null) return;
    const target = container.querySelector<HTMLElement>(selector);
    if (target === null) return;
    const containerRect = container.getBoundingClientRect();
    const targetRect = target.getBoundingClientRect();
    const start = targetRect.left - containerRect.left + container.scrollLeft;
    const end = start + targetRect.width;
    if (start < container.scrollLeft) {
      container.scrollLeft = start;
    } else if (end > container.scrollLeft + container.clientWidth) {
      container.scrollLeft = Math.max(0, end - container.clientWidth);
    }
  }

  onMount(() => {
    try {
      const stored = localStorage.getItem("quantrule.theme");
      if (stored === "paper") theme = "paper";
      const storedDensity = localStorage.getItem("quantrule.density");
      if (storedDensity === "compact") density = "compact";
      // The group accordion is retired; clear its old persisted state once.
      localStorage.removeItem("quantrule.nav.groups");
    } catch {
      // Keep the default Ink theme and comfortable density.
    }
    if (fixture === "simulation-chart") {
      return;
    }
    const revealActive = () => {
      revealIn(primaryNav, `[data-testid="nav-group-${activeGroup.toLowerCase()}"]`);
      revealIn(screenNav, `[data-testid="nav-screen-${section}"]`);
    };
    window.addEventListener("resize", revealActive);
    onUnauthorized(() => {
      clearAuth();
      invalidateToken();
    });
    void (async () => {
      await initialise();
      if (blocksData(connection().state)) {
        authReady = true;
        return;
      }
      const status = await loadStatus();
      if (status?.mode === "accounts") {
        // An account session is an HttpOnly cookie. A token left in storage by
        // an older deployment would take precedence and fail the bearer check.
        rememberToken(null);
        setToken(null);
        await initialise();
        if (blocksData(connection().state)) {
          authReady = true;
          return;
        }
        if (await loadSession()) {
          await signedIn(false);
        } else {
          authReady = true;
        }
        return;
      }
      await loadProfiles();
      authReady = true;
    })();
    return () => window.removeEventListener("resize", revealActive);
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
{:else if contractBlocked}
  <main class="contract-gate" data-testid="contract-gate">
    <ConnectionPanel />
  </main>
{:else if authView.status?.mode === "accounts" && authView.session === null}
  <LoginPanel onSignedIn={() => void signedIn()} />
{:else}
<div class="app">
  <header class="masthead">
    <div class="masthead-top">
      <div class="brand">
        <div class="mark">Q</div>
        <div>
          <strong>Quant Rule</strong>
          <div class="muted small">Trading edge research</div>
        </div>
      </div>

      <div class="masthead-status">
        {#if section !== "connection"}
          <button type="button" class="gateway-status" data-testid="gateway-status" onclick={() => navigate("connection")} title={link.error ?? "Gateway connection"}>
            <ConnectionBadge state={link.state} testId="masthead-gateway" value="label" />
            <span class="muted small">{link.error ?? "Gateway reachable"}</span>
          </button>
        {/if}
        <button type="button" class="ghost" data-testid="color-legend-open" onclick={() => (legendOpen = true)}>Colour legend</button>
        <ProfileSwitcher />
        <div class="user-menu">
          <div class="user-chip">
            <button
              class="user-main"
              type="button"
              data-testid="user-chip"
              onclick={() => navigate("profile")}
              title="Open the account hub"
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
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; navigate("profile"); }}>Account hub</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; navigate("profile", undefined, new URLSearchParams({ tab: "account" })); }}>Account</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; navigate("profile", undefined, new URLSearchParams({ tab: "sessions" })); }}>Sessions</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; navigate("profile", undefined, new URLSearchParams({ tab: "tokens" })); }}>Agent access</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; navigate("profile", undefined, new URLSearchParams({ tab: "notifications" })); }}>Notifications</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; navigate("profile", undefined, new URLSearchParams({ tab: "profiles" })); }}>Research profiles</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; legendOpen = true; }}>Colour legend</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; openGuide(guidePanel()); }}>Panel guide</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; paletteOpen = true; }}>Command palette</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; toggleTheme(); }}>Switch to {theme === "ink" ? "Paper" : "Ink"} theme</button>
              <button type="button" role="menuitem" onclick={() => { accountMenu = false; toggleDensity(); }}>Table density: {density === "compact" ? "compact" : "comfortable"}</button>
              {#if accounts}
                <button type="button" role="menuitem" data-testid="user-signout" onclick={() => void signOut()}>Sign out</button>
              {/if}
            </div>
          {/if}
        </div>
      </div>
    </div>

    <nav class="primary-tabs" aria-label="Primary navigation" data-testid="nav-primary" bind:this={primaryNav}>
      {#each GROUPS as group (group)}
        <button
          type="button"
          class:active={activeGroup === group}
          aria-current={activeGroup === group ? "page" : undefined}
          data-testid={`nav-group-${group.toLowerCase()}`}
          onclick={() => selectGroup(group)}
        >
          <span>{group}</span>
          {#if groupBadge(group)}
            <span class="nav-badge" data-testid={`nav-group-badge-${group.toLowerCase()}`}>{groupBadge(group)}</span>
          {/if}
        </button>
      {/each}
    </nav>

    <nav class="screen-tabs" aria-label="Screens in the active group" data-testid="nav-screens" bind:this={screenNav}>
      {#each activeScreens as item (item.id)}
        <button
          type="button"
          class:active={section === item.id}
          aria-current={section === item.id ? "page" : undefined}
          data-testid={`nav-screen-${item.id}`}
          title={item.hint}
          onclick={() => navigate(item.id)}
        >
          {item.label}
        </button>
      {/each}
    </nav>
  </header>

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
        <p class="section-hint">{activeSection?.hint ?? ""}</p>
      </div>
      <div class="topbar-actions">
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
        <button type="button" class="compact-hide" data-testid="panel-guide-open" aria-keyshortcuts="?" onclick={() => openGuide(guidePanel())}>
          Guide
        </button>
        <button type="button" class="compact-hide" data-testid="density-toggle" onclick={toggleDensity} title="Switch table density">
          Density: {density === "compact" ? "Compact" : "Comfortable"}
        </button>
        <button type="button" class="compact-hide" data-testid="theme-toggle" onclick={toggleTheme}>
          {theme === "ink" ? "Paper" : "Ink"}
        </button>
        <button type="button" class="compact-hide" data-testid="command-palette-open" aria-keyshortcuts="Control+K Meta+K" onclick={() => (paletteOpen = true)}>
          Commands
        </button>
      </div>
    </header>

    <section class="content" data-testid="screen-content" tabindex="-1">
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
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }

  .masthead {
    background: var(--surface-sunken);
    border-bottom: 2px solid var(--text);
  }

  .masthead-top {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem;
    padding: 0.75rem 1.25rem;
  }

  .masthead-status {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: 0.75rem;
    margin-left: auto;
  }

  .gateway-status {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    background: transparent;
    border-color: transparent;
    padding: 0.2rem;
    text-align: left;
  }

  .gateway-status .small { max-width: 18rem; }

  .brand {
    display: flex;
    gap: 0.65rem;
    align-items: center;
    padding: 0;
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

  .primary-tabs,
  .screen-tabs {
    display: flex;
    align-items: stretch;
    gap: 0;
    border-top: 1px solid var(--line);
  }

  .primary-tabs,
  .screen-tabs {
    flex-wrap: wrap;
  }

  .screen-tabs {
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }

  .primary-tabs button,
  .screen-tabs button {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    background: transparent;
    border: 0;
    border-bottom: 2px solid transparent;
    border-radius: 0;
    color: var(--muted);
    white-space: nowrap;
  }

  .primary-tabs button {
    padding: 0.6rem 0.9rem;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    font-size: 0.72rem;
    font-weight: 700;
  }

  .screen-tabs button {
    padding: 0.55rem 0.9rem;
    font-size: 0.8rem;
    font-weight: 600;
  }

  .primary-tabs button:hover,
  .screen-tabs button:hover { color: var(--text); }

  .primary-tabs button.active,
  .screen-tabs button.active {
    color: var(--text);
    background: var(--surface-raised);
    border-bottom-color: var(--text);
  }

  .nav-badge {
    border: 1px solid var(--line-strong);
    padding: 0 0.3rem;
    font-family: var(--mono);
    font-size: 0.65rem;
    color: var(--text);
  }

  main { min-width: 0; display: flex; flex-direction: column; }

  .topbar {
    display: flex;
    justify-content: space-between;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.75rem;
    padding: 0.8rem 1.25rem;
    border-bottom: 1px solid var(--line);
    background: var(--panel);
  }

  .title-block { display: grid; gap: 0.15rem; min-width: 0; flex: 1 1 16rem; }
  .masthead-top > *, .topbar > * { min-width: 0; }
  .breadcrumbs { display: flex; flex-wrap: wrap; gap: 0.2rem 0.35rem; align-items: center; color: var(--muted); font-size: 0.7rem; text-transform: uppercase; letter-spacing: 0.06em; }
  .breadcrumbs strong { color: var(--text); }
  .topbar h1 { font-size: 1.05rem; text-transform: uppercase; letter-spacing: 0.06em; }
  .section-hint { color: var(--muted); font-size: 0.75rem; }
  .topbar-actions { display: flex; align-items: center; flex-wrap: wrap; gap: 0.35rem; max-width: 100%; }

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

  .contract-gate {
    min-height: 100vh;
    padding: 1.5rem;
  }

  .open-id { display: flex; gap: 0.35rem; align-items: center; }
  .open-id input { font: inherit; color: inherit; background: var(--panel); border: 1px solid var(--line); padding: 0.35rem 0.5rem; width: 16rem; }

  @media (max-width: 800px) {
    .masthead-top { align-items: flex-start; }
    .masthead-status { width: 100%; margin-left: 0; justify-content: flex-start; }
    .gateway-status .small { max-width: none; }
    .topbar-actions { width: 100%; }
    .open-id { flex: 1 1 100%; }
    .open-id input { width: 100%; min-width: 0; }
    .primary-tabs,
    .screen-tabs { flex-wrap: nowrap; overflow-x: auto; scrollbar-width: thin; }
    .primary-tabs button,
    .screen-tabs button { flex: 0 0 auto; }
  }

  @media (max-width: 500px) {
    .masthead-top { padding: 0.45rem 0.75rem; gap: 0.4rem; align-items: center; }
    .brand { gap: 0.4rem; }
    .brand .small { display: none; }
    .mark { width: 28px; height: 28px; font-size: 0.85rem; }
    .masthead-status { gap: 0.35rem; align-items: center; }
    .gateway-status .small { display: none; }
    .masthead-status > .ghost { display: none; }
    .topbar-actions .compact-hide { display: none; }
    .user-main { padding: 0.3rem; gap: 0.35rem; }
    .avatar { width: 26px; height: 26px; font-size: 0.8rem; }
    .user-copy small { display: none; }
    .user-copy strong { max-width: 5.5rem; font-size: 0.72rem; }
    .caret-button { padding: 0 0.35rem; }
    .primary-tabs button { padding: 0.4rem 0.55rem; font-size: 0.66rem; }
    .screen-tabs button { padding: 0.4rem 0.6rem; font-size: 0.75rem; }
    .topbar { padding: 0.5rem 0.75rem; gap: 0.4rem; }
    .breadcrumbs { font-size: 0.64rem; }
    .section-hint { display: none; }
    .topbar h1 { font-size: 0.95rem; }
    .content { padding: 0.75rem; }
  }
</style>
