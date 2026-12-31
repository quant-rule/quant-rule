<script lang="ts">
  import { onMount } from "svelte";
  import { expiryText } from "./account";
  import { call, callVoid, errorText } from "./api";
  import { auth, logout } from "./auth.svelte";
  import CommandPreview from "./CommandPreview.svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import { connection, invalidateToken } from "./connection.svelte";
  import { canMutate } from "./connection";
  import CopyableId from "./CopyableId.svelte";
  import { requireCommand } from "./screens";
  import { clear as clearProfiles, profiles } from "./profiles.svelte";
  import { clearProfileScope } from "./profileScope.svelte";
  import { jsonValue } from "./recordView";
  import type {
    AccountView,
    CreatedToken,
    NotificationPreferences,
    SessionList,
    SessionSummary,
  } from "./types";

  type PreferenceKey = keyof NotificationPreferences;

  const PREFERENCES: readonly [PreferenceKey, string][] = [
    ["run_succeeded", "Run succeeded"],
    ["run_failed", "Run failed"],
    ["research_decided", "Research decision recorded"],
  ];

  const SESSION_KIND_LABELS: Record<string, string> = {
    browser: "Browser session",
    cli: "Command-line session",
    api: "Agent token",
  };

  let account = $state<AccountView | null>(null);
  let sessions = $state<SessionSummary[]>([]);
  let tokens = $state<SessionSummary[]>([]);
  let tokenName = $state("");
  let tokenExpiryDays = $state<number | undefined>(90);
  let createdToken = $state<CreatedToken | null>(null);
  const tokenCreateSpec = requireCommand("auth.token.create");
  const sessionRevokeSpec = requireCommand("auth.session.revoke");
  const tokenRevokeSpec = requireCommand("auth.token.revoke");
  const notifySpec = requireCommand("account.notify");
  let error = $state<string | null>(null);
  let loading = $state(false);
  let savingPreference = $state<PreferenceKey | null>(null);
  let creatingToken = $state(false);
  let signingOut = $state(false);
  let revokeTarget = $state<SessionSummary | null>(null);
  let revokeBusy = $state(false);
  let revokeError = $state<string | null>(null);
  let revision = 0;
  let {
    section = "all",
  }: {
    section?: "identity" | "sessions" | "tokens" | "notifications" | "all";
  } = $props();
  const view = $derived(auth());
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const busy = $derived(
    savingPreference !== null || creatingToken || signingOut || revokeBusy || !mutable,
  );
  const sessionRows = $derived(sessions.filter((session) => session.kind !== "api"));

  /** A single-user gateway has no account surface; say so instead of retrying. */
  const accountsDisabled = $derived(
    view.status !== null && view.status.mode !== "accounts",
  );

  function sessionKindLabel(kind: string): string {
    return SESSION_KIND_LABELS[kind] ?? kind;
  }

  function sessionStatusLabel(session: SessionSummary): string {
    return session.revoked_at === null ? "Active" : "Revoked";
  }

  function verificationLabel(verified: string | null): string {
    return verified === null ? "Not verified" : "Verified";
  }

  function registrationLabel(): string {
    if (view.status?.registration === "closed") return "Registration closed";
    if (view.status?.registration === "open") return "Registration open";
    return "Registration unknown";
  }

  function mailLabel(): string {
    return view.status?.mail_configured === true
      ? "Mail configured"
      : "Mail disabled";
  }

  async function load(): Promise<void> {
    const at = ++revision;
    loading = true;
    error = null;
    if (view.status !== null && view.status.mode !== "accounts") {
      loading = false;
      return;
    }
    try {
      const [nextAccount, nextSessions, nextTokens] = await Promise.all([
        call<AccountView>("/account"),
        call<SessionList>("/auth/sessions"),
        call<SessionList>("/auth/tokens"),
      ]);
      if (at !== revision) {
        return;
      }
      account = nextAccount;
      sessions = nextSessions.sessions;
      tokens = nextTokens.sessions;
    } catch (failure) {
      if (at !== revision) {
        return;
      }
      error = errorText(failure);
    } finally {
      loading = false;
    }
  }

  onMount(() => void load());

  async function setPreference(
    name: PreferenceKey,
    enabled: boolean,
  ): Promise<void> {
    if (account === null || busy || !mutable) {
      return;
    }
    const at = ++revision;
    const previous = account;
    account = {
      ...account,
      preferences: { ...account.preferences, [name]: enabled },
    };
    savingPreference = name;
    error = null;
    try {
      const next = await call<AccountView>("/account", {
        method: "PATCH",
        body: JSON.stringify({ [name]: enabled }),
      });
      if (at !== revision) {
        return;
      }
      account = next;
    } catch (failure) {
      if (at !== revision) {
        return;
      }
      account = previous;
      error = errorText(failure);
    } finally {
      if (savingPreference === name) {
        savingPreference = null;
      }
    }
  }

  async function createToken(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (tokenName.trim() === "" || busy || !mutable) {
      return;
    }
    const days =
      tokenExpiryDays === undefined || Number.isNaN(tokenExpiryDays)
        ? undefined
        : tokenExpiryDays;
    if (
      days !== undefined &&
      (!Number.isInteger(days) || days < 1 || days > 365)
    ) {
      error = "Expiry must be between 1 and 365 days";
      return;
    }
    creatingToken = true;
    error = null;
    try {
      const body: { name: string; expires_in_days?: number } = {
        name: tokenName.trim(),
      };
      if (days !== undefined) {
        body.expires_in_days = days;
      }
      createdToken = await call<CreatedToken>("/auth/tokens", {
        method: "POST",
        body: JSON.stringify(body),
      });
      tokenName = "";
      await load();
    } catch (failure) {
      error = errorText(failure);
    } finally {
      creatingToken = false;
    }
  }

  function requestRevoke(session: SessionSummary): void {
    if (busy || !mutable) {
      return;
    }
    revokeError = null;
    revokeTarget = session;
  }

  async function confirmRevoke(): Promise<void> {
    const target = revokeTarget;
    if (target === null || revokeBusy || !mutable) {
      return;
    }
    const path =
      target.kind === "api"
        ? `/auth/tokens/${encodeURIComponent(target.session_id)}`
        : `/auth/sessions/${encodeURIComponent(target.session_id)}`;
    revokeBusy = true;
    revokeError = null;
    error = null;
    try {
      await callVoid(path, { method: "DELETE" });
      revokeTarget = null;
      await load();
    } catch (failure) {
      revokeError = errorText(failure);
    } finally {
      revokeBusy = false;
    }
  }

  function cancelRevoke(): void {
    if (revokeBusy) {
      return;
    }
    revokeTarget = null;
    revokeError = null;
  }

  async function signOut(): Promise<void> {
    if (busy || accountsDisabled) {
      return;
    }
    signingOut = true;
    const confirmed = await logout();
    signingOut = false;
    if (!confirmed) {
      error = "sign-out was not confirmed; the session is still active. Try again.";
      return;
    }
    clearProfiles();
    clearProfileScope();
    invalidateToken();
  }

  function lastUsed(session: SessionSummary): string {
    return session.last_used_at ?? "never";
  }

  function revokeName(session: SessionSummary): string {
    if (session.label !== null && session.label.trim() !== "") {
      return session.label;
    }
    return session.session_id;
  }

  const revokeTitle = $derived(
    revokeTarget?.kind === "api"
      ? "Revoke this agent token?"
      : "Revoke this session?",
  );

  const revokeMessage = $derived(
    revokeTarget === null
      ? ""
      : revokeTarget.kind === "api"
        ? `Revoke agent token ${revokeName(revokeTarget)}? Any client using it loses access immediately, and the token cannot be restored.`
        : `Revoke session ${revokeName(revokeTarget)}? The browser using it must sign in again, and the session cannot be restored.`,
  );
</script>

<section class="stack" data-testid="account-show">
  <div class="row">
    {#if section === "identity"}
      <span class="eyebrow">SIGNED-IN ACCOUNT</span>
    {:else if section === "sessions"}
      <h2>Sessions</h2>
    {:else if section === "tokens"}
      <h2>Agent access</h2>
    {:else if section === "notifications"}
      <h2>Notifications</h2>
    {:else}
      <h2>Account</h2>
    {/if}
    <span class="badge" data-testid="auth-whoami">
      {view.session?.user.email ?? account?.user.email ?? "signed out"}
    </span>
    <button onclick={() => void load()} disabled={loading || busy}>
      {loading ? "Reading…" : "Refresh"}
    </button>
    {#if !accountsDisabled}
      <button data-testid="auth-logout" onclick={() => void signOut()} disabled={busy}>
        {signingOut ? "Signing out…" : "Sign out"}
      </button>
    {/if}
  </div>

  {#if accountsDisabled}
    <div class="notice info" role="status">
      This gateway is single-user; accounts are disabled. Profiles, datasets, runs, and
      research are reached without signing in.
    </div>
  {:else if error}
    <div class="notice error" role="alert">{error}</div>
  {/if}

  {#if account}
    {#if section === "all" || section === "identity"}
    <div class="card">
      <div class="row">
        <strong>{account.user.email}</strong>
        <span class="badge">{verificationLabel(account.user.email_verified_at)}</span>
        <span class="muted small">user {account.user.user_id}</span>
        <span class="badge" data-testid="identity-default">Default profile: {view.session?.default_profile ?? "—"}</span>
        <span class="badge info" data-testid="identity-active">Active profile: {profiles().active}</span>
        <span
          class="badge"
          data-testid="auth-status"
          data-field="mode"
          data-value={view.status?.mode ?? "unknown"}
        >
          {view.status?.mode === "accounts"
            ? "Accounts mode"
            : `${view.status?.mode ?? "unknown"} mode`}
        </span>
        <span
          class="badge"
          data-testid="auth-status-registration"
          data-field="registration"
          data-value={view.status?.registration ?? "unknown"}
        >
          {registrationLabel()}
        </span>
        <span
          class="badge"
          data-testid="auth-status-mail"
          data-field="mail"
          data-value={view.status?.mail_configured === true ? "configured" : "disabled"}
        >
          {mailLabel()}
        </span>
      </div>
      <p class="muted small">
        This browser keeps your session in an HttpOnly cookie. No token is stored
        in localStorage.
      </p>
    </div>
    {/if}

    {#if section === "all" || section === "notifications"}
    <div class="card">
      <h3>Result emails</h3>
      <p class="muted small">
        The canonical run record stays on the server. These preferences only send
        a convenience copy.
      </p>
      <div
        class="stack"
        data-testid="account-notify"
        aria-busy={savingPreference !== null}
      >
        {#each PREFERENCES as [key, label] (key)}
          <div class="preference">
            <label class="row">
              <input
                type="checkbox"
                checked={account.preferences[key]}
                disabled={busy}
                aria-busy={savingPreference === key}
                data-field={`preferences.${key}`}
                data-value={jsonValue(account.preferences[key])}
                onchange={(event) =>
                  void setPreference(
                    key,
                    (event.currentTarget as HTMLInputElement).checked,
                  )}
              />
              <span>{label}</span>
            </label>
            {#if savingPreference === key}
              <span class="muted small" role="status" aria-live="polite">
                Saving…
              </span>
            {/if}
          </div>
        {/each}
        <CommandPreview
          command={notifySpec}
          values={{
            "run-succeeded": account.preferences.run_succeeded ? "on" : "off",
            "run-failed": account.preferences.run_failed ? "on" : "off",
            "research-decided": account.preferences.research_decided ? "on" : "off",
          }}
        />
      </div>
    </div>
    {/if}

    {#if section === "all" || section === "sessions"}
    <div class="card">
      <div class="row">
        {#if section === "all"}<h3>Sessions</h3>{/if}
        <span class="muted small">
          Browser and command-line sessions. Expiry is the server-reported UTC instant.
        </span>
      </div>
      <div class="table-scroll">
        <table data-testid="auth-session-list">
        <thead>
          <tr>
            <th>Session</th>
            <th>Type</th>
            <th>Label</th>
            <th>Created (UTC)</th>
            <th>Expires (UTC)</th>
            <th>Last used (UTC)</th>
            <th>Status</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each sessionRows as session (session.session_id)}
            <tr>
              <td>
                <span>{session.label ?? sessionKindLabel(session.kind)}</span>
                <div class="mono small muted">
                  session:
                  <span data-field="session_id" data-value={jsonValue(session.session_id)}>{session.session_id}</span>
                </div>
              </td>
              <td data-field="kind" data-value={jsonValue(session.kind)}>
                <span class="badge">{sessionKindLabel(session.kind)}</span>
              </td>
              <td>{session.label ?? "—"}</td>
              <td>
                <span class="mono small" data-field="created_at" data-value={jsonValue(session.created_at)}>
                  {session.created_at}
                </span>
              </td>
              <td>
                <div
                  class="stack tight"
                  data-field="expires_at"
                  data-value={jsonValue(session.expires_at)}
                >
                  <span class="mono small">{expiryText(session)}</span>
                </div>
              </td>
              <td>
                <span
                  class="mono small"
                  data-field="last_used_at"
                  data-value={jsonValue(session.last_used_at)}
                >
                  {lastUsed(session)}
                </span>
              </td>
              <td>
                <span
                  class="badge {session.revoked_at === null ? "ok" : "error"}"
                  data-field="status"
                  data-value={jsonValue(session.revoked_at === null ? "active" : "revoked")}
                >
                  {sessionStatusLabel(session)}
                </span>
              </td>
              <td>
                <button
                  data-testid="auth-session-revoke"
                  aria-label={`Revoke session ${revokeName(session)}`}
                  onclick={() => requestRevoke(session)}
                  disabled={session.revoked_at !== null || busy}
                >
                  Revoke
                </button>
              </td>
            </tr>
          {:else}
            <tr><td colspan="8" class="muted">No sessions.</td></tr>
          {/each}
        </tbody>
        </table>
      </div>
      <p class="muted small">
        The gateway does not identify which listed session belongs to this browser,
        so no row is marked current. Use creation and last-used times before
        revoking.
      </p>
    </div>
    {/if}

    {#if section === "all" || section === "tokens"}
    <div class="card">
      {#if section === "all"}<h3>Agent access</h3>{/if}
      <p class="muted small">
        Agent tokens let automation act as your account. Use a token only for a
        trusted agent; it is shown once and can be revoked at any time.
      </p>
      <form
        class="row"
        data-testid="auth-token-create"
        onsubmit={(event) => void createToken(event)}
      >
        <label class="field">
          <span class="muted small">Agent token name</span>
          <input
            bind:value={tokenName}
            placeholder="agent name"
            aria-label="Agent token name"
            disabled={busy}
          />
        </label>
        <label class="field">
          <span class="muted small">Expiry days</span>
          <input
            type="number"
            min="1"
            max="365"
            bind:value={tokenExpiryDays}
            placeholder="90"
            aria-label="Expiry days"
            disabled={busy}
          />
        </label>
        <button
          type="submit"
          disabled={tokenName.trim() === "" || busy}
        >
          {creatingToken ? "Creating…" : "Create agent token"}
        </button>
      </form>
      <p class="muted small">Default 90 days; allowed range 1–365 days.</p>
      <CommandPreview
        command={tokenCreateSpec}
        values={{
          name: tokenName.trim(),
          "expires-days": String(tokenExpiryDays),
        }}
      />
      {#if createdToken}
        <div class="notice warn" data-testid="auth-created-token">
          <strong>Copy this token now</strong>
          <div>
            <CopyableId
              value={createdToken.token}
              label="one-time agent token"
              field="token"
              dataValue={jsonValue(createdToken.token)}
            />
          </div>
          <div class="muted small">
            This is the only time the token is shown. It is stored hashed and
            cannot be recovered.
          </div>
        </div>
      {/if}
      <details>
        <summary>Agent tokens</summary>
        <ul data-testid="auth-token-list">
          {#each tokens as token (token.session_id)}
            <li>
              <span class="badge">{token.label ?? "Agent token"}</span>
              <span class="mono small muted">session: {token.session_id}</span>
              <span class="muted small">
                expires {expiryText(token)} · last used {lastUsed(token)}
              </span>
              <span class="badge {token.revoked_at === null ? "ok" : "error"}">
                {sessionStatusLabel(token)}
              </span>
              <button
                data-testid="auth-token-revoke"
                aria-label={`Revoke agent token ${revokeName(token)}`}
                onclick={() => requestRevoke(token)}
                disabled={token.revoked_at !== null || busy}
              >
                Revoke token
              </button>
            </li>
          {:else}
            <li class="muted">No agent tokens.</li>
          {/each}
        </ul>
      </details>
    </div>
    {/if}

    {#if section === "all"}
    <div class="card">
      <h3>Research profiles</h3>
      <ul>
        {#each account.profiles as profile (profile.profile_id)}
          <li><span class="mono">{profile.profile_id}</span> {profile.name}</li>
        {/each}
      </ul>
    </div>
    {/if}
  {:else if accountsDisabled}
    <div class="notice" role="status">
      No account is required on this deployment.
    </div>
  {:else if loading}
    <div class="notice" role="status">Loading account…</div>
  {:else}
    <div class="notice warn" role="status">
      The account could not be read. Check the connection and try again.
    </div>
    <button type="button" onclick={() => void load()}>Retry account read</button>
  {/if}
</section>

<ConfirmDialog
  open={revokeTarget !== null}
  title={revokeTitle}
  message={revokeMessage}
  confirmLabel={revokeTarget?.kind === "api" ? "Revoke token" : "Revoke session"}
  busy={revokeBusy || !mutable}
  error={revokeError}
  command={revokeTarget?.kind === "api" ? tokenRevokeSpec : sessionRevokeSpec}
  previewValues={{ session_id: revokeTarget?.session_id ?? "" }}
  onConfirm={() => void confirmRevoke()}
  onCancel={cancelRevoke}
  testId="account-revoke-confirm"
/>

<style>
  h3 { margin: 0; font-size: 0.95rem; }

  .eyebrow {
    font-size: var(--text-xs);
    letter-spacing: 0.08em;
    font-weight: 700;
    color: var(--muted);
  }

  .field {
    display: grid;
    gap: var(--space-1);
  }

  .preference {
    display: flex;
    gap: var(--space-3);
    align-items: baseline;
    flex-wrap: wrap;
  }
</style>
