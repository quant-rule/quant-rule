<script lang="ts">
  import { onMount } from "svelte";
  import { call, callVoid, errorText } from "./api";
  import { auth, logout } from "./auth.svelte";
  import { clear as clearProfiles } from "./profiles.svelte";
  import { clearProfileScope } from "./profileScope.svelte";
  import type {
    AccountView,
    CreatedToken,
    SessionList,
    SessionSummary,
  } from "./types";

  let account = $state<AccountView | null>(null);
  let sessions = $state<SessionSummary[]>([]);
  let tokens = $state<SessionSummary[]>([]);
  let tokenName = $state("");
  let tokenExpiryDays = $state<number | undefined>(90);
  let createdToken = $state<CreatedToken | null>(null);
  let error = $state<string | null>(null);
  let loading = $state(false);
  let saving = $state(false);
  let revision = 0;
  const view = $derived(auth());

  async function load(): Promise<void> {
    const at = ++revision;
    loading = true;
    error = null;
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
    name: keyof AccountView["preferences"],
    enabled: boolean,
  ): Promise<void> {
    if (account === null || saving) {
      return;
    }
    const at = ++revision;
    const previous = account;
    account = {
      ...account,
      preferences: { ...account.preferences, [name]: enabled },
    };
    saving = true;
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
      saving = false;
    }
  }

  async function createToken(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (tokenName.trim() === "" || saving) {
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
    const at = ++revision;
    saving = true;
    error = null;
    try {
      const body: { name: string; expires_in_days?: number } = {
        name: tokenName.trim(),
      };
      if (days !== undefined) {
        body.expires_in_days = days;
      }
      const created = await call<CreatedToken>("/auth/tokens", {
        method: "POST",
        body: JSON.stringify(body),
      });
      if (at !== revision) {
        return;
      }
      createdToken = created;
      tokenName = "";
      await load();
    } catch (failure) {
      if (at !== revision) {
        return;
      }
      error = errorText(failure);
    } finally {
      saving = false;
    }
  }

  async function revoke(session: SessionSummary): Promise<void> {
    if (saving) {
      return;
    }
    const at = ++revision;
    const path =
      session.kind === "api"
        ? `/auth/tokens/${encodeURIComponent(session.session_id)}`
        : `/auth/sessions/${encodeURIComponent(session.session_id)}`;
    saving = true;
    error = null;
    try {
      await callVoid(path, { method: "DELETE" });
      if (at !== revision) {
        return;
      }
      await load();
    } catch (failure) {
      if (at !== revision) {
        return;
      }
      error = errorText(failure);
    } finally {
      saving = false;
    }
  }

  async function signOut(): Promise<void> {
    const confirmed = await logout();
    if (!confirmed) {
      error = "sign-out was not confirmed; the session is still active. Try again.";
      return;
    }
    clearProfiles();
    clearProfileScope();
  }
</script>

<section class="stack" data-testid="account-show">
  <div class="row">
    <h2>Account</h2>
    <span class="badge" data-testid="auth-whoami">
      {view.session?.user.email ?? account?.user.email ?? "signed out"}
    </span>
    <button onclick={() => void load()} disabled={loading || saving}>Refresh</button>
    <button data-testid="auth-logout" onclick={() => void signOut()} disabled={saving}>Sign out</button>
  </div>

  {#if error}
    <div class="notice error" role="alert">{error}</div>
  {/if}

  {#if account}
    <div class="card">
      <div class="row">
        <strong>{account.user.email}</strong>
        <span class="muted small">user {account.user.user_id}</span>
        <span class="badge" data-testid="auth-status" data-field="mode" data-value={view.status?.mode ?? "unknown"}>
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
        Verified {account.user.email_verified_at ?? "not yet"}. This browser uses an
        HttpOnly session cookie; no token is stored in localStorage.
      </p>
    </div>

    <div class="card">
      <h3>Result emails</h3>
      <p class="muted small">
        The canonical run record stays on the server. These preferences only send a
        convenience copy.
      </p>
      <div class="stack" data-testid="account-notify">
        {#each [
          ["run_succeeded", "Run succeeded"],
          ["run_failed", "Run failed"],
          ["research_decided", "Research decision recorded"],
        ] as [key, label] (key)}
          <label class="row">
            <input
              type="checkbox"
              checked={account.preferences[key as keyof AccountView["preferences"]]}
              disabled={saving}
              onchange={(event) =>
                void setPreference(
                  key as keyof AccountView["preferences"],
                  (event.currentTarget as HTMLInputElement).checked,
                )}
            />
            <span>{label}</span>
          </label>
        {/each}
      </div>
    </div>

    <div class="card">
      <h3>Sessions</h3>
      <table data-testid="auth-session-list">
        <thead>
          <tr><th>Id</th><th>Kind</th><th>Label</th><th>Expires</th><th>Last used</th><th>Status</th><th></th></tr>
        </thead>
        <tbody>
          {#each sessions as session (session.session_id)}
            <tr>
              <td class="mono">{session.session_id}</td>
              <td>{session.kind}</td>
              <td>{session.label ?? "—"}</td>
              <td class="mono">{session.expires_at}</td>
              <td class="mono">{session.last_used_at ?? "never"}</td>
              <td>{session.revoked_at === null ? "active" : "revoked"}</td>
              <td>
                <button
                  data-testid="auth-session-revoke"
                  onclick={() => void revoke(session)}
                  disabled={session.revoked_at !== null || saving}
                >
                  Revoke
                </button>
              </td>
            </tr>
          {:else}
            <tr><td colspan="7" class="muted">No sessions.</td></tr>
          {/each}
        </tbody>
      </table>
      <p class="muted small">
        Agent tokens are listed here too. Create one for an agent that cannot read email.
      </p>
      <form class="row" data-testid="auth-token-create" onsubmit={(event) => void createToken(event)}>
        <input bind:value={tokenName} placeholder="agent name" aria-label="Agent token name" />
        <input
          type="number"
          min="1"
          max="365"
          bind:value={tokenExpiryDays}
          placeholder="90"
          aria-label="Expiry days"
        />
        <button type="submit" disabled={tokenName.trim() === "" || saving}>Create agent token</button>
      </form>
      {#if createdToken}
        <div class="notice warn">
          <strong>Copy this token now.</strong>
          <div class="mono break">{createdToken.token}</div>
          <div class="muted small">It is stored hashed and cannot be shown again.</div>
        </div>
      {/if}
      <details>
        <summary>Agent tokens</summary>
        <ul data-testid="auth-token-list">
          {#each tokens as token (token.session_id)}
            <li>
              <span class="mono">{token.session_id}</span>
              {token.label ?? "—"}
              <span class="muted small">last used {token.last_used_at ?? "never"}</span>
              <button
                data-testid="auth-token-revoke"
                onclick={() => void revoke(token)}
                disabled={token.revoked_at !== null || saving}
              >
                Revoke token
              </button>
            </li>
          {/each}
        </ul>
      </details>
    </div>

    <div class="card">
      <h3>Profiles</h3>
      <ul>
        {#each account.profiles as profile (profile.profile_id)}
          <li><span class="mono">{profile.profile_id}</span> {profile.name}</li>
        {/each}
      </ul>
    </div>
  {:else if loading}
    <div class="notice">Loading account…</div>
  {/if}
</section>

<style>
  .card {
    display: grid;
    gap: 0.7rem;
    padding: 0.9rem;
    border: 1px solid var(--line);
    border-radius: 10px;
    background: var(--panel);
  }

  h3 { margin: 0; font-size: 0.95rem; }
  .break { word-break: break-all; }
  input {
    font: inherit;
    color: inherit;
    background: #0d1219;
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.4rem 0.6rem;
  }
</style>
