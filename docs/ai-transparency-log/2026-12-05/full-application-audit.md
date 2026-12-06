# AI Transparency Log — 2026-12-05 — Full-Application Audit

- Date: 2026-12-05 (UTC)
- Tool: OpenCode agent; model DeepSeek V4.1 Flash 1017
- Work item: `AUDIT-2026-12-05-full-application`
- Audit record: [`docs/audits/2026-12-05/full-application-audit.md`](../../audits/2026-12-05/full-application-audit.md)
- Workflow: [`audit-workflow.md`](../../workflows/audit-workflow.md), Stage 1

## Intent and boundary

The human asked for the Audit Workflow to be run. The first pass is read-only
with respect to the program: no product code, test, issue, pull request,
release, or configuration was changed. The only files created were this log and
the audit record. No remediation plan or fix was started; the audit is
`Status: Draft` with every finding `Open`, so the Planner and human gate come
next.

The scope is the whole repository at `a8c67da4` (`v1.9.3-3-ga8c67da4`), with
emphasis on the v1.9.0–v1.9.3 accounts, session, mail, and notification surface;
the post-v1.8.0 client changes; and the living contracts that describe them.

## What was examined

- Repository state: `git status --short --branch` (clean, `main` at
  `a8c67da4639562e890d6554e387333d559d70d5d`), `git worktree list`, and
  `git log v1.8.0..HEAD`.
- The full workspace gate: `tools/gate.sh` → `gate passed: full with
  CARGO_TARGET_DIR=target/gate`; 206 `test result:` lines, 3,902 passed, 0
  failed, 49 ignored. `qr-governance check --all` and `qr-governance contract
  check` passed.
- The accounts surface: gateway auth/config/middleware/routes/store/token/mailer,
  `gateway` migrations 0008 and 0009, profile ownership, the shell auth store
  and session precedence, the browser auth/account stores and panels, and the
  accounts dev/smoke scripts.
- The client contract and tests: `contracts/client-surface.json`, the generated
  shell and browser tables, `clientParity.test.ts`, `client_parity.rs`,
  `command_surface.rs`, and the auth e2e cases.
- The retention paths touched by the 2026-12-03 audit: object deletion, stage
  term keys, citation fencing, run erase, data signal retention, and the shared
  object-store bucket/key contract.
- The living docs that describe the current release and accounts: README,
  `AGENTS.md`, `docs/architecture/`, `docs/manual/`, `docs/config/2026-11-2*`
  and `2026-12-04`, `docs/releases/`, `CHANGELOG.md`, and the audit records.

## Evidence and verification

| Check | Observed |
|---|---|
| Baseline | `a8c67da4`; clean `main...origin/main`; one worktree |
| Full gate | `gate passed: full`; 3,902 passed, 0 failed, 49 ignored |
| Governance | `qr-governance check --all` → `governance check ok` |
| Contract | `contract ok: 92 commands, 118 views, 46 errors` |
| Command counts | contract, shell help, README, manual, architecture: 92 |
| Views | contract and `conformance.test.ts`: 118 |
| Registry | 49 indicators, 150 active events, 199 validation claims |
| Prior audits | 2026-12-03: 31 `Verified`; 2026-12-04: 10 `Verified` |

Area passes were delegated to three separate AI sessions: accounts security,
docs/records, and client parity. Each returned candidate findings; the
orchestrator re-read every included finding against `a8c67da4` and adjusted
severity and scope. A fourth core-pipeline pass returned the run-erase term
manifest and HA notification-queue findings. This is sequential AI review, not
independent human review.

## Findings recorded

The audit records 2 Critical, 15 Major, 14 Minor, and 2 Info findings. The first
Critical is the cross-service `artifacts/{sha256}` deletion path: the data
service and the evidence service share one bucket and key namespace, but each
rechecks only its own reference table. The 2026-12-03 Critical fixed the same
class within evidence; this is the cross-service extension.

The second Critical is the token-mode startup path: an explicit
`QR_AUTH_MODE=token` with no bearer-token source leaves `authorize_token`
passing every request, and token mode is not loopback-restricted. A gateway the
operator believes is token-protected can serve every record without a
credential.

The Major findings cover failed browser sign-out, missing anti-framing headers,
PEM CA bundle truncation, shell credential temp-file permissions, the security
contract's omitted accounts gate, the accounts security reviews outside the
release gate, browser-only session management, missing global 401 convergence,
incomplete auth error contracts, parity tests that do not exercise the accounts
commands, the command-surface claim that the shell stores no token, the run
erase term-manifest leak, sign-in burning the one-time code on a dependency
failure, closed registration admitting an unverified active user, and the
notification queue's inherited delivery limit/DLX and missing HA checks.

## Learning and corrections

- A candidate "stale legacy token shadows the accounts cookie" finding was
  rejected after re-reading `App.svelte:62-84`: the app clears the stored token
  on an accounts-mode mount before it loads the session. It is not recorded.
- The client area pass proposed Critical for the failed browser sign-out. The
  orchestrator kept it Major because the UI shows the error and the user can
  retry; the silent cross-service deletion is the Critical.
- A candidate "browser-only `/auth/sessions` is a parity gap" was confirmed
  against `AccountPanel.svelte`, the gateway route table, and the
  `auth.token.list` note; the note falsely points to `account show`.
- The accounts security review record-format defect was confirmed against
  `recordkeeping.md`, `docs/audits/README.md`, and `release_audit.rs`; `High`
  and `Accepted` never match the checker's `Critical`/`Major`/`Verified` rule.
- The core pass's TOCTOU and shared-stage-delete hypotheses were not confirmed
  and are not recorded as findings; the audit states the limitation.
- The accounts pass returned after the first draft. Its token-mode finding was
  re-read against `config.rs`, `qr_gateway.rs`, `token.rs`, and
  `middleware.rs` and added as the second Critical; the login-consumes-code,
  closed-registration, notification-queue, ADR, origin, enumeration, shared-run,
  profile-state, and variable-allowlist findings were added as Major, Minor, or
  Info. The draft now has 33 findings, not the 24 first written.

## Planner pass

The human approved proceeding with the remediation plan. The Planner re-read
all 33 findings against `a8c67da4`; none is `Stale` or `Duplicate`. The related
prior findings are distinct in scope: `AUD-2026-12-03-01` is same-service
sharing, `AUD-2026-12-04-03` is the reverse credential-storage claim at v1.8.0,
`AUD-2026-12-03-10` is the audit state machine, and `AUD-2026-12-04-08/09` are
earlier release-wording records.

The audit moved from `Status: Draft` to `Status: Published`, and all 33 findings
moved from `Open` to `Triaged`. The plan is
[`docs/execution-plans/2026-12-05/full-application-audit-remediation.md`](../../execution-plans/2026-12-05/full-application-audit-remediation.md),
`Status: Proposed`; it has nine work packages, decisions D1–D13, and verification
rows V01–V38. No fix issue, branch, commit, or pull request was created, and no
implementation started. `qr-governance check --all` passes on the published
audit.

The decisions that still need the human are D1 (artifact key ownership), D3
(sign-in response shape), D7 (session-management parity), D9 (Windows credential
ACLs), and D11 (security-review record kind and release gate). The remaining
decisions are the recommended implementation choices and are included in the
plan for approval.

## Execution pass — WP2

The human approved the plan. The Planner created fix issue #1465 (`fix: fail
closed in token mode and enforce closed registration`), added it to the board as
a `Behaviour Claim` in `In Progress` with `Start date` 2026-12-05, and created
the worktree `quant-rule--1465-auth-token-admission` on branch
`fix/1465-auth-token-admission`.

The implementation:

- rejects `QR_AUTH_MODE=token` when no bearer token or token-file source is
  configured; passes the initial `QR_BEARER_TOKEN` into the configuration check;
  fails startup when `TokenSource::start` returns `None` in token mode; and
  returns `401` from `authorize_token` when no source exists;
- admits an existing user under `QR_REGISTRATION=closed` only when
  `email_verified_at` is set;
- retries a failed sign-in mail up to three times, returns the same `202` as the
  unknown-address path, and logs the final failure.

Tests added: `token_mode_requires_a_bearer_source`,
`token_mode_without_a_source_is_unauthorized`,
`closed_registration_does_not_email_an_unverified_active_user`, and
`a_failing_mailer_does_not_reveal_whether_an_address_is_known`. The full
workspace gate passed with 3,906 passed, 0 failed, and 49 ignored. The plan rows
V03–V05 are `Pass` with `Implementer (self-check)`; independent verification is
pending. The audit findings are `Fixed` after PR #1466 merged at `5c9bf71f`.

PR #1466 passed the `Gate`, `rust`, `web`, `web-e2e`, `web-cross-browser`, and
`plan_and_check` checks. The issue #1465 is `In Review` on the board. The task
worktree and the local and remote `fix/1465-auth-token-admission` branch were
removed; the generated `crates/quantrule-app/target` fixture was archived under
`/tmp/opencode/worktree-archive/1465-auth-token-admission`. The plan is
`In Progress`; WP1 is next.

## Execution pass — WP1

The human approved continuing the remediation. The Planner created fix issue
#1468 (`fix: separate evidence and data artifact object keys`), added it to the
board as a `Behaviour Claim` in `In Progress` with `Start date` 2026-12-05, and
created the worktree `quant-rule--1468-artifact-keys` on branch
`fix/1468-artifact-keys`.

The implementation:

- moves new run artifacts to `evidence/artifacts/{sha256}` and new signal
  artifacts to `data/artifacts/{sha256}`;
- keeps the legacy `artifacts/{sha256}` key readable for older runs and never
  deletes it from either service;
- adds the owner-scoped key ADR and updates the data-plane, retention, service,
  and signal-artifact contracts;
- updates the fixtures and adds key-separation, data retention guard, evidence
  parser and Postgres guard tests.

The full workspace gate passed with 3,909 passed, 0 failed, and 50 ignored. PR
#1469 passed the `Gate`, `rust`, `web`, `web-e2e`, `web-cross-browser`, and
`plan_and_check` checks and merged at `c243e4da`. The audit finding
`AUD-2026-12-05-01` is `Fixed`; plan row V02 is `Pass`, and V01 remains
`Pending` because the composed shared-store test has not run. The issue #1468
is `Done`; the worktree and local/remote branch were removed, and the generated
crate target fixture was archived under
`/tmp/opencode/worktree-archive/1468-artifact-keys`. The plan remains
`In Progress`; WP3 is next.

## Execution pass — WP3

The human approved continuing. The Planner created fix issue #1471 (`fix: make
sign-in independent of profile summaries and converge sessions`), added it to
the board as a `Behaviour Claim` in `In Progress` with `Start date` 2026-12-05,
and created the worktree `quant-rule--1471-sign-in-session` on branch
`fix/1471-sign-in-session`.

The implementation:

- adds `AuthProfile` and returns light profile references from `/auth/verify`
  and `/auth/session`; counted `ProfileSummary` stays on `/profiles` and
  `/account`;
- makes the Postgres `last_used_at` refresh best-effort;
- registers the browser global 401 hook that clears auth and profile scope;
- updates the client contract to 119 views and regenerates the contract hash and
  generated clients.

The gateway failing-counter test and the browser 401 handler test pass. The full
workspace gate passed with 3,910 passed, 0 failed, and 50 ignored; `bun run
check` is clean and `bun test` reports 275 pass. PR #1472 passed the `Gate`,
`rust`, `web`, `web-e2e`, `web-cross-browser`, and `plan_and_check` checks and
merged at `bb88f256`. The findings `AUD-2026-12-05-09`, `-26`, and `-17` are
`Fixed`; plan V06 is `Pass`, V07 and V08 remain `Pending`. The worktree and
local/remote branch were removed; the web dependencies and crate target fixture
were archived under `/tmp/opencode/worktree-archive/1471-sign-in-session`. The
plan remains `In Progress`; WP4 is next.

## Execution pass — WP4

The human approved continuing. The Planner created fix issue #1474 (`fix: secure
the browser session and credential files`), added it to the board as a
`Behaviour Claim` in `In Progress` with `Start date` 2026-12-05, and created the
worktree `quant-rule--1474-browser-credential-security` on branch
`fix/1474-browser-credential-security`.

The implementation adds the anti-framing and nosniff headers, keeps the browser
session until logout is confirmed, canonicalizes `QR_PUBLIC_URL` and the
`Origin` comparison, and creates session/pending-login temp files mode 600 on
Unix with a 0700 home. The Windows user-profile ACL is the recorded D9 residual;
the documentation no longer claims an unconditional mode 600.

The gateway header/origin tests, shell credential tests, and failed-sign-out
Playwright test pass. The full workspace gate passed with 3,914 passed, 0 failed,
and 50 ignored; `bun run check` is clean, `bun test` reports 275 pass, and the
auth e2e file reports 3 pass. PR #1475 passed the `Gate`, `rust`, `web`,
`web-e2e`, `web-cross-browser`, and `plan_and_check` checks and merged at
`95bce7f3`. The findings `AUD-2026-12-05-02`, `-03`, `-05`, and `-29` are
`Fixed`; plan rows V09–V12 are `Pass` with `Implementer (self-check)`. The
worktree and local/remote branch were removed; web dependencies, build, test
results, and the crate target fixture were archived under
`/tmp/opencode/worktree-archive/1474-browser-credential-security`. The plan
remains `In Progress`; WP5 is next.

## Execution pass — WP5

The human approved continuing. The Planner created fix issue #1477 (`fix: trust
the full CA bundle and revoke the stored shell session`), added it to the board
as a `Behaviour Claim` in `In Progress` with `Start date` 2026-12-05, and
created the worktree `quant-rule--1477-ca-logout` on branch
`fix/1477-ca-logout`.

The implementation parses every certificate in `QUANTRULE_CA_CERT` and passes
the full set to the TLS roots. `auth logout` builds a client from the stored CLI
session token when one exists, so an environment or explicit token no longer
causes the wrong session to be revoked; an `auth.mode_disabled` refusal clears
the local files. A two-certificate public fixture and a stored-session-plus-env
test cover the paths.

The full workspace gate passed with 3,916 passed, 0 failed, and 50 ignored. PR
#1478 passed the `Gate`, `rust`, `web`, `web-e2e`, `web-cross-browser`, and
`plan_and_check` checks and merged at `b0df1e3c`. The findings
`AUD-2026-12-05-04` and `-19` are `Fixed`; plan rows V13/V14 are `Pass` with
`Implementer (self-check)`. The worktree and local/remote branch were removed;
the crate target fixture was archived under
`/tmp/opencode/worktree-archive/1477-ca-logout`. The plan remains `In
Progress`; WP6 is next.

## Execution pass — WP6

The human approved continuing. The Planner created fix issue #1480 (`fix: make
notification delivery durable and visible`), added it to the board as a
`Behaviour Claim` in `In Progress` with `Start date` 2026-12-05, and created the
worktree `quant-rule--1480-notification-delivery` on branch
`fix/1480-notification-delivery`.

The implementation gives `Notify` its own six-delivery limit and no dead-letter
exchange, acknowledges a malformed event, moves the control-plane topology to
generation 2, adds migration 10 with a `claimed_at` lease, reclaims a stale
pending email claim after ten minutes, and adds the queue to the definitions,
failover, and isolation checks. ADR-02 gains a dated addendum and the control
plane, manuals, and accounts config describe the submitting-profile fan-out, the
five-attempt cap, and the lease.

The full workspace gate passed with 3,923 passed, 0 failed, and 51 ignored;
`qr-governance check --all` passed. The composed email delivery and the opt-in
Postgres claim test were not run; the fast tier covers the handler, memory
store, queue arguments, migration ledger, and topology checks. PR #1481 passed
the `Gate`, `rust`, `web`, `web-e2e`, `web-cross-browser`, and `plan_and_check`
checks and merged at `a1b2bd10`. The findings `AUD-2026-12-05-18`, `-24`, and
`-28` are `Fixed`; plan rows V15–V17 are `Pass` with `Implementer (self-check)`.
The worktree and local/remote branch were removed; the crate target fixture was
archived under `/tmp/opencode/worktree-archive/1480-notification-delivery`. The
plan remains `In Progress`; WP7 is next.

## Execution pass — WP7

The Planner created #1483 (`fix: record every run manifest term in the erase
event`) and the worktree `quant-rule--1483-erase-term-manifest`. The
implementation added `RunManifest::keys`, selected `runs.runs.lease_term` in the
erase transaction, recorded the legacy key and every term, and deleted the same
set on the immediate path. The disposable Postgres run first failed on a
test-only pending-count assertion; #1485 corrected it and added the email-claim
suite to the tier. The 16-target Postgres tier passed. PR #1484 merged at
`9c385685`, then #1485 at `8994dcf6`. V18 is `Pass`; cleanup was completed.

## Execution pass — WP8

The Planner created #1486 (`fix: add session parity and complete the account
client contract`) and the worktree `quant-rule--1486-session-parity`. The
implementation added contract commands 93/94 (`auth session list/revoke`),
regenerated the shell/browser contract and docs, added `account.invalid` and the
missing `internal`/`auth.email_invalid` declarations, bounded token expiry,
rendered the declared account fields, added request rollback/generation guards,
and made the evidence detail omit `cancel` for a non-owner shared run. The full
gate passed 3,929/0/51; `bun test` 275 pass; Playwright 129 pass with 1 skipped.
PR #1487 merged at `d126a101`; V19–V27 are `Pass`; cleanup was completed.

## Execution pass — WP9

The Planner created #1488 (`fix: close the security review gate and reconcile
the living docs`) and the worktree `quant-rule--1488-security-release-docs`.
The implementation defined the security-review record kind and status table,
added verified addenda to both 2026-12-04 reviews, extended `release-audit` to
reject an unverified High/Major finding and require the note to name each
review, corrected the security/command-surface contracts and account examples,
refreshed the tag/count/release chain, and declared the two gateway variables.
The release-audit fixtures and variable test passed; the full gate passed
3,933/0/52; PR #1489 merged at `7f5396dd`; V28–V34 are `Pass`; cleanup was
completed.

## Verification closure — 2026-12-06

#1490 added the Playwright later-401 transition and the Postgres
`last_used_at` trigger test; it merged at `563a687d`. The disposable Postgres
tier passed 17 targets, the auth Playwright file passed 7 tests, and the full
Chromium suite passed 129 with 1 skipped. The local stack was rebuilt on current
main; `tools/test_tiers.sh composed` passed generation-2 queue isolation, the
Postgres tier, and v4/v5 two-run digest parity. The final full gate passed
3,933/0/53 and `qr-governance check --all` passed. The audit now records 33
`Fixed` findings and the plan is `Verified` with one accepted exception: the
human 2026-12-06 instruction authorized completion without a separate verifier
session, so independent finding verification remains a post-merge action and
findings stay `Fixed`, not `Verified`.

## Limitations

- The audit is a read-only static pass plus the full workspace gate. The browser
  suite, composed tier, HA lab, live SMTP, live Postgres, and Windows host were
  not run. The cross-service deletion and run-erase findings are proven by code
  paths; their regression tests require a shared object store and both service
  stores.
- External image assets, SBOM/CVE contents, and live release assets were not
  verified. The #1450 human acceptance was read from the GitHub issue comment,
  not from a repository record in the audit format.
- No independent human review occurred; no claim of exhaustive coverage is
  made.
