<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import { auth } from "./auth.svelte";
  import ConnectionBadge from "./ConnectionBadge.svelte";
  import ConnectionRemedy from "./ConnectionRemedy.svelte";
  import { connection, forgetToken, refresh, useToken } from "./connection.svelte";
  import { connectionUsable } from "./connection";
  import CopyableId from "./CopyableId.svelte";
  import { CONTRACT_HASH } from "./generated/contract";
  import { jsonValue } from "./recordView";
  import RawJson from "./RawJson.svelte";
  import StatusBadge from "./StatusBadge.svelte";

  const view = $derived(connection());
  const account = $derived(auth());
  const accounts = $derived(account.status?.mode === "accounts");

  let token = $state("");
  let saving = $state(false);

  $effect(() => {
    // Clear the field as soon as the gateway accepts the connection, not
    // after the profile-scope reload finishes.
    if (connectionUsable(view.state)) {
      token = "";
    }
  });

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

  function healthTone(
    state: string | undefined,
  ): "ok" | "warn" | "error" | "neutral" {
    if (state === "healthy") return "ok";
    if (state === "degraded") return "warn";
    if (state === "down") return "error";
    return "neutral";
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Connection</h2>
    <PanelGuide panel="connection" />
    <ConnectionBadge state={view.state} testId="connection-state" />
    <button onclick={refresh} disabled={saving}>Refresh</button>
  </div>

  {#if view.error}
    <div class="notice error" role="alert">{view.error}</div>
  {/if}

  <ConnectionRemedy state={view.state} />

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
        disabled={saving}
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
          <td>
            {#if view.version.image_digest}
              <CopyableId
                value={view.version.image_digest}
                label="image digest"
                field="image_digest"
                dataValue={jsonValue(view.version.image_digest)}
              />
            {:else}
              <span class="mono" data-field="image_digest" data-value={jsonValue(null)}>unknown</span>
            {/if}
          </td>
        </tr>
        <tr>
          <th>Client contract</th>
          <td>
            {#if view.version.client_contract}
              <CopyableId
                value={view.version.client_contract}
                label="client contract hash"
                field="client_contract"
                dataValue={jsonValue(view.version.client_contract)}
              />
            {:else}
              <span class="mono" data-field="client_contract" data-value={jsonValue(null)}>none</span>
            {/if}
          </td>
        </tr>
        <tr>
          <th>Client contract expected</th>
          <td>
            <CopyableId
              value={CONTRACT_HASH}
              label="expected client contract hash"
              field="client_contract_expected"
              dataValue={jsonValue(CONTRACT_HASH)}
            />
          </td>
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
    <section class="stack" data-testid="health-report">
      <h3>Health</h3>
      <table>
        <thead>
          <tr><th>Service</th><th>State</th><th>Detail</th></tr>
        </thead>
        <tbody>
          {#if view.health.services.length === 0}
            <tr>
              <td class="mono" data-field="services.name" data-value={jsonValue("gateway")}>gateway</td>
              <td>
                <span
                  data-field="services.state"
                  data-value={jsonValue(view.health.state)}
                >
                  <StatusBadge status={view.health.state} tone={healthTone(view.health.state)} />
                </span>
              </td>
              <td class="muted">The report names no dependent services.</td>
            </tr>
          {:else}
            {#each view.health.services as service (service.name)}
              <tr>
                <td class="mono" data-field="services.name" data-value={jsonValue(service.name)}>{service.name}</td>
                <td>
                  <span
                    data-field="services.state"
                    data-value={jsonValue(service.state)}
                  >
                    <StatusBadge status={service.state} tone={healthTone(service.state)} />
                  </span>
                </td>
                <td class="muted" data-field="services.detail" data-value={jsonValue(service.detail)}>{service.detail ?? ""}</td>
              </tr>
            {/each}
          {/if}
        </tbody>
      </table>
      <div class="row">
        <span class="badge" data-field="queue_depth" data-value={jsonValue(view.health.queue_depth)}>
          Queue depth: {view.health.queue_depth}
          {view.health.queue_depth === 1 ? "job" : "jobs"}
        </span>
        <span class="badge" data-field="workers" data-value={jsonValue(view.health.workers)}>
          Workers: {view.health.workers}
          {view.health.workers === 1 ? "worker process" : "worker processes"}
        </span>
      </div>
      <p class="muted small">
        Queue depth counts jobs waiting for a worker. Workers counts the worker
        processes reporting health.
      </p>
      <RawJson value={view.health} label="Raw health report" testId="health-raw" />
    </section>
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
    border-radius: var(--radius-2);
    padding: 0.4rem 0.6rem;
    width: min(18rem, 100%);
    min-width: 0;
  }
</style>
