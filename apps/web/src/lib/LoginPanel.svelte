<script lang="ts">
  import { onMount, tick } from "svelte";
  import { auth, clearError, request, verify } from "./auth.svelte";
  import CommandPreview from "./CommandPreview.svelte";
  import { requireCommand } from "./screens";

  let { onSignedIn = () => {} }: { onSignedIn?: () => void } = $props();

  const loginSpec = requireCommand("auth.login");
  const verifySpec = requireCommand("auth.verify");

  let email = $state("");
  let code = $state("");
  let sent = $state(false);
  let linkToken = $state("");
  let busy = $state(false);
  let notice = $state("");
  let emailInput = $state<HTMLInputElement | undefined>(undefined);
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

  /**
   * Leave a non-accounts login surface for the app shell.
   *
   * The login screen only owns email sign-in. In open or token mode the shell
   * owns Connection (and the bearer-token field), so a hash move alone would
   * leave this surface mounted. Reload so the boot path selects the mode that
   * the gateway actually reported.
   */
  function openConnection(): void {
    window.location.hash = "#/connection";
    window.location.reload();
  }

  async function send(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (email.trim() === "" || busy) {
      return;
    }
    busy = true;
    notice = "";
    clearError();
    const accepted = await request(email);
    busy = false;
    if (accepted) {
      sent = true;
      notice = `If ${email.trim()} can be used, a sign-in link and a code were sent. Check that inbox.`;
    }
  }

  async function resend(): Promise<void> {
    if (email.trim() === "" || busy) {
      return;
    }
    busy = true;
    notice = "";
    clearError();
    const accepted = await request(email);
    busy = false;
    if (accepted) {
      sent = true;
      code = "";
      notice = `A new sign-in link and code were requested for ${email.trim()}. Check that inbox; the earlier code may stop working.`;
    }
  }

  async function changeEmail(): Promise<void> {
    sent = false;
    code = "";
    notice = "";
    clearError();
    await tick();
    emailInput?.focus();
  }

  async function complete(input: {
    token?: string;
    code?: string;
    email?: string;
  }): Promise<void> {
    if (busy) {
      return;
    }
    busy = true;
    notice = "";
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

<main
  class="login"
  data-testid="auth-status"
  data-field="mode"
  data-value={view.status?.mode ?? "unknown"}
>
  <section class="card login">
    <div class="brand">
      <div class="mark">Q</div>
      <div>
        <strong>Quant Rule</strong>
        <div class="muted small">Email sign-in · no password</div>
      </div>
    </div>

    {#if view.error}
      <div class="notice error" role="alert" data-testid="auth-error">
        {view.error}
      </div>
    {/if}

    {#if view.status === null}
      <div class="notice warn" role="status">
        The gateway did not report an authentication mode. Sign-in cannot start
        until the gateway answers.
      </div>
      <p class="muted small">
        Check the gateway process and the network path, then open Connection to
        read the version and health report.
      </p>
      <button type="button" onclick={openConnection}>Open Connection</button>
    {:else if view.status.mode !== "accounts"}
      <div class="notice" role="status">
        This gateway is in <span class="mono">{view.status.mode}</span> mode, not
        accounts mode. Email sign-in is not required.
      </div>
      <p class="muted small">
        Connection holds the bearer-token field for token mode and the gateway
        identity for every mode.
      </p>
      <button type="button" onclick={openConnection}>Open Connection</button>
    {:else if linkToken !== "" && busy}
      <div class="notice" role="status" aria-live="polite">
        Completing the sign-in link…
      </div>
    {:else if linkToken !== ""}
      <div
        class="notice"
        data-testid="auth-link-confirm"
        role="status"
        aria-live="polite"
      >
        A sign-in link is ready. Continue only if you requested it in this
        browser.
      </div>
      <button type="button" disabled={busy} onclick={() => void confirmLink()}>
        Continue with link
      </button>
      <button type="button" class="link" disabled={busy} onclick={useCode}>
        Use a code instead
      </button>
    {:else if view.status.mail_configured === false}
      <div class="notice warn" role="alert">
        This gateway reports no mail transport, so a sign-in link or code cannot
        be delivered. Ask the operator to configure the gateway mail settings,
        then reload this page.
      </div>
    {:else}
      <form
        class="stack"
        data-testid="auth-login"
        onsubmit={(event) => void send(event)}
      >
        <label>
          <span class="muted small">Email</span>
          <input
            bind:this={emailInput}
            type="email"
            bind:value={email}
            placeholder="you@example.com"
            aria-label="Email address"
            autocomplete="email"
            required
            disabled={busy || sent}
          />
        </label>
        <CommandPreview command={loginSpec} values={{ email: email.trim() }} />
        {#if !sent}
          <button type="submit" disabled={busy || email.trim() === ""}>
            Send sign-in link
          </button>
        {/if}
      </form>

      {#if notice}
        <div class="notice info" role="status" aria-live="polite">
          {notice}
        </div>
      {/if}

      {#if sent}
        <div class="stack" data-testid="auth-verify-area">
          <p class="muted small">
            The code is eight letters or digits from the email. The dash is
            optional, so <span class="mono">ABCD-EFGH</span> and
            <span class="mono">ABCDEFGH</span> both work.
          </p>
          <form
            class="row"
            data-testid="auth-verify"
            onsubmit={(event) => void submitCode(event)}
          >
            <input
              bind:value={code}
              placeholder="ABCD-EFGH"
              aria-label="Sign-in code"
              aria-describedby="sign-in-code-hint"
              autocomplete="one-time-code"
              autocapitalize="characters"
              spellcheck="false"
              class="mono"
              disabled={busy}
            />
            <button type="submit" disabled={busy || code.trim() === ""}>
              Sign in
            </button>
          </form>
          <CommandPreview command={verifySpec} values={{ code: code.trim() }} />
          <span id="sign-in-code-hint" class="visually-hidden">
            Eight letters or digits; the dash is optional.
          </span>
          <div class="row">
            <button
              type="button"
              data-testid="auth-resend"
              disabled={busy || email.trim() === ""}
              onclick={() => void resend()}
            >
              Resend link and code
            </button>
            <button
              type="button"
              data-testid="auth-change-email"
              disabled={busy}
              onclick={() => void changeEmail()}
            >
              Change email
            </button>
          </div>
        </div>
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

  .card.login {
    width: min(30rem, 100%);
    padding: var(--space-6);
  }

  .brand {
    display: flex;
    gap: 0.65rem;
    align-items: center;
  }

  .mark {
    width: 34px;
    height: 34px;
    border-radius: var(--radius-2);
    background: var(--accent);
    color: var(--on-accent);
    display: grid;
    place-items: center;
    font-weight: 800;
  }

  label {
    display: grid;
    gap: var(--space-1);
  }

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
