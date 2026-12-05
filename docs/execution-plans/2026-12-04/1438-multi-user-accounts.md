# Execution Plan — Multi-User Email Accounts, Private Profiles, Agent Tokens, and Result Emails

- Date: 2026-12-04 (UTC)
- Status: Verified (2026-12-05)
- Owner: Human
- Claim type: `Behaviour Claim`
- Workflow: Requirements & Design → Execution Plan → Security Review → Release
- Issues: #1438 (parent), #1439..#1451
- Release: v1.9.2 (2026-12-05)
- AI log: `docs/ai-transparency-log/2026-12-04/1438-multi-user-accounts.md`
- Decisions: `docs/adr/2026-12-04/01-email-accounts-user-owned-profiles.md`, `docs/adr/2026-12-04/02-notification-delivery.md`

## 1. Intent

QuantRule becomes a small multi-user research platform without becoming
multi-tenant. A user registers with an email, signs in through a one-time link
or code, owns private profiles, and can create a named agent token that works
without email. A user may opt in to receive a run or research result by email.
The model, strategy, execution, portfolio, and canonical digest do not change.

## 2. Scope

Included: email accounts, sessions, user-owned profiles, gateway ownership,
legacy claim, agent tokens, result emails, open/token/accounts modes, the dev
accounts stack with Mailpit, docs, and tests.

Excluded: teams, sharing, tenancy, roles, passwords, OAuth, account deletion,
email change in v1, per-profile agent tokens, stage and simulation emails.

## 3. Decisions

| ID | Decision |
|---|---|
| D1 | Replace the single-principal decision with user accounts; ADR-03 superseded, ADR-11 amended. |
| D2 | A user owns profiles; a profile remains organisational, never a tenant. |
| D3 | One-time link plus short code; no password. |
| D4 | Browser cookie; CLI/agent bearer; both hash tokens at rest. |
| D5 | Modes: open (loopback), token (legacy), accounts (new remote). |
| D6 | `QR_LEGACY_OWNER_EMAIL` claims unowned profiles at first verified login. |
| D7 | Named agent tokens are user-scoped and independently revocable. |
| D8 | Terminal events carry ids only; the gateway consumes the notify queue and sends. |
| D9 | `compose.accounts.yaml` and Mailpit are development-only. |
| D10 | `lettre` is the SMTP dependency. |

## 4. Work breakdown

| Slice | Paths | State |
|---|---|---|
| ADRs and docs | `docs/adr/2026-12-04/`, `docs/architecture/`, `docs/config/2026-12-04/accounts.md`, `docs/manual/`, `README.md`, `AGENTS.md`, `CHANGELOG.md` | Implemented |
| Gateway schema | `crates/quantrule-gateway/migrations/0008_accounts.sql`, `src/auth/`, `src/adapters/postgres/auth.rs` | Implemented |
| Gateway auth/mail | `src/config.rs`, `src/auth/{routes,mailer,middleware}.rs`, `src/server/` | Implemented |
| Ownership and legacy | `src/profile/`, `src/server/http.rs`, auth verify claim | Implemented |
| CLI | `src/auth_store.rs`, `src/session.rs`, `src/command/` | Implemented |
| Browser | `apps/web/src/lib/{auth.svelte.ts,LoginPanel,AccountPanel}`, `App.svelte` | Implemented |
| Contract | `contracts/client-surface.json`, generated tables | Generated |
| Notifications | `crates/quantrule-runtime/src/queue.rs`, evidence terminal publish, `crates/quantrule-gateway/src/notify.rs` | Implemented |
| Dev harness | `compose.accounts.yaml`, `tools/accounts/`, `Makefile` | Implemented |
| Verification | workspace tests, accounts smoke, browser e2e | Passed |

## 5. Acceptance criteria

- A new user can register and sign in from the browser and the CLI without a password.
- Two users cannot read each other's data by id or profile header.
- The configured legacy owner alone claims `default`.
- An agent token operates without email and is refused after revocation.
- An opted-in owner receives one result email; opt-out and non-owners receive none.
- Open and token modes still work.
- The canonical run digest is unchanged.
- Full gate, composed tier, accounts smoke, security review, changelog, and release note pass.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V-01 | Accounts | Parent and sub-issues exist and are linked | `gh issue list --search "multi-user"` | #1438..#1451 linked | #1438..#1451 created; linked in #1462 | Pass | Human | 2026-12-05 | — |
| V-02 | Accounts | ADR-03 superseded and ADR-11 amended | ADR files | Status links | Updated | Pass | Human | 2026-12-04 | — |
| V-03 | Accounts | Security/API/client/config docs updated | review | No stale single-principal claim | No stale claim | Pass | Human | 2026-12-04 | — |
| V-04 | Accounts | Contract generated with auth commands | `qr-governance contract check` | 92 commands, 118 views, 46 errors | 92/118/46 | Pass | Human | 2026-12-04 | — |
| V-05 | Accounts | Gateway migration fresh and existing DB | composed migration job | `0008` applied; `default` unowned | 0008 applied; legacy claimed | Pass | Human | 2026-12-04 | — |
| V-06 | Accounts | Request/verify link and code | `cargo test -p quantrule-gateway --test accounts` | Both transports work | Pass | Pass | Human | 2026-12-04 | — |
| V-07 | Accounts | Link/code single use and rate limit | same test | Second use 401; second request 429 | Pass | Pass | Human | 2026-12-04 | — |
| V-08 | Accounts | Cookie and bearer sessions | gateway auth tests | Cookie/token accepted; no token print | cookie + CLI observed | Pass | Human | 2026-12-04 | — |
| V-09 | Accounts | Cross-user profile refused | accounts test + smoke | 404 on other profile | Pass | Pass | Human | 2026-12-04 | — |
| V-10 | Accounts | Cross-user routes matrix | gateway route matrix | Every proxied route refuses | 37 path families refused | Pass | Human | 2026-12-05 | expanded in #1455 and #1462 |
| V-11 | Accounts | Legacy claim | accounts test | Legacy sees default; others do not | Pass | Pass | Human | 2026-12-04 | — |
| V-12 | Accounts | Open mode regression | gateway tests | `make up` unchanged | Pass | Pass | Human | 2026-12-04 | — |
| V-13 | Accounts | Token mode regression | auth_rotation tests | Shared bearer unchanged | Pass | Pass | Human | 2026-12-04 | — |
| V-14 | Accounts | CLI sign-in/session | shell tests | Session 0600; no token print | shell auth test passed | Pass | Human | 2026-12-04 | — |
| V-15 | Accounts | Agent token create/use/revoke | accounts smoke | Works; 401 after revoke | 17/17 checks pass | Pass | Human | 2026-12-04 | — |
| V-16 | Accounts | Browser login/account | Playwright | Link and code sign in; logout clears | 2/2 Playwright; cookie 200 | Pass | Human | 2026-12-04 | — |
| V-17 | Accounts | Result email opt-in | composed + Mailpit | One email with metrics/digest | alice email observed | Pass | Human | 2026-12-04 | — |
| V-18 | Accounts | Result email opt-out and dedupe | gateway test | No email; one row | opt-out observed | Pass | Human | 2026-12-04 | — |
| V-19 | Accounts | No cross-user email | smoke/composed | Bob has no Alice email | bob has no result email | Pass | Human | 2026-12-04 | — |
| V-20 | Accounts | Canonical digest unchanged | composed open vs accounts | Same digest | `sha256:d15bc64f…` on both | Pass | Human | 2026-12-04 | #1454 |
| V-21 | Accounts | `make accounts` starts | manual | Gateway 8081, Mailpit 8025 | stack healthy | Pass | Human | 2026-12-04 | — |
| V-22 | Accounts | Seed and smoke pass | `make accounts-seed`, `make accounts-smoke` | All checks PASS | 17/17 | Pass | Human | 2026-12-04 | — |
| V-23 | Accounts | Format/lint/tests | `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` | Clean/pass | all pass | Pass | Human | 2026-12-04 | — |
| V-24 | Accounts | Full gate | `tools/gate.sh` | Pass | gate passed | Pass | Human | 2026-12-04 | — |
| V-25 | Accounts | Composed tier | `tools/test_tiers.sh composed` | Pass | queue isolation, 15 Postgres targets, v4/v5 parity | Pass | Human | 2026-12-04 | #1454 |
| V-26 | Accounts | Security review | independent security record | No Critical | D1–D5 fixed; D6 fixed by the pepper; residual acceptance recorded on #1450 | Pass | Human | 2026-12-05 | #1450 |
| V-27 | Accounts | Changelog and release note | review | Present | v1.9.2 released 2026-12-05; image `sha256:0ab6adf5…`; SBOM/CVE assets | Pass | Human | 2026-12-05 | v1.9.0 and v1.9.1 superseded |


## Risks

- A missed ownership check leaks data. Mitigation: central check, route matrix, security review.
- Email compromise is account takeover. Residual risk; no second factor in v1.
- SMTP deliverability is operational. Mailpit tests the path; SPF/DKIM/DMARC are deployment docs.
- The gateway gains a queue consumer. It is accounts-mode only and can be extracted later.
- Legacy claim needs an explicit owner. Without it, `default` stays inaccessible.
- Result email is a convenience copy; the run record remains canonical.

## Follow-ups

- Email change with confirmation to both addresses, and account deletion.
- `__Host-` cookie prefix and per-IP sign-in limits.
- The email-change and deletion decisions remain outside v1; they are recorded
  as follow-up work rather than silently added to the accounts scope.

## Stop conditions

Stop on a cross-user read, a raw token in logs/output, a wrong legacy claim, an
open/token regression, a changed run digest, an unapproved dependency, or a
Critical security finding.

## Human gates

Plan approval, `lettre` approval, issue/commit/push/PR/merge/tag authorization,
residual-risk acceptance, and final release acceptance were recorded for v1.9.2.
The human remains the final authority for follow-up work.
