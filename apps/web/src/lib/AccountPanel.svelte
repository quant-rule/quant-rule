<script lang="ts">
  import { onMount } from "svelte";
  import { call, callVoid, errorText } from "./api";
  import { auth, logout } from "./auth.svelte";
  import CommandPreview from "./CommandPreview.svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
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
  let now = $state(Date.now());
  let revision = 0;
  let { section = "all" }: { section?: "identity" | "sessions" | "notifications" | "all" } = $props();
  const view = $derived(auth());
  const busy = $derived(
    savingPreference !== null || creatingToken || signingOut || revokeBusy,
  );

  /** A single-user gateway has no account surface; say so instead of retrying. */
  const accountsDisabled = $derived(
    view.status !== null && view.status.mode !== "accounts",
  );

  async function load(): Promise<void> {
    const at = ++revision;
    loading = true;
    error = null;
    now = Date.now();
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
    if (account === null || busy) {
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
    if (tokenName.trim() === "" || busy) {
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
      error = "token.invalid: expiry must be between 1 and 365 days";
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
    if (busy) {
      return;
    }
    revokeError = null;
    revokeTarget = session;
  }

  async function confirmRevoke(): Promise<void> {
    const target = revokeTarget;
    if (target === null || revokeBusy) {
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
    if (busy) {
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
  }

  /** A session's expiry as a relative phrase, with the absolute instant below it. */
  function expiryText(session: SessionSummary): string {
    if (session.revoked_at !== null) {
      return "revoked";
    }
    const expires = Date.parse(session.expires_at);
    if (!Number.isFinite(expires)) {
      return session.expires_at;
    }
    const remaining = expires - now;
    if (remaining <= 0) {
      return "expired";
    }
    const minutes = Math.floor(remaining / 60_000);
    const days = Math.floor(minutes / 1_440);
    const hours = Math.floor((minutes % 1_440) / 60);
    if (days > 0) {
      return `in ${days} ${days === 1 ? "day" : "days"}${hours > 0 ? ` ${hours}h` : ""}`;
    }
    if (hours > 0) {
      return `in ${hours} ${hours === 1 ? "hour" : "hours"} ${minutes % 60}m`;
    }
    return `in ${Math.max(1, minutes)} min`;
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
    revokeTarget?.kind === "api" ? "Revoke this agent token?" : "Revoke this session?",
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
    <h2>{section === "identity"
        ? "Identity"
        : section === "sessions"
          ? "Sessions"
          : section === "notifications"
            ? "Notifications"
            : "Account"}</h2>
    <span class="badge" data-testid="auth-whoami">
      {view.session?.user.email ?? account?.user.email ?? "signed out"}
    </span>
    <button onclick={() => void load()} disabled={loading || busy}>
      {loading ? "Reading…" : "Refresh"}
    </button>
    <button data-testid="auth-logout" onclick={() => void signOut()} disabled={busy}>
      {signingOut ? "Signing out…" : "Sign out"}
    </button>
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
        <span class="muted small">user {account.user.user_id}</span>
        <span class="badge" data-testid="identity-default">default: {view.session?.default_profile ?? "—"}</span>
        <span class="badge info" data-testid="identity-active">active: {profiles().active}</span>
        <span
          class="badge"
          data-testid="auth-status"
          data-field="mode"
          data-value={view.status?.mode ?? "unknown"}
        >
          {view.status?.mode ?? "unknown"}
        </span>
        <span
          class="badge"
          data-testid="auth-status-registration"
          data-field="registration"
          data-value={view.status?.registration ?? "unknown"}
        >
          registration: {view.status?.registration ?? "unknown"}
        </span>
        <span
          class="badge"
          data-testid="auth-status-mail"
          data-field="mail"
          data-value={view.status?.mail_configured === true ? "configured" : "disabled"}
        >
          mail: {view.status?.mail_configured === true ? "configured" : "disabled"}
        </span>
      </div>
      <p class="muted small">
        Verified {account.user.email_verified_at ?? "not yet"}. This browser uses
        an HttpOnly session cookie; no token is stored in localStorage.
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
        <h3>Sessions</h3>
        <span class="muted small">
          Expiry is relative to this read; the UTC instant is below each phrase.
        </span>
      </div>
      <table data-testid="auth-session-list">
        <thead>
          <tr>
            <th>Id</th>
            <th>Kind</th>
            <th>Label</th>
            <th>Created</th>
            <th>Expires</th>
            <th>Last used</th>
            <th>Status</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {#each sessions as session (session.session_id)}
            <tr>
              <td class="mono">{session.session_id}</td>
              <td>{session.kind}</td>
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
                  <span class="muted xs">{session.expires_at}</span>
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
                  {session.revoked_at === null ? "active" : "revoked"}
                </span>
              </td>
              <td>
                <button
                  data-testid="auth-session-revoke"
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
      <p class="muted small">
        The gateway does not report which listed session is this browser, so no
        row is marked current. Check the creation and last-used times before
        revoking. Agent tokens are listed here too; create one for an agent that
        cannot read email.
      </p>
      <form
        class="row"
        data-testid="auth-token-create"
        onsubmit={(event) => void createToken(event)}
      >
        <input
          bind:value={tokenName}
          placeholder="agent name"
          aria-label="Agent token name"
          disabled={busy}
        />
        <input
          type="number"
          min="1"
          max="365"
          bind:value={tokenExpiryDays}
          placeholder="90"
          aria-label="Expiry days"
          disabled={busy}
        />
        <button
          type="submit"
          disabled={tokenName.trim() === "" || busy}
        >
          {creatingToken ? "Creating…" : "Create agent token"}
        </button>
      </form>
      <CommandPreview
        command={tokenCreateSpec}
        values={{
          name: tokenName.trim(),
          "expires-days": String(tokenExpiryDays),
        }}
      />
      {#if createdToken}
        <div class="notice warn" data-testid="auth-created-token">
          <strong>Copy this token now.</strong>
          <div>
            <CopyableId
              value={createdToken.token}
              label="one-time agent token"
              field="token"
              dataValue={jsonValue(createdToken.token)}
            />
          </div>
          <div class="muted small">
            It is stored hashed and cannot be shown again.
          </div>
        </div>
      {/if}
      <details>
        <summary>Agent tokens</summary>
        <ul data-testid="auth-token-list">
          {#each tokens as token (token.session_id)}
            <li>
              <span class="mono">{token.session_id}</span>
              {token.label ?? "—"}
              <span class="muted small">
                {expiryText(token)} · last used {lastUsed(token)}
              </span>
              <button
                data-testid="auth-token-revoke"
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
      <h3>Profiles</h3>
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
  busy={revokeBusy}
  error={revokeError}
  command={revokeTarget?.kind === "api" ? tokenRevokeSpec : sessionRevokeSpec}
  previewValues={{ session_id: revokeTarget?.session_id ?? "" }}
  onConfirm={() => void confirmRevoke()}
  onCancel={cancelRevoke}
  testId="account-revoke-confirm"
/>

<style>
  h3 { margin: 0; font-size: 0.95rem; }

  .preference {
    display: flex;
    gap: var(--space-3);
    align-items: baseline;
    flex-wrap: wrap;
  }
</style>
