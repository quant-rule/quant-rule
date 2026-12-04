<script lang="ts">
  import { auth } from "./auth.svelte";
  import { connection, forgetToken, refresh, useToken } from "./connection.svelte";
  import { CONTRACT_HASH } from "./generated/contract";
  import { jsonValue } from "./recordView";
  import RawJson from "./RawJson.svelte";

  const view = $derived(connection());
  const account = $derived(auth());
  const accounts = $derived(account.status?.mode === "accounts");

  let token = $state("");
  let saving = $state(false);

  const label = $derived(
    view.state === "connected"
      ? "connected"
      : view.state === "degraded"
        ? "degraded"
        : view.state === "mismatch"
          ? "version mismatch"
          : view.state === "contract_mismatch"
            ? "contract mismatch"
            : view.state === "unreachable"
              ? "unreachable"
              : view.state === "unauthorized"
                ? "token required"
                : "unknown",
  );

  const klass = $derived(
    view.state === "connected"
      ? "ok"
      : view.state === "degraded"
        ? "warn"
        : view.state === "mismatch" ||
            view.state === "contract_mismatch" ||
            view.state === "unreachable" ||
            view.state === "unauthorized"
          ? "error"
          : "",
  );

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (token.trim() === "" || saving) {
      return;
    }
    saving = true;
    const accepted = await useToken(token);
    saving = false;
    if (accepted) {
      token = "";
    }
  }

  async function forget(): Promise<void> {
    saving = true;
    await forgetToken();
    saving = false;
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Connection</h2>
    <span class="badge {klass}" data-testid="connection-state" data-field="state" data-value={jsonValue(view.state)}>{label}</span>
    <button onclick={refresh} disabled={saving}>Refresh</button>
  </div>

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  {#if accounts}
    <div class="card">
      <strong>{account.session?.user.email ?? "Not signed in"}</strong>
      <span class="muted small">
        Account mode uses an HttpOnly session cookie. Sign in or manage sessions on
        the Account screen.
      </span>
    </div>
  {:else}
    <form class="row" onsubmit={(event) => void save(event)}>
      <input
        type="password"
        bind:value={token}
        placeholder={view.tokenStored ? "Token stored; enter a new one" : "Bearer token"}
        aria-label="Gateway bearer token"
        autocomplete="off"
        spellcheck="false"
      />
      <button type="submit" disabled={token.trim() === "" || saving}>Use token</button>
      {#if view.tokenStored}
        <button type="button" onclick={() => void forget()} disabled={saving}>
          Forget token
        </button>
      {/if}
    </form>
    <p class="muted small">
      Stored in this browser only. Every API call sends it as
      <span class="mono">Authorization: Bearer</span>; it never enters the URL or
      the build.
    </p>
  {/if}

  {#if view.version}
    <table data-testid="version-report">
      <tbody>
        <tr>
          <th>Product</th>
          <td class="mono" data-field="product" data-value={jsonValue(view.version.product)}>{view.version.product}</td>
        </tr>
        <tr>
          <th>API</th>
          <td class="mono" data-field="api" data-value={jsonValue(view.version.api)}>{view.version.api}</td>
        </tr>
        <tr>
          <th>Image digest</th>
          <td class="mono" data-field="image_digest" data-value={jsonValue(view.version.image_digest ?? null)}>{view.version.image_digest ?? "unknown"}</td>
        </tr>
        <tr>
          <th>Client contract</th>
          <td class="mono" data-field="client_contract" data-value={jsonValue(view.version.client_contract ?? null)}>
            {view.version.client_contract ?? "none"}
          </td>
        </tr>
        <tr>
          <th>Client contract expected</th>
          <td class="mono" data-field="client_contract_expected" data-value={jsonValue(CONTRACT_HASH)}>{CONTRACT_HASH}</td>
        </tr>
      </tbody>
    </table>
    <table
      data-testid="contract-table"
      data-field="contracts"
      data-value={jsonValue(view.version.contracts)}
    >
      <thead>
        <tr><th>Contract</th><th>Version</th></tr>
      </thead>
      <tbody>
        {#each view.version.contracts as [name, version] (name)}
          <tr>
            <td class="mono" data-field="contracts.name" data-value={jsonValue(name)}>{name}</td>
            <td class="mono" data-field="contracts.version" data-value={jsonValue(version)}>{version}</td>
          </tr>
        {:else}
          <tr><td colspan="2" class="muted">No contracts reported.</td></tr>
        {/each}
      </tbody>
    </table>
    <RawJson value={view.version} label="Raw version report" testId="version-raw" />
  {/if}

  {#if view.health}
    <table data-testid="health-report">
      <thead>
        <tr><th>Service</th><th>State</th><th>Detail</th></tr>
      </thead>
      <tbody>
        {#each view.health.services as service (service.name)}
          <tr>
            <td class="mono" data-field="services.name" data-value={jsonValue(service.name)}>{service.name}</td>
            <td data-field="services.state" data-value={jsonValue(service.state)}>{service.state}</td>
            <td class="muted" data-field="services.detail" data-value={jsonValue(service.detail)}>{service.detail ?? ""}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="muted small">
      Queue depth {view.health.queue_depth}, workers {view.health.workers}.
    </p>
    <RawJson value={view.health} label="Raw health report" testId="health-raw" />
  {/if}
</section>

<style>
  section { max-width: 60rem; }

  form { flex-wrap: wrap; }

  input {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.4rem 0.6rem;
    min-width: 18rem;
  }
</style>
