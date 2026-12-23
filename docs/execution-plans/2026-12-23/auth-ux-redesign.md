# Authentication UX Redesign — Component-Level Implementation Specification and Execution Plan

- Date: 2026-12-23 (UTC)
- Status: In Review
- Claim type: Problem Claim
- Workflow: [Requirements and Design](../../workflows/requirements-design.md), [Execution Plan](../../workflows/execution-plan.md), [Change Scope](../../workflows/change-scope.md)
- Diagnosis: [ASSESS-2026-12-23-02](../../assessments/2026-12-23/diagnosis/ASSESS-2026-12-23-02.md)
- Assessment dossier: [ASSESS-2026-12-23-02](../../assessments/2026-12-23/dossier/ASSESS-2026-12-23-02.md)
- Snapshot baseline: `f0c62d4d5c0e5591dd5825c769f48e65e3299af7` (release `v2.4.1`; merged on `main` as `56a14735`)
- AI log: [auth-ux-redesign.md](../../ai-transparency-log/2026-12-23/auth-ux-redesign.md)
- Quant validation: not required — presentation, copy, layout, accessibility, test, and documentation changes only; no model, strategy, execution, portfolio, analytics, canonical digest, or evidence computing changes.
- Human approval: 2026-12-23 UTC instructions `aproved proceeed` approved triage, approved this component-level specification and local implementation, then approved the implemented result for local commit and merge. Push (remote), pull request, release, and remote cleanup remain separately gated.

## 1. Intent

Implement the `ASSESS-2026-12-23-02` diagnosis recommendation without changing QuantRule's authentication architecture or model. The redesign makes passwordless sign-in and account security understandable to a human researcher while keeping every capability reachable from the command shell and keeping the generated contract authoritative.

The four non-negotiable principles are:

1. **Passwordless only.** Email sign-in, one-time link, and verification code. No password field, password recovery, or password-reset screen.
2. **CLI/GUI parity.** Every governed authentication capability stays available through both clients; `CommandPreview` and the shared contract remain.
3. **One source of truth.** `contracts/client-surface.json` remains authoritative. The GUI adds no independent authentication behavior, defaults, validation, or error meanings.
4. **Security remains invisible but effective.** Session handling, token storage, rate limits, confirmation steps, enumeration resistance, and stable error codes do not weaken.

This plan is the component-level deliverable requested by the diagnosis: exact copy, component hierarchy, state transitions, CLI equivalents, test requirements, phased delivery, and the reviewer verification table.

## 2. Current state

The frozen dossier and current source show the following baseline:

- `LoginPanel.svelte` is a single 333-line screen. The email form uses the subtitle `Email sign-in · no password`, the label `Email`, the submit button `Send sign-in link`, a prominent non-collapsible `CommandPreview`, and a bottom-only cookie note. The verification step is an extension of the first form. The notice includes the typed address. The link-confirmation step, mail-unavailable notice, gateway-mode notice, and error alert exist and must remain functionally intact.
- `ProfileHubPanel.svelte` is a 41-line four-tab hub (`Identity`, `Research profiles`, `Sessions`, `Notifications`) delegating to `AccountPanel.svelte` and `ProfilesPanel.svelte`.
- `AccountPanel.svelte` (565 lines) renders identity badges, notification preferences, a session table containing browser, CLI, and API rows together, an agent-token create form, the one-time token warning, and an `Agent tokens` disclosure. Session kinds and raw session ids are exposed as raw values. There is no `is_current` field; the UI correctly does not mark a current browser session.
- `App.svelte` exposes account-menu items `Identity` and `Sessions` and `Sign out`; account mode uses an `HttpOnly` cookie and clears the token from browser storage. `ProfileSwitcher.svelte`, `ProfilesPanel.svelte`, and `ConnectionPanel.svelte` own profile selection, research-profile administration, and token-mode connection state respectively.
- At snapshot `f0c62d4d`, `contract check` reports `111 commands, 161 views, 50 errors`; the account/profiles surface is 15 commands (`auth.*` ten, `account.*` two, `profile.*` three). `screens.ts` binds every command to a component and test id; `contractBinding.test.ts` requires each bound component file to contain its `data-testid` string.
- Baseline verification in the dossier: gateway account/auth tests 40 passed / 0 failed / 3 ignored (Postgres); shell auth/token/parity tests 31 passed; web `svelte-check` 0 errors/0 warnings; 364 web unit tests passed; 42 Chromium auth/token/profile/connection e2e tests passed. The screenshot atlas used fixtures; the live Mailpit accounts suite was not run and remains a verification boundary.

## 3. Scope

### 3.1 Included (this plan)

- **Phase 1 — Passwordless login UX** in `apps/web/src/lib/LoginPanel.svelte` (and `CommandPreview.svelte` if a collapsed-by-default mode is added):
  - Two-step email → verification layout with step indicator and exact copy in section 5.
  - Clear explanation of the two passwordless methods and enumeration-resistant generic notice.
  - Expandable `CLI equivalent` command preview using the existing generated `CommandPreview`.
  - Improved magic-link confirmation copy and action hierarchy; explicit confirmation remains mandatory.
  - Improved error presentation preserving stable codes and messages; improved disabled/busy labels.
  - Security information disclosure replacing the bottom technical sentence; no removed security behavior.
  - Mobile, keyboard, focus, and screen-reader improvements.
- **Phase 2 — Account and security UX** in `ProfileHubPanel.svelte`, `AccountPanel.svelte`, `ProfilesPanel.svelte`, and `App.svelte`:
  - Reorganize the Profile hub presentation around `Account`, `Sessions`, `Agent access`, `Notifications`, and `Research profiles`.
  - Human-readable session kind labels and column labels; raw session ids remain available as secondary details; no invented `Current` badge.
  - Separate browser/CLI session presentation from agent-token presentation while retaining all test ids and commands.
  - Clearer agent-token form labels, default expiry explanation, one-time warning, and prominent copy action; token remains non-recoverable and revocable.
  - Account identity shows verified state and safe cookie explanation; research profiles remain a separate organizational concept.
  - Update account menu labels and their tests; preserve `user-chip`, `user-menu`, `user-signout`, and all contract-bound test ids.
- **Documentation, tests, and evidence** for Phases 1–2: `docs/design.md`, `docs/manual/10-gui-reference.md`, `docs/manual/17-accounts.md`, `README.md` only where user-facing copy changes, Playwright/unit/visual tests, and a new verification/evidence record. A new screenshot atlas may be added after implementation without rewriting the frozen `ASSESS-2026-12-23-02` dossier.
- A proposed Phase 3 CLI specification in section 8 only; **not implemented under this plan**.

### 3.2 Explicitly excluded

- No change to `contracts/client-surface.json`, generated contract files, command names, arguments, routes, response views, error catalog, HTTP API, gateway auth routes, session storage, token hashing, rate limits, cookies, CSRF/Origin checks, TTLs, or retention.
- No password, password recovery, password reset, password field, or password copy anywhere.
- No new authentication provider, passkey/TOTP, OAuth, SSO, email-change, account-deletion, sharing, or multi-tenancy capability.
- No new server field such as `is_current`; no invented current-session badge. A future `is_current` field requires a separate Requirements & Design and contract-change decision.
- No change to the session table's ability to list every session or to revoke a browser, CLI, or agent session; no removal of the one-time token display or revocation.
- No change to the magic-link fragment handling, no auto-consume of a link on page load, no removal of confirmation.
- No change to the CLI `auth verify <code>` form or interactive input in Phases 1–2; Phase 3 requires a separate contract decision.
- No test removal, skip, weakening, snapshot hiding, or fabrication of live evidence.
- No commit, push, PR, merge, release, issue/board update, or deployment under this plan without later explicit human authorization.

## 4. Assumptions and uncertainty

- The browser client's existing `auth.svelte.ts` store and gateway endpoints already provide every behavior; the redesign is presentation and copy over existing calls. If implementation discovers a genuine missing capability, stop and raise a separate Requirements & Design decision.
- Exact test ids and `data-testid` ownership stay in `LoginPanel.svelte` and `AccountPanel.svelte` so `screens.ts`, `contractBinding.test.ts`, and the generated contract remain unchanged. If either file exceeds the practical file-size prompt, extract only presentational helpers that do not own contract-bound test ids, or keep the cohesive file with a written justification.
- `CommandPreview` is used by other screens with `collapsible` currently open by default. Phase 1 will add an optional collapsed-by-default mode or pass a prop without changing existing callers' default behavior; the generated command string stays from `previewCommand`.
- The diagnosis references Figure 19/24/25/28 PDF page numbers and an external Auth0 illustration; those are illustrative references, not product requirements. The dossier remains the frozen evidence; this plan records the current source behavior.
- The live Mailpit verification boundary remains: no claim of live authentication evidence is made unless the human explicitly authorizes and runs that tier.

## 5. Phase 1 component-level specification — LoginPanel

### 5.1 Component hierarchy

Keep all contract-bound ids in `apps/web/src/lib/LoginPanel.svelte`: `auth-status`, `auth-login`, `auth-verify-area`, `auth-verify`, `auth-link-confirm`, `auth-resend`, `auth-change-email`, `auth-error`, and the nested `command-preview` test id from `CommandPreview`.

```text
LoginPanel.svelte (orchestrator; owns auth(), email/code/sent/linkToken/busy/notice, onMount fragment read)
├─ main.login[data-testid="auth-status"][data-value=mode]
│  └─ section.card.login
│     ├─ Brand: mark "Q", "Quant Rule", "Research workspace"
│     ├─ AuthErrorAlert [data-testid="auth-error"] (role="alert", stable error text)
│     ├─ GatewayModeBlocked (status null / mode !== accounts / mail disabled)
│     ├─ LinkConfirm [data-testid="auth-link-confirm"] (linkToken present, not busy)
│     ├─ EmailStep [data-testid="auth-login"] (accounts && !sent && linkToken empty)
│     │  ├─ StepIndicator "STEP 1 OF 2"
│     │  ├─ Heading "Sign in"
│     │  ├─ Lead "Access your research workspace using your email."
│     │  ├─ EmailField (label, placeholder, autocomplete, focus target)
│     │  ├─ Help copy (link + 8-character code, no password)
│     │  ├─ SubmitButton "Send sign-in email" / "Sending sign-in email…"
│     │  └─ CliEquivalent (collapsible CommandPreview, label "CLI equivalent")
│     ├─ VerifyStep [data-testid="auth-verify-area"] (sent)
│     │  ├─ Heading "Check your email"
│     │  ├─ GenericNotice (enumeration-resistant; no address dependency)
│     │  ├─ StepIndicator "STEP 2 OF 2"
│     │  ├─ VerifyForm [data-testid="auth-verify"]
│     │  │  ├─ CodeField (label, placeholder ABCD-EFGH, one-time-code autocomplete, focus target)
│     │  │  └─ SubmitButton "Verify and sign in" / "Verifying…"
│     │  ├─ SecondaryActions: ResendButton [auth-resend] "Resend email", ChangeButton [auth-change-email] "Change email"
│     │  ├─ LinkHint "You can also use the sign-in link received by email."
│     │  └─ CliEquivalent (collapsible CommandPreview, label "CLI equivalent")
│     └─ SecurityInfo (details/summary "About this sign-in")
└─ onMount: read #token= fragment only; never consume on load
```

`CommandPreview.svelte` may add an optional `open`/`defaultOpen` prop for a closed-by-default `collapsible` section; existing callers keep current behavior. The preview text remains generated from `requireCommand("auth.login")` / `requireCommand("auth.verify")` and `previewCommand`; no hand-written command strings.

### 5.2 Exact copy (Phase 1)

| Location / state | Exact visible copy |
|---|---|
| Brand | `Quant Rule` / `Research workspace` |
| Email step heading | `Sign in` |
| Email step lead | `Access your research workspace using your email.` |
| Step indicator | `STEP 1 OF 2` |
| Email label | `Your email address` |
| Email placeholder | `you@example.com` |
| Email help | `We'll send a one-time sign-in link and an 8-character verification code. No password required.` |
| Email submit (idle) | `Send sign-in email` |
| Email submit (busy) | `Sending sign-in email…` |
| CLI disclosure summary | `CLI equivalent · Show command` (closed by default; generated `quantrule auth login <email>` inside; copy action remains) |
| Verification heading | `Check your email` |
| Verification generic notice (after send/resend) | `If this address can be used, you'll receive a sign-in link and verification code.` |
| Verification step indicator | `STEP 2 OF 2` |
| Code label | `Verification code` |
| Code placeholder | `ABCD-EFGH` |
| Code help | `Enter the 8-character code from the email. The dash is optional.` |
| Code submit (idle) | `Verify and sign in` |
| Code submit (busy) | `Verifying…` |
| Resend action | `Resend email` |
| Resend busy | `Resending email…` |
| Change email action | `Change email` |
| Link hint | `You can also use the sign-in link received by email.` |
| Link confirmation heading | `Sign-in link ready` |
| Link confirmation body | `Use this link only if you requested sign-in in this browser.` |
| Link primary action | `Continue with link` |
| Link secondary action | `Use verification code instead` |
| Link busy status | `Completing the sign-in link…` |
| Mail unavailable alert | `This gateway reports no mail transport, so a sign-in link or code cannot be delivered. Ask the operator to configure the gateway mail settings, then reload this page.` |
| Gateway status unknown alert | `The gateway did not report an authentication mode. Sign-in cannot start until the gateway answers.` / `Check the gateway process and the network path, then open Connection to read the version and health report.` / button `Open Connection` |
| Non-accounts mode notice | `This gateway is in <mode> mode, not accounts mode. Email sign-in is not required.` / `Connection holds the bearer-token field for token mode and the gateway identity for every mode.` / button `Open Connection` |
| Error alert | Stable gateway error text unchanged (for example `auth.invalid: the link or code is invalid, expired, or already used`); no new error code; alert `role="alert"` |
| Security disclosure summary | `About this sign-in` |
| Security disclosure body | `The browser keeps your session in an HttpOnly cookie. No token is stored in this browser. One-time links and codes expire and can be used once.` |

The email address is not repeated inside the generic verification notice. Existing test assertions that look for the email in that notice must be updated deliberately; the server's enumeration-resistant `202` semantics are unchanged.

### 5.3 State transitions and focus rules

| Event | Current state | Next state | Network / browser effect | Focus / accessibility |
|---|---|---|---|---|
| Mount accounts mode, no fragment | boot | email step | `GET /auth/session` already handled by App boot; no new call | focus email unless a deep link or error exists |
| Submit valid email | email step | busy → verify step on 202 | `POST /auth/request {email}` via `auth.request`; store nothing in localStorage | move focus to code field; announce generic notice via `role="status"` |
| Submit invalid email / request error | email step | error alert on email step | existing gateway validation/error; no state change | alert is announced; error remains visible; no fake success |
| Resend from verify step | verify step | busy → verify step | `POST /auth/request {email}`; clear code input; update notice | keep focus on resend or code field; announce updated status |
| Change email | verify step | email step | clear code, notice, error; no network call; focus email | focus email field; preserve typed address for editing |
| Submit code | verify step | busy → app shell on success | `POST /auth/verify {code, email, client:"browser"}`; session cookie set by gateway | on failure stay on verify step, focus/announce alert; on success App moves to signed-in shell |
| Link fragment on page load | boot / signed-out | link confirmation | read `#token=…` only; no verify request | primary button focusable; no automatic sign-in |
| Continue with link | link confirmation | busy → app shell on success | `POST /auth/verify {token, client:"browser"}`; clear fragment on success | announce busy; error keeps link confirmation and shows alert |
| Use verification code instead | link confirmation | email step | clear `linkToken`; `history.replaceState` to pathname; no network call | focus email field |
| Mail transport disabled | signed-out accounts | mail unavailable block | no request; `auth.status.mail_configured === false` | alert visible; no form submission path |
| Gateway mode open/token | signed-in app normally; if LoginPanel mounted | mode notice + Open Connection | navigation/reload to `#/connection` | button keyboard reachable |
| Sign in succeeds via code/link | verify/link | signed-in app shell | clear local error/notice; `onSignedIn` path unchanged | App shell focus/route handling unchanged |

The magic-link fragment handling, confirmation step, and `history.replaceState` cleanup remain exactly as strong as the current implementation; no link token is sent on page load, logged, or placed in `localStorage`.

### 5.4 Phase 1 CLI equivalents and parity

| GUI capability | Contract command id | CLI equivalent | Parity rule |
|---|---|---|---|
| Request sign-in email | `auth.login` | `quantrule auth login <email>` | Same email positional, generated preview, same `auth.email_invalid` / `auth.rate_limited` / `auth.mode_disabled` / `mail.unavailable` errors |
| Verify code | `auth.verify` | `quantrule auth verify <code>` | Same code positional, CLI `session.json` path unchanged; CLI never prints session token |
| Magic link | same `auth.verify` command/route | CLI uses the same email code | Browser-only explicit confirmation remains documented; not a parity defect |
| Sign out | `auth.logout` | `quantrule auth logout` | Same logout action and session revocation; GUI account menu and Profile/Account sign out |
| Account mode/status | `auth.status` | `quantrule auth status` | GUI badges retain `data-value` semantics (`accounts`, `closed`, `configured`) |

No `CommandPreview` is removed. Email and code previews become collapsible `CLI equivalent` disclosures and remain generated from the contract.

## 6. Phase 2 component-level specification — Account, sessions, agent access, notifications

### 6.1 Component hierarchy

Keep all contract-bound test ids in `AccountPanel.svelte` and `ProfilesPanel.svelte`; `ProfileHubPanel.svelte` owns the tab shell and `App.svelte` owns the account menu.

```text
ProfileHubPanel.svelte [data-testid="profile-hub"]
├─ Header: "Account" + explanatory copy + PanelGuide
├─ Tabs (WAI-ARIA tablist; label "Account views")
│  ├─ Account → AccountPanel section="identity" [data-testid="account-show", inner controls]
│  ├─ Sessions → AccountPanel section="sessions"
│  ├─ Agent access → AccountPanel section="tokens"
│  ├─ Notifications → AccountPanel section="notifications" [data-testid="account-notify"]
│  └─ Research profiles → ProfilesPanel [data-testid="profile-table", profile-create]
└─ AccountPanel.svelte [data-testid="account-show"]
   ├─ Section heading + auth-whoami + Refresh + Sign out [auth-logout]
   ├─ Identity card [auth-status, auth-status-registration, auth-status-mail, identity-default, identity-active]
   ├─ Sessions card [auth-session-list; auth-session-revoke; account-revoke-confirm]
   ├─ Agent access card [auth-token-create; auth-created-token; auth-token-list; auth-token-revoke]
   ├─ Notifications card [account-notify; PREFERENCES checkboxes; notify CommandPreview]
   └─ ConfirmDialog [account-revoke-confirm] (session/token revoke)
App.svelte account menu [user-menu]
├─ Account (navigates profile tab account)
├─ Sessions (navigates profile tab sessions)
├─ Agent access (navigates profile tab tokens)
├─ Notifications (navigates profile tab notifications)
├─ Research profiles (navigates profile tab profiles)
└─ Sign out [user-signout]
```

`AccountPanel` remains the component named in `screens.ts` for `auth.status`, `auth.logout`, `auth.whoami`, `auth.session.*`, `auth.token.*`, `account.show`, and `account.notify`; it must retain every bound `data-testid` string. `ProfileHubPanel` can keep internal tab id compatibility (`identity`/`sessions`/`notifications`/`profiles`, with `tokens` new) while displaying the human labels.

### 6.2 Exact copy (Phase 2)

| Location / state | Exact visible copy |
|---|---|
| Hub heading | `Account` |
| Hub intro | `Manage your identity, sessions, agent access, notifications, and research profiles. A profile is an organisational scope within your account, not a separate sign-in identity.` |
| Tabs | `Account`, `Sessions`, `Agent access`, `Notifications`, `Research profiles` |
| Account card label | `SIGNED-IN ACCOUNT` |
| Account email / verification | `<email>` plus `Verified` when verified, `Not verified` when not |
| Account badge visible labels | `Accounts mode` (data-value `accounts`), `Registration closed` / `Registration open` (data-value `closed`/`open`), `Mail configured` / `Mail disabled` (data-value `configured`/`disabled`) |
| Default/active profile badges | `Default profile: <id>`, `Active profile: <id>` (existing `identity-default`, `identity-active`, `data-value` unchanged) |
| Security note | `This browser keeps your session in an HttpOnly cookie. No token is stored in localStorage.` |
| Account actions | `Refresh` / `Reading…`, `Sign out` / `Signing out…` |
| Sessions heading / help | `Sessions` / `Browser and command-line sessions. Expiry is the server-reported UTC instant.` |
| Session columns | `Session`, `Type`, `Label`, `Created (UTC)`, `Expires (UTC)`, `Last used (UTC)`, `Status`, and action column |
| Session type labels | `browser` → `Browser session`; `cli` → `Command-line session`; `api` → `Agent token` (data-value remains raw kind) |
| Session status labels | `active` → `Active`; `revoked` → `Revoked` (data-value remains raw status) |
| Session raw identifier | Secondary monospace detail `session: <id>`; never removed from the row text |
| Session timestamp rule | Server-reported UTC strings rendered verbatim; no client-clock formatting or relative time |
| No current-session notice | `The gateway does not identify which listed session belongs to this browser, so no row is marked current. Use creation and last-used times before revoking.` |
| Sessions revoke action | `Revoke` (aria-label `Revoke session <name/id>`) |
| Agent access heading / intro | `Agent access` / `Agent tokens let automation act as your account. Use a token only for a trusted agent; it is shown once and can be revoked at any time.` |
| Token name label | `Agent token name` (existing accessible name and test id `auth-token-create` preserved) |
| Token expiry label | `Expiry days` / help `Default 90 days; allowed range 1–365 days.` (existing accessible name `Expiry days` preserved) |
| Create button | `Create agent token` / `Creating…` |
| One-time warning | `Copy this token now` / `This is the only time the token is shown. It is stored hashed and cannot be recovered.`; copy action remains prominent and uses `CopyableId` |
| Agent token list heading | `Agent tokens`; empty `No agent tokens.`; row expiry `expires <server UTC>` and `last used <server UTC or never>` |
| Token revoke action | `Revoke token` (aria-label includes token name) |
| Notifications heading / copy | `Notifications` / `Result emails` / `The canonical run record stays on the server. These preferences only send a convenience copy.`; checkbox labels unchanged (`Run succeeded`, `Run failed`, `Research decision recorded`) |
| Research profiles heading / copy | `Research profiles` / `Research profiles are organisational scopes within your account, not separate sign-in identities.`; existing profile table/create/use controls and copy preserved |
| Revoke confirmation | Existing title/message pattern; `Revoke this session?` / `Revoke this agent token?`; confirmation button `Revoke session` / `Revoke token`; command preview remains visible |
| Error state | Stable error code/message rendered in `role="alert"`; no new codes or changed meanings |

No `Current` badge is rendered, even if timestamps appear to imply one. `is_current` is explicitly not in the API.

### 6.3 State transitions

| Event | Next state | Network effect | Focus / invariant |
|---|---|---|---|
| Open hub | active tab `account` (or query-selected tab) | `GET /account`, `GET /auth/sessions`, `GET /auth/tokens` on mount as today | preserve `profile-hub`, tab ARIA, refresh |
| Switch tab | active tab changes; panel id updates | no extra write; existing reads remain | focus tab; panel content stays within the active tab |
| Refresh account | loading → loaded/error | same three GETs; stale generations dropped | error keeps `Retry account read` recovery |
| Toggle notification | optimistic checkbox → PATCH → confirmed/reverted | `PATCH /account` | failure reverts checkbox and shows error; late account read cannot overwrite |
| Create agent token | form → busy → created token notice + reload | `POST /auth/tokens`; body `{name, expires_in_days?}`; lateness guarded by existing generation rules | one-time token visible; form resets; copy action works; list reloads; no recovery |
| Revoke browser/CLI session | confirmation dialog → DELETE → reload | `DELETE /auth/sessions/{id}` | existing confirmation, error stays in dialog, disabled while busy |
| Revoke agent token | confirmation dialog → DELETE → reload | `DELETE /auth/tokens/{id}` | existing confirmation, token cannot be restored |
| Sign out | signed-in → signed-out login panel | `POST /auth/logout`; clear local profile state; no false sign-out on failed request | existing sign-out failure retry behavior stays |
| Account read error | error alert + retry | no mutation | no stale rows or invented verification state |
| Session expiry display | render server string | no client clock read | deterministic output preserved |

No new server request, query parameter, storage key, or state machine outside the existing auth store and endpoints is introduced.

### 6.4 Phase 2 CLI equivalents and parity

| GUI capability | Contract command id | CLI equivalent | Parity rule |
|---|---|---|---|
| Account identity | `account.show`, `auth.whoami`, `auth.status` | `account show`, `auth whoami`, `auth status` | Same fields, stable error codes, no client-computed identity |
| List sessions | `auth.session.list` | `auth session list` | Same session list; separating tab presentation does not hide a session capability; raw kind/status values remain in `data-value` and JSON |
| Revoke session | `auth.session.revoke` | `auth session revoke <session-id>` | Same DELETE route and confirmation; errors `session.not_found` |
| Create agent token | `auth.token.create` | `auth token create <name> [--expires-days <integer>]` | Same name/expiry validation (1–365; server cap), one-time token display, no recovery |
| List agent tokens | `auth.token.list` | `auth token list` | Same token metadata, no secret |
| Revoke agent token | `auth.token.revoke` | `auth token revoke <session-id>` | Same DELETE route; errors `token.not_found` |
| Notifications | `account.notify` | `account notify [--run-succeeded on\|off] [--run-failed on\|off] [--research-decided on\|off]` | Same preference keys/defaults and generated command preview |
| Research profiles | `profile.list`, `profile.create`, `profile.use` | `profile list`, `profile create <name> [--id <profile_id>]`, `profile use <profile_id>` | Research profiles stay a separate organizational concept; same controls/test ids and ownership semantics |
| Sign out | `auth.logout` | `auth logout` | Same logout action from account menu and account panel |

Command previews for token create, session/token revoke confirmations, and notifications remain generated from the contract; the preview may be visually secondary/collapsible on forms, but remains visible in destructive confirmations.

## 7. Phases, work breakdown, and affected paths

| Phase | Owner | Work | Paths | Dependency |
|---|---|---|---|---|
| W0 | Orchestrator / Planner | Record diagnosis triage, write this proposed component specification and plan, AI log; human approves plan | `docs/assessments/2026-12-23/diagnosis/ASSESS-2026-12-23-02.*`, `docs/execution-plans/2026-12-23/auth-ux-redesign.md`, `docs/ai-transparency-log/2026-12-23/auth-ux-redesign.md` | Diagnosis received; triage approved |
| W1 | UI Implementer | Phase 1 LoginPanel copy, two-step layout, collapsible CLI preview, magic-link confirmation, error/accessibility/focus/responsive improvements; add optional `CommandPreview` closed-by-default support only if needed | `apps/web/src/lib/LoginPanel.svelte`, `apps/web/src/lib/CommandPreview.svelte`, tests | Plan approval |
| W2 | UI Implementer | Phase 2 Account hub tabs/labels, session kind/column presentation, Agent access split within `AccountPanel`, one-time token copy, notifications, research profiles separation, account menu labels; keep bound test ids and component ownership | `apps/web/src/lib/ProfileHubPanel.svelte`, `AccountPanel.svelte`, `ProfilesPanel.svelte`, `App.svelte`, tests | W1 or parallel after Plan approval |
| W3 | Test Engineer + Implementer | Expand auth/account unit and Playwright coverage for all states, keyboard/focus, responsive widths, token/cookie invariants, contract binding, parity; add visual state coverage | `apps/web/e2e/auth.e2e.ts`, `accounts-live.e2e.ts`, `workstation.e2e.ts`, `profile-scope.e2e.ts`, visual/e2e suites, `apps/web/src/lib/*.test.ts` | W1, W2 |
| W4 | Implementer + Reviewer | Documentation updates, manual/design/README, evidence record, verification table, sequential review; changelog row under `CHANGELOG.md` if the change is meaningful (presentation UX; record reason if no entry needed) | `docs/design.md`, `docs/manual/10-gui-reference.md`, `docs/manual/17-accounts.md`, `README.md`, verification record | W1–W3 |
| W5 | Orchestrator / Human | Human plan approval, implementation review, local gate evidence, acceptance; separate authorization for commit/push/PR/merge/cleanup | Plan verification table, AI log, Git records | W4 |

## 8. Phase 3 CLI authentication experience — separate contract decision, not implemented here

The diagnosis identifies an optional improvement: allow `quantrule auth verify` with no code positional to prompt interactively for the one-time code without echoing it in terminal output or shell history. This is a command-contract change and is **not** part of this plan's implementation scope:

- Proposed command form: keep `auth verify <code>` exactly as is for scripts/agents; add an optional missing-positional interactive prompt only after a separate accepted Requirements & Design and contract change. The prompt must read without echo, never print the code, never persist it, and keep `auth verify <code>` behavior byte-compatible.
- Any such change requires `contracts/client-surface.json` update, generated shell/browser bindings, help/README/manual update, parity fixtures/tests, and human approval of the changed command meaning.
- Other Phase 3 items (session identification via a future server-reported `is_current`, improved CLI output instructions) also require separate contract/API decisions and are not assumed here.

## 9. Acceptance criteria

- Passwordless only: no account password, password reset/recovery, `input[type=password]`, or password copy is added to accounts mode; magic-link confirmation remains mandatory and explicit; no link token is consumed on page load.
- Browser sessions remain `HttpOnly` cookies with no session token in `localStorage`; CLI session token is never printed; agent tokens are shown once, hashed at rest, non-recoverable, and revocable.
- Registration responses remain enumeration-resistant; the verification notice is generic and does not depend on whether the address exists.
- Every existing stable error code and error meaning is preserved; the GUI shows the gateway error code/message; no invented error code.
- Every governed authentication capability remains reachable from both clients: `auth status/login/verify/logout/whoami`, `auth session list/revoke`, `auth token create/list/revoke`, `account show/notify`, `profile list/create/use`; generated command previews remain; `client-surface.json` and generated contract files are unchanged.
- All Phase 1/2 exact copy, hierarchy, state, focus, keyboard, responsive (390/768/1024/1440), and accessibility requirements in sections 5–6 pass.
- No `Current` session badge is invented; no `is_current` field is added; server UTC strings render deterministically without reading the client clock.
- Screenshot coverage exists for every major authentication state (email idle, sending, verify idle/error/busy, link confirmation, mail disabled, non-accounts mode, account identity, sessions empty/populated, agent access form/token/list/empty, notifications, research profiles), not only successful sign-in.
- The frozen `ASSESS-2026-12-23-02` dossier is not rewritten; any new screenshots/evidence are recorded as a new verification record.
- Plan verification table every row is `Pass` or human-approved `Accepted risk` before closure; implementation does not begin until the human approves this plan.

## 10. Verification strategy

Expected commands after implementation (all in a worktree-local target directory; do not share Cargo targets across worktrees):

- `cd apps/web && bun run check` — zero Svelte/TypeScript diagnostics.
- `cd apps/web && bun test` — all unit/conformance tests pass; new tests increase count; no existing test removed or weakened.
- `VITE_FIXTURE_HOST=1 bun run build` — fixture-host client builds successfully.
- `cd apps/web && bunx playwright test --project=chromium` and Firefox — auth, token, profile, profile-scope, connection, workstation, visual and new state/accessibility journeys pass.
- `cargo test -p quantrule-gateway --test accounts --test auth_conformance --test auth_rotation --test profile_conformance --test contract_gate` — gateway auth/contract tests pass (Postgres ignored entries remain documented unless run with a disposable Postgres).
- `cargo test -p quantrule-shell --test auth --test token --test client_parity --test command_surface` — shell auth/parity tests pass.
- `cargo run --quiet -p quantrule-governance -- contract check` — `contract ok: 111 commands, 161 views, 50 errors` unchanged.
- `cargo run --quiet -p quantrule-governance -- check --all` — `governance check ok`.
- `tools/gate.sh` — appropriate full gate for web changes; record observed results and any unrun tiers honestly.
- Live Mailpit accounts suite remains opt-in (`QR_E2E_ACCOUNTS=1`); run only if authorized and report separately; fixture evidence is not called live evidence.

Limitations: deterministic Playwright fixtures, visual snapshots, and unit tests are not live-production evidence; composed/multi-host/HA tiers remain outside this plan unless separately authorized.

## 11. Risks and recovery

- **Copy/layout change hides a capability or test id.** Keep all contract-bound test ids in `LoginPanel.svelte`/`AccountPanel.svelte`, run `contractBinding.test.ts`, `clientParity.test.ts`, and shell parity tests; revert the copy/layout change if any capability or id disappears.
- **Collapsible command preview breaks existing tests or hides the command from assistive tech.** Keep generated command text in the DOM, expose summary button keyboard-operably, assert expansion/copy, and preserve default behavior for other callers of `CommandPreview`.
- **Account menu/tab rename breaks navigation tests.** Update `workstation.e2e.ts` deliberately; preserve route `profile` and all bound test ids; support existing query tab names or migrate tests and links consistently.
- **Separating agent tokens from sessions could be read as removing `auth.session.list` rows.** Keep the raw session response semantics in `auth.svelte.ts`/API; expose every session/token through its tab and keep `auth-session-list` populated with session rows and `auth-token-list` with token rows; document the mapping.
- **Timestamp formatting introduces client clock or nondeterminism.** Render server UTC strings verbatim; do not call `Date.now`/`Date.parse` in `account.ts`; preserve `account.test.ts`.
- **Error copy drifts from stable codes.** Always render the shared `errorText` code/message; never invent codes like `token.invalid`; add conformance assertions.
- **Scope creep into auth protocol or contract.** Stop if a genuine missing capability is found; open Requirements & Design and contract-change decision rather than editing `client-surface.json` silently.
- **Verification overclaim.** Report only executed commands and observed counts; never call fixture screenshots live Mailpit evidence. Rollback is a normal git revert of the phase diff (worktree cleanup per AGENTS section 9).

## 12. Stop conditions

- Plan approval is not recorded, or the human asks for a scope change.
- A change would alter `contracts/client-surface.json`, generated command/response/error semantics, gateway auth behavior, session/token storage, rate limits, cookies, or confirmation steps without separate approval.
- A password, password-reset/recovery screen, or password field appears in the redesign.
- A test must be weakened, removed, skipped, or a fixture must be fabricated to claim a pass.
- A `data-testid` bound by `screens.ts`/`contractBinding.test.ts` cannot remain in its contract component without a larger architectural decision.
- A verification row remains `Fail` or `Blocked`, or a new dependency/capability is required.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | W0 diagnosis/triage record | Diagnosis Markdown/PDF recorded; manifest `answered`; index updated; triage link recorded; plan exists before implementation | `qr-governance assessment render`; `qr-governance check --checker assessments`; file review | Both diagnosis formats present; index answered; plan Proposed | Diagnosis MD/PDF recorded (12 pages); manifest `answered`; index updated; plan present | Pass | Sequential same-agent check (not independent) | 2026-12-23 | No product code changed |
| V02 | W0 plan approval | Human approves scope, exact copy, hierarchy, phases, and verification table | Plan status and human instruction | Status `Approved` before implementation | Human instruction `aproved proceeed` approved the plan and authorized local implementation; plan status updated to `In Review` at handoff | Pass | Human | 2026-12-23 | Implementation performed after approval |
| V03 | W1 LoginPanel email step | Heading/lead/step label/email label/help/button/CLI equivalent copy matches section 5.2; CLI preview collapsed and generated; no password field | `bun run check`; `bun test`; `auth-ux.e2e.ts` Chromium/Firefox | Exact copy and test id assertions pass; `command-preview` text present; zero password inputs | `svelte-check` 0/0; 364 unit tests pass; Chromium and Firefox `auth-ux.e2e.ts` email-copy test passes; preview closed by default, expands to generated command; zero password inputs; email focused on mount | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | `LoginPanel.svelte` |
| V04 | W1 LoginPanel verification step | Distinct second-step layout, generic enumeration-safe notice, code label/help/button/resend/change email/link hint match; resend/change email transitions work | `auth-ux.e2e.ts`; `auth.e2e.ts`; `accounts-live.e2e.ts` (not run) | Copy, state transitions, request payloads, error retention pass | Verification-step test passes in Chromium and Firefox: distinct layout, generic notice without address, exact labels/help/actions, code focus, change-email focus/value; live Mailpit not run | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | Live accounts suite remains opt-in unverified |
| V05 | W1 magic link/mail/mode states | Link confirmation exact copy/actions; no load-time consume; mail unavailable, gateway unknown/non-accounts states preserved; error alert stable | `auth-ux.e2e.ts`; `auth.e2e.ts`; fixture route tests | Confirmation requires explicit click; no verify on load; error code shown unchanged | Magic-link confirmation/alternative test passes Chromium+Firefox (zero verify on load, one on confirm); mail-unavailable and `auth.invalid` error tests pass; existing link e2e passes | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | `auth-error` stable code/message preserved |
| V06 | W1 accessibility/responsive | Keyboard/focus management, step announcements, contrast, 390/768/1024/1440 zero page overflow; no horizontal scroll | Playwright a11y/layout tests; visual suite | All assertions pass; focus lands email → code; labels/roles accessible | `auth-ux.e2e.ts` width sweep passes for login and all five account tabs at 390/768/1024/1440 (zero page overflow); focus assertions pass; `visual.e2e.ts` accessible-name/label/tab-order suite passes; auth visual baselines captured at 1440/390 | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | Screenshots are fixture evidence, not live |
| V07 | W2 Account hub | Heading/tabs/copy match section 6.2; `Account`, `Sessions`, `Agent access`, `Notifications`, `Research profiles`; research profiles separate; bound test ids retained | `bun run check`; `bun test`; `workstation.e2e.ts`; `auth-ux.e2e.ts`; `auth.e2e.ts` | Tabs/navigation/copy pass; `profile-hub`, `account-show`, `profile-table` reachable; menu labels updated | Account hub e2e passes Chromium+Firefox; five tabs exact; heading/intro exact; account menu updated and tested; `contractBinding.test.ts` and `clientParity.test.ts` pass; 15 command capabilities mapped | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | `ProfileHubPanel`, `AccountPanel`, `App` |
| V08 | W2 sessions | Session type labels human-readable, raw kind/id secondary and preserved, server UTC verbatim, no current badge, revoke confirmation remains | `auth.e2e.ts`; `auth-ux.e2e.ts`; `account.test.ts`; `profile-scope.e2e.ts` | Labels/status/raw id/data-values pass; no client clock; confirmation and error states pass | Sessions tests pass Chromium+Firefox: `Browser session`, `Command-line session`, raw ids preserved, `Expires (UTC)`, `Active`, no `Current` badge; raw server expiry still tested by `account.test.ts`; revoke confirmation passes | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | Sessions table wrapped in `.table-scroll` |
| V09 | W2 agent access | Token form labels/default help, one-time warning, copy action, list/empty/revoke; separated from sessions; token hashed/not recoverable | `auth.e2e.ts`; `auth-ux.e2e.ts`; `tokens.test.ts` | Token create/list/revoke and one-time display pass; labels/help exact; no recovery | Agent access tests pass Chromium+Firefox: labels/default 90/range help exact, one-time warning exact, copy control visible, create request expiry payload verified, list attached, session table absent on tab; token revocation confirmation path preserved | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | No contract change |
| V10 | W2 notifications/identity | Account identity verified state and security note; notification preferences/copy/labels; research profiles copy | `auth.e2e.ts`; `auth-ux.e2e.ts`; `account.test.ts`; `profiles.e2e.ts` | All assertions pass; existing optimistic/revert/late-read behavior preserved | Identity badges/verified/security note and notification copy assertions pass Chromium+Firefox; failed preference revert and late-read tests pass; research profiles copy/table test passes; profiles e2e passes | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | — |
| V11 | W3 test coverage/screenshots | Every major login/account state covered by content assertions and visual/screenshot coverage; no `test.unhandled`; no test removed/weakened | Playwright Chromium/Firefox; unit tests; visual suite | Counts increase; state coverage complete; stable fixtures pass | New `auth-ux.e2e.ts` adds 8 tests (content/state/width/visual); 11 new visual baselines capture login email/verify/narrow, link confirm, mail disabled, login error, account, sessions, agent access created, notifications, research profiles; profile visual baselines deliberately refreshed; Chromium full suite 220 passed / 2 skipped; Firefox 200 passed / 22 skipped | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | Skips: live accounts (2) and Chromium-only visual/width tests in Firefox (20) |
| V12 | W3 parity/security invariants | Contract count unchanged; generated previews still command-generated; all 15 account/profile capabilities reachable; passwordless/cookie/token invariants; stable errors | `contract check`; contractBinding/clientParity tests; shell parity tests; gateway auth tests | `contract ok: 111/161/50`; parity tests pass; no password field; no token in localStorage | `contract check`: `contract ok: 111 commands, 161 views, 50 errors`; `contractBinding.test.ts`/`clientParity.test.ts` pass; shell auth/token/client_parity/command_surface 31 passed; no password field test passes; no token in localStorage assertion passes; generated previews unchanged | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | Gateway test/full gate row V14 |
| V13 | W4 docs/records | Design/manual/accounts/README docs match new copy/controls; changelog decision recorded; AI log honest; frozen dossier not rewritten | Diff review; `governance check --all` | Docs accurate; governance ok; no stale copy | Updated `docs/design.md` (330 lines), `docs/manual/10-gui-reference.md`, `docs/manual/17-accounts.md`, `docs/architecture/client.md`; README unchanged because no command/contract statement changed; frozen dossier not rewritten; AI log updated; `governance check --all` -> `governance check ok` after trimming design doc to cap | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | No changelog entry: presentation-only UX; record reason in AI log |
| V14 | W4 gate/close | Web checks, build, targeted and full gate pass; every row Pass or human Accepted risk; human review; cleanup only under authorized merge | `bun run check`, `bun test`, `bun run build`, Playwright Chromium/Firefox, `tools/gate.sh`, `check --all` | All pass; honest limitations; status and cleanup rules respected | Web check/test/build and full Chromium (220 passed / 2 skipped) and Firefox (200 passed / 22 skipped) e2e passed; `tools/gate.sh` returned `gate passed: full with CARGO_TARGET_DIR=.../target/gate` (fmt, clippy, workspace tests, rustdoc, checkers, web checks all pass); human approved `aproved proceeed` for local commit and merge; local commit/merge/cleanup follow under that approval | Pass | Sequential same-agent verification (not independent) | 2026-12-23 | Full gate passed; push/PR remain gated |
