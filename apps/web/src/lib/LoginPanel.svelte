<script lang="ts">
  import { onMount, tick } from "svelte";
  import { auth, clearError, request, verify } from "./auth.svelte";
  import CommandPreview from "./CommandPreview.svelte";
  import { requireCommand } from "./screens";

  let { onSignedIn = () => {} }: { onSignedIn?: () => void } = $props();

  const loginSpec = requireCommand("auth.login");
  const verifySpec = requireCommand("auth.verify");
  const GENERIC_NOTICE =
    "If this address can be used, you'll receive a sign-in link and verification code.";

  let email = $state("");
  let code = $state("");
  let sent = $state(false);
  let linkToken = $state("");
  let busyAction = $state<"send" | "resend" | "verify" | "link" | null>(null);
  let emailInput = $state<HTMLInputElement | undefined>(undefined);
  let codeInput = $state<HTMLInputElement | undefined>(undefined);
  let linkButton = $state<HTMLButtonElement | undefined>(undefined);
  const view = $derived(auth());
  const busy = $derived(busyAction !== null);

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
      void tick().then(() => linkButton?.focus());
    } else {
      void tick().then(() => emailInput?.focus());
    }
  });

  async function confirmLink(): Promise<void> {
    if (linkToken === "") {
      return;
    }
    await complete({ token: linkToken }, "link");
  }

  function useCode(): void {
    linkToken = "";
    history.replaceState(null, "", window.location.pathname);
    void tick().then(() => emailInput?.focus());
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
    busyAction = "send";
    clearError();
    const accepted = await request(email);
    busyAction = null;
    if (accepted) {
      sent = true;
      await tick();
      codeInput?.focus();
    }
  }

  async function resend(): Promise<void> {
    if (email.trim() === "" || busy) {
      return;
    }
    busyAction = "resend";
    clearError();
    const accepted = await request(email);
    busyAction = null;
    if (accepted) {
      sent = true;
      code = "";
      await tick();
      codeInput?.focus();
    }
  }

  async function changeEmail(): Promise<void> {
    sent = false;
    code = "";
    clearError();
    await tick();
    emailInput?.focus();
  }

  async function complete(
    input: { token?: string; code?: string; email?: string },
    action: "verify" | "link",
  ): Promise<boolean> {
    if (busy) {
      return false;
    }
    busyAction = action;
    clearError();
    const accepted = await verify(input);
    busyAction = null;
    if (accepted) {
      if (linkToken !== "") {
        history.replaceState(null, "", window.location.pathname);
      }
      onSignedIn();
    }
    return accepted;
  }

  async function submitCode(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (code.trim() === "" || busy) {
      return;
    }
    const accepted = await complete(
      { code: code.trim(), email: email.trim() },
      "verify",
    );
    if (accepted) {
      code = "";
    }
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
        <div class="muted small">Research workspace</div>
      </div>
    </div>

    {#if view.error}
      <div class="notice error" role="alert" data-testid="auth-error">
        {view.error}
      </div>
    {/if}

    {#if view.status === null}
      <div class="stack auth-step">
        <div class="notice warn" role="status">
          The gateway did not report an authentication mode. Sign-in cannot
          start until the gateway answers.
        </div>
        <p class="muted small">
          Check the gateway process and the network path, then open Connection to
          read the version and health report.
        </p>
        <button type="button" onclick={openConnection}>Open Connection</button>
      </div>
    {:else if view.status.mode !== "accounts"}
      <div class="stack auth-step">
        <div class="notice" role="status">
          This gateway is in <span class="mono">{view.status.mode}</span> mode, not
          accounts mode. Email sign-in is not required.
        </div>
        <p class="muted small">
          Connection holds the bearer-token field for token mode and the gateway
          identity for every mode.
        </p>
        <button type="button" onclick={openConnection}>Open Connection</button>
      </div>
    {:else if linkToken !== "" && busy}
      <div class="stack auth-step">
        <div class="notice" role="status" aria-live="polite">
          Completing the sign-in link…
        </div>
      </div>
    {:else if linkToken !== ""}
      <section class="stack auth-step">
        <div
          class="stack tight"
          data-testid="auth-link-confirm"
          role="status"
          aria-live="polite"
        >
          <h2>Sign-in link ready</h2>
          <p>Use this link only if you requested sign-in in this browser.</p>
        </div>
        <button
          bind:this={linkButton}
          type="button"
          disabled={busy}
          onclick={() => void confirmLink()}
        >
          Continue with link
        </button>
        <button type="button" class="link" disabled={busy} onclick={useCode}>
          Use verification code instead
        </button>
      </section>
    {:else if view.status.mail_configured === false}
      <div class="notice warn" role="alert">
        This gateway reports no mail transport, so a sign-in link or code cannot
        be delivered. Ask the operator to configure the gateway mail settings,
        then reload this page.
      </div>
    {:else if !sent}
      <form
        class="stack auth-step"
        data-testid="auth-login"
        onsubmit={(event) => void send(event)}
      >
        <div class="stack tight">
          <p class="step-label">STEP 1 OF 2</p>
          <h2>Sign in</h2>
          <p class="muted">Access your research workspace using your email.</p>
        </div>
        <label class="field">
          <span class="muted small">Your email address</span>
          <input
            bind:this={emailInput}
            type="email"
            bind:value={email}
            placeholder="you@example.com"
            aria-label="Your email address"
            autocomplete="email"
            required
            disabled={busy}
          />
        </label>
        <p class="muted small">
          We'll send a one-time sign-in link and an 8-character verification
          code. No password required.
        </p>
        <button type="submit" disabled={busy || email.trim() === ""}>
          {busyAction === "send"
            ? "Sending sign-in email…"
            : "Send sign-in email"}
        </button>
        <CommandPreview
          command={loginSpec}
          values={{ email: email.trim() }}
          label="CLI equivalent · Show command"
          collapsible
          defaultOpen={false}
        />
      </form>
    {:else}
      <section class="stack auth-step" data-testid="auth-verify-area">
        <div class="stack tight">
          <h2>Check your email</h2>
          <div
            class="notice info"
            role="status"
            aria-live="polite"
            data-testid="auth-generic-notice"
          >
            {GENERIC_NOTICE}
          </div>
          <p class="step-label">STEP 2 OF 2</p>
        </div>
        <p id="sign-in-code-hint" class="muted small">
          Enter the 8-character code from the email. The dash is optional.
        </p>
        <form
          class="stack"
          data-testid="auth-verify"
          onsubmit={(event) => void submitCode(event)}
        >
          <label class="field">
            <span class="muted small">Verification code</span>
            <input
              bind:this={codeInput}
              bind:value={code}
              placeholder="ABCD-EFGH"
              aria-label="Verification code"
              aria-describedby="sign-in-code-hint"
              autocomplete="one-time-code"
              autocapitalize="characters"
              spellcheck="false"
              class="mono"
              disabled={busy}
            />
          </label>
          <button type="submit" disabled={busy || code.trim() === ""}>
            {busyAction === "verify" ? "Verifying…" : "Verify and sign in"}
          </button>
        </form>
        <CommandPreview
          command={verifySpec}
          values={{ code: code.trim() }}
          label="CLI equivalent"
          collapsible
          defaultOpen={false}
        />
        <p class="link-hint muted small">
          You can also use the sign-in link received by email.
        </p>
        <div class="row">
          <button
            type="button"
            data-testid="auth-resend"
            disabled={busy || email.trim() === ""}
            onclick={() => void resend()}
          >
            {busyAction === "resend" ? "Resending email…" : "Resend email"}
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
      </section>
    {/if}

    <details class="security-info">
      <summary>About this sign-in</summary>
      <p class="muted small">
        The browser keeps your session in an HttpOnly cookie. No token is stored
        in this browser. One-time links and codes expire and can be used once.
      </p>
    </details>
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
    width: min(32rem, 100%);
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

  .auth-step {
    gap: var(--space-4);
  }

  .auth-step h2 {
    margin: 0;
  }

  .auth-step p {
    margin: 0;
  }

  .step-label {
    font-size: var(--text-xs);
    letter-spacing: 0.08em;
    font-weight: 700;
    color: var(--muted);
  }

  .field {
    display: grid;
    gap: var(--space-1);
  }

  .link-hint {
    margin: 0;
  }

  .security-info summary {
    cursor: pointer;
    color: var(--muted);
    font-size: var(--text-xs);
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }

  .security-info p {
    margin: var(--space-2) 0 0 0;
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
