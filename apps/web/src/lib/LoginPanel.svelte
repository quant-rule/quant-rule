<script lang="ts">
  import { onMount } from "svelte";
  import { auth, request, verify } from "./auth.svelte";

  let { onSignedIn = () => {} }: { onSignedIn?: () => void } = $props();

  let email = $state("");
  let code = $state("");
  let sent = $state(false);
  let linkToken = $state("");
  let busy = $state(false);
  const view = $derived(auth());

  onMount(() => {
    // The email link carries the token in the fragment so a mailbox scanner
    // that prefetches the page cannot consume it.
    const hash = window.location.hash;
    const token = hash.startsWith("#token=") ? hash.slice("#token=".length) : "";
    if (token !== "") {
      // Ask before consuming the one-time token. A mailbox scanner that
      // prefetches the page must not sign this browser into the link owner's
      // account; the reader confirms that the link is theirs.
      linkToken = token;
    }
  });

  async function confirmLink(): Promise<void> {
    if (linkToken === "") {
      return;
    }
    await complete({ token: linkToken });
  }

  function useCode(): void {
    linkToken = "";
    history.replaceState(null, "", window.location.pathname);
  }

  async function send(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (email.trim() === "" || busy) {
      return;
    }
    busy = true;
    const accepted = await request(email);
    busy = false;
    if (accepted) {
      sent = true;
    }
  }

  async function complete(input: { token?: string; code?: string; email?: string }): Promise<void> {
    if (busy) {
      return;
    }
    busy = true;
    const accepted = await verify(input);
    busy = false;
    if (accepted) {
      if (linkToken !== "") {
        history.replaceState(null, "", window.location.pathname);
      }
      onSignedIn();
    }
  }

  async function submitCode(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (code.trim() === "" || busy) {
      return;
    }
    await complete({ code: code.trim(), email: email.trim() });
    code = "";
  }
</script>

<main class="login" data-testid="auth-status" data-field="mode" data-value={view.status?.mode ?? "unknown"}>
  <section class="card">
    <div class="brand">
      <div class="mark">Q</div>
      <div>
        <strong>Quant Rule</strong>
        <div class="muted small">Email sign-in · no password</div>
      </div>
    </div>

    {#if view.error}
      <div class="notice error" role="alert" data-testid="auth-error">{view.error}</div>
    {/if}

    {#if view.status?.mode !== "accounts"}
      <div class="notice">
        This gateway is not in accounts mode. Reload the connection screen to continue.
      </div>
    {:else if linkToken !== "" && busy}
      <div class="notice">Completing the sign-in link…</div>
    {:else if linkToken !== ""}
      <div class="notice" data-testid="auth-link-confirm">
        A sign-in link is ready. Continue only if you requested it in this browser.
      </div>
      <button type="button" disabled={busy} onclick={() => void confirmLink()}>
        Continue with link
      </button>
      <button type="button" class="link" disabled={busy} onclick={useCode}>
        Use a code instead
      </button>
    {:else}
      <form class="stack" data-testid="auth-login" onsubmit={(event) => void send(event)}>
        <label>
          <span class="muted small">Email</span>
          <input
            type="email"
            bind:value={email}
            placeholder="you@example.com"
            aria-label="Email address"
            autocomplete="email"
            required
            disabled={busy}
          />
        </label>
        <button type="submit" disabled={busy || email.trim() === ""}>
          Send sign-in link
        </button>
      </form>

      {#if sent}
        <p class="muted small">
          If that address can be used, a link and code were sent. Open the link in this
          browser, or type the code below.
        </p>
        <form class="row" data-testid="auth-verify" onsubmit={(event) => void submitCode(event)}>
          <input
            bind:value={code}
            placeholder="ABCD-EFGH"
            aria-label="Sign-in code"
            autocomplete="one-time-code"
            spellcheck="false"
            class="mono"
            disabled={busy}
          />
          <button type="submit" disabled={busy || code.trim() === ""}>Sign in</button>
        </form>
      {/if}
    {/if}

    <p class="muted small">
      The session is an HttpOnly cookie. The browser does not store a token.
    </p>
  </section>
</main>

<style>
  .login {
    min-height: 100vh;
    display: grid;
    place-items: center;
    padding: 1.5rem;
  }

  .card {
    width: min(30rem, 100%);
    display: grid;
    gap: 1rem;
    padding: 1.4rem;
    background: #11161e;
    border: 1px solid var(--line);
    border-radius: 14px;
  }

  .brand {
    display: flex;
    gap: 0.65rem;
    align-items: center;
  }

  .mark {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    background: linear-gradient(135deg, var(--accent), var(--accent-2));
    color: #06211d;
    display: grid;
    place-items: center;
    font-weight: 800;
  }

  input {
    width: 100%;
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 0.55rem 0.7rem;
  }

  label { display: grid; gap: 0.25rem; }

  button.link {
    background: none;
    border: none;
    color: var(--accent);
    padding: 0;
    font: inherit;
    cursor: pointer;
    justify-self: start;
  }
</style>
