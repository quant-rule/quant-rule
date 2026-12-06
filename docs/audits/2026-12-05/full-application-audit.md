# Full-Application Audit — 2026-12-05

- Date: 2026-12-05 (UTC)
- Audit ID: `AUDIT-2026-12-05-full-application`
- Status: Published; 2 Critical, 15 Major, 14 Minor, and 2 Info findings; 33 are
  `Fixed` and 0 are `Triaged`; the remediation plan is `Verified`. Independent
  finding verification remains a post-merge action.
- Baseline: `main` at `a8c67da4639562e890d6554e387333d559d70d5d`
  (`v1.9.3-3-ga8c67da4`; clean working tree)
- Scope: the whole repository, with emphasis on the v1.9.0–v1.9.3 accounts,
  session, mail, and notification surface, the post-v1.8.0 client changes, and
  the living contracts that describe them. The 2026-12-03 and 2026-12-04 audits
  were rechecked where the accounts line touched their paths.
- Workflow: [`audit-workflow.md`](../../workflows/audit-workflow.md), Stage 1
  (Audit).
- Claim type: program audit; no model, strategy, edge, or profitability claim.
- Auditor: Audit Agent (AI), read-only pass. Area passes were delegated to
  separate agent sessions; the orchestrator re-read every included finding
  against `a8c67da4`. This is not an independent human review and is not
  claimed as exhaustive coverage.

## Summary

| Severity | Count |
|---|---:|
| Critical | 2 |
| Major | 15 |
| Minor | 14 |
| Info | 2 |

The baseline is a gated, clean tree. `tools/gate.sh` printed
`gate passed: full with CARGO_TARGET_DIR=target/gate`; 206 `test result:` lines
reported 3,902 passed, 0 failed, and 49 ignored. `qr-governance check --all`
printed `governance check ok`, and `qr-governance contract check` printed
`contract ok: 92 commands, 118 views, 46 errors`. The browser suite, composed
tier, HA lab, and Windows host were not run.

The first Critical is a cross-service content-addressed deletion path. The
data service and the evidence service share one object-store bucket and both
write blobs under `artifacts/{sha256}`. The evidence object-deletion sweep
revalidates only `runs.artifacts` and `stage.artifacts`; the data signal-artifact
retention revalidates only `catalog.artifacts`. Neither sees the other service's
live reference, so erasing or collecting one record can delete bytes that the
other service still serves. The 2026-12-03 Critical fixed the same class of
defect within evidence; this is the cross-service extension of it.

The second Critical is a fail-open startup path. An explicit
`QR_AUTH_MODE=token` with no bearer-token source leaves `authorize_token` passing
every request, and the loopback-only bind check applies only to open mode. A
gateway that an operator believes is token-protected can therefore serve every
profile and record without a credential.

The Major findings fall into seven groups:

1. **Accounts security.** A failed browser sign-out leaves the HttpOnly session
   cookie valid while the UI shows the login screen; no anti-framing header
   protects the one-click link confirmation; the shell's `QUANTRULE_CA_CERT`
   trusts only the first certificate in a bundle; the shell's credential temp
   files are created with default permissions before `chmod` (and have no ACL
   control on Windows); sign-in burns the one-time code before profile counts
   succeed; and closed registration still admits an unverified active user.
2. **Accounts governance.** The security contract's remote-gate table omits
   accounts mode and still says a remote gateway requires a bearer token. The
   two 2026-12-04 accounts security reviews are outside the audit record format
   and the release gate: they use `SEC-`/`D` IDs, `High/Medium/Low` severities,
   and `Accepted` statuses, so `release-audit` never checks them.
3. **Client parity and convergence.** Browser-only `/auth/sessions` management
   is undeclared and unreachable from the shell; a later 401 never returns the
   app to the login screen; the auth/account error lists omit real gateway codes;
   and the parity tests that claim every command exercise none of the ten auth
   or account commands.
4. **Contract truth.** The command-surface contract says the shell stores only
   the default profile and no token, and sends no `Authorization` without a
   token; in accounts mode the shell writes `session.json` and
   `pending-login.json` under `QUANTRULE_HOME` and sends the stored session.
5. **Retention completeness.** A Postgres run erase records only the legacy
   manifest key; current workers write the term key, so the term manifest is
   left behind.
6. **Notification delivery.** `notifications.gateway` inherits the work-queue
   delivery limit and dead-letter exchange, so after three failed sends the
   message dead-letters to a queue with no consumer; the queue is also outside
   the HA failover and definitions checks.
7. **Living-document truth.** Several living pages still name v1.8.0 as the
   current tag or supported release, and two account command examples use a
   flag the parser rejects.

The Minor findings also include two gateway auth-path reliability defects,
origin canonicalization, sign-in enumeration through a mail failure, an ADR
that describes an owner-only email model while the code fans out, a shared-run
cancel action that the server refuses, and several client-state and output-shape
gaps.

## Gate evidence

| Check | Observed |
|---|---|
| Baseline | `git rev-parse HEAD` → `a8c67da4639562e890d6554e387333d559d70d5d`; `git status --short --branch` → clean on `main`; `git describe --tags` → `v1.9.3-3-ga8c67da4` |
| Full gate | `tools/gate.sh` → `gate passed: full with CARGO_TARGET_DIR=target/gate` |
| Test totals | 206 `test result:` lines; 3,902 passed, 0 failed, 49 ignored |
| Governance | `qr-governance check --all` → `governance check ok` |
| Contract | `qr-governance contract check` → `contract ok: 92 commands, 118 views, 46 errors` |
| Browser | Not run; the local `full` gate does not run the browser suite |
| Composed, HA, Windows | Not run; no Compose stack, Swarm lab, or Windows host was started |

The gate was run on this commit before the audit document was written. The only
files added by this work item are this audit and its AI transparency log. No
code, test, registry, configuration, issue, or pull request was changed.

## Prior findings rechecked

The 2026-12-03 full-application audit records 31 findings `Verified`; the
2026-12-04 docs/code audit records 10 `Verified`; plans 1438, 1453, 1455, 1457,
and 1462 are `Verified`. This audit re-read the paths most relevant to the
accounts line and the prior retention, citation, strategy, and client fixes.
Those fixes are present: the stage manifest is term-scoped, the stage citation
insert locks the stage row, the run erase writes release tombstones, the
min-holding exit is latched, the per-trade risk cap is sized on the actual fill,
and the model registry formulas match the implemented predicates.

The new Critical is not a reversal of `AUD-2026-12-03-01`; that finding fixed
shared-object deletion **within** evidence. This audit finds the same defect
**across** the data and evidence services, whose object keys share one
`artifacts/{sha256}` namespace while their reference checks are service-local.

## Planner triage

Planner pass: 2026-12-05 (UTC). The human approved proceeding with the
remediation plan. Each of the 33 findings was re-read against `a8c67da4`; none is
`Stale` or `Duplicate`. The related prior findings are distinct in scope:
`AUD-2026-12-03-01` is same-service sharing, `AUD-2026-12-04-03` is the reverse
credential-storage claim at v1.8.0, `AUD-2026-12-03-10` is the audit state
machine, and `AUD-2026-12-04-08/09` are earlier release-wording records. All 33
findings were `Triaged`; after WP2 (`#1465`, PR `#1466`), WP1 (`#1468`, PR
`#1469`), WP3 (`#1471`, PR `#1472`), WP4 (`#1474`, PR `#1475`), WP5
(`#1477`, PR `#1478`), and WP6 (`#1480`, PR `#1481`), `-01`, `-02`, `-03`, `-04`,
`-05`, `-09`, `-17`, `-18`, `-19`, `-24`, `-25`, `-26`, `-27`, `-28`, `-29`, and
`-30` are `Fixed` and the other 17 remain `Triaged`. The plan is
[`full-application-audit-remediation.md`](../../execution-plans/2026-12-05/full-application-audit-remediation.md),
`Status: In Progress`; the WP1/WP3 open verification rows and the remaining WPs
are next.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-05-01 | Critical | evidence/data retention | Data and evidence share `artifacts/{sha256}` in one bucket, but the evidence deletion sweep and the data signal retention each revalidate only their own schema, so one service can delete bytes the other still owns | `crates/quantrule-service-api/src/manifest.rs:131`; `crates/quantrule-data-service/src/artifacts/routes.rs:126`; `compose.yaml:45`; `crates/quantrule-evidence-service/src/object_deletions.rs:92-115,168-260`; `crates/quantrule-data-service/src/artifacts/postgres.rs:374-385`; `docs/architecture/data-plane.md:39`; `docs/architecture/history-retention.md:86-89` | A data signal artifact and an evidence run artifact with identical bytes collide; erasing or collecting one leaves the other unreadable. The lost bytes are not recoverable from the record row | A / B / C | A + B | A run artifact and a data signal artifact with identical bytes; erase/collect one; the other still reads. The current tests cover only same-service sharing | Fixed | [#1468](https://github.com/quant-rule/quant-rule/issues/1468) / [#1469](https://github.com/quant-rule/quant-rule/pull/1469) |
| AUD-2026-12-05-02 | Major | client/security | Browser sign-out clears the local session on any logout failure, leaving a valid HttpOnly cookie; a reload signs the user back in | `apps/web/src/lib/auth.svelte.ts:101-112`; `apps/web/src/lib/AccountPanel.svelte:93-97`; `crates/quantrule-gateway/src/auth/routes.rs:318-343` | A shared workstation can be left in a state the user believes is signed out; the next load restores the session | A / B / C | A | Playwright aborts `POST /auth/logout`, signs in, clicks sign out, reloads, and asserts the session is still active; a unit test rejects `callVoid` | Fixed | [#1474](https://github.com/quant-rule/quant-rule/issues/1474) / [#1475](https://github.com/quant-rule/quant-rule/pull/1475) |
| AUD-2026-12-05-03 | Major | security/browser | The gateway and static client send no anti-framing header; the sign-in link confirmation is a one-click target | `crates/quantrule-gateway/src/server/routes.rs:87-107`; `crates/quantrule-gateway/src/static_files.rs:44-56`; `apps/web/src/lib/LoginPanel.svelte:98-103`; no `X-Frame-Options`/`frame-ancestors` in the tree | A malicious page can frame the gateway and make a user confirm an attacker-owned link, or click an authenticated action; the victim's data can land in the attacker's account | A / B / C | A | Response-header test for `/`, `/auth`, and `/api/v1/version`; a Playwright iframe test asserts the page is refused or framed only by the same origin | Fixed | [#1474](https://github.com/quant-rule/quant-rule/issues/1474) / [#1475](https://github.com/quant-rule/quant-rule/pull/1475) |
| AUD-2026-12-05-04 | Major | security/shell | `QUANTRULE_CA_CERT` is documented as a PEM bundle but `Certificate::from_pem` trusts only the first certificate | `crates/quantrule-shell/src/client.rs:66-74,237-242`; pinned `ureq-3.5.0/src/tls/cert.rs:53-58`; `docs/config/2026-11-23/ingress.md:195`; `crates/quantrule-shell/src/command/help.rs:100` | A bundle with more than one root or a rotation-overlap intermediate fails closed or trusts the wrong anchor; the shell and `tools/verify.sh` disagree about the same variable | A / B / C | A | A two-certificate fixture; a server signed by the second certificate connects, or a multi-cert file is rejected rather than truncated | Fixed | [#1477](https://github.com/quant-rule/quant-rule/issues/1477) / [#1478](https://github.com/quant-rule/quant-rule/pull/1478) |
| AUD-2026-12-05-05 | Major | security/shell | The session and pending-login temp files are created with default permissions and only then `chmod 600`; a failure leaves the temp file, and Windows has no mode enforcement | `crates/quantrule-shell/src/auth_store.rs:90-109,130-144`; `crates/quantrule-shell/src/auth_store.rs:116-123,175-182`; `docs/manual/17-accounts.md:21` | A local user can read a valid bearer session token during the write window or after a failed write; the documented mode 600 is not guaranteed on Windows | A / B / C | A + C | On Unix, create the temp with `OpenOptions::mode(0o600)` and assert the mode immediately; simulate chmod/rename failure and assert no temp remains; on Windows, the user-profile ACL is the recorded residual | Fixed | [#1474](https://github.com/quant-rule/quant-rule/issues/1474) / [#1475](https://github.com/quant-rule/quant-rule/pull/1475) |
| AUD-2026-12-05-06 | Major | security/docs | The security contract's remote-gate table lists only private network and bearer token, and says a remote gateway requires a bearer token; accounts mode is omitted from the gate table | `docs/architecture/security.md:18-31,55-60,80`; `docs/config/2026-12-04/accounts.md:12-15`; `crates/quantrule-gateway/src/config.rs:59-195` | An operator following the security contract can deploy the legacy shared token for a remote multi-user deployment, losing the user boundary that accounts mode provides | A / B / C | A | The gate table names open, token, and accounts; the token-only paragraphs are scoped to token mode; the accounts config is linked from the table | Fixed | [#1488](https://github.com/quant-rule/quant-rule/issues/1488) / [#1489](https://github.com/quant-rule/quant-rule/pull/1489) |
| AUD-2026-12-05-07 | Major | governance/records | The two 2026-12-04 accounts security reviews are outside the audit record format and the release gate: no `Status:` or `AUD-` IDs, `SEC-`/`D` IDs, `High/Medium/Low` severities, and `Accepted` statuses | `docs/audits/2026-12-04/accounts-closure-security-review.md:1-22`; `docs/audits/2026-12-04/multi-user-accounts-security-review.md:1-25`; `docs/workflows/recordkeeping.md:25`; `docs/audits/README.md:11-18`; `crates/quantrule-governance/src/checks/release_audit.rs:56-68,362+`; `docs/releases/2026-12-05/v1.9.3.md:16` | A High/Major security finding can be `Fixed` or `Accepted` and still pass `release-audit`; the v1.9.3 note names only the 2026-12-03 audit, so the new accounts findings are not mechanically checked | A / B / C | A + B | An `Open`/`Fixed` Major in a security-review table fails `release-audit`; the review statuses use `Verified` or `Won't fix (date, human)`; the release note names the review | Fixed | [#1450](https://github.com/quant-rule/quant-rule/issues/1450) / [#1488](https://github.com/quant-rule/quant-rule/issues/1488) / [#1489](https://github.com/quant-rule/quant-rule/pull/1489) |
| AUD-2026-12-05-08 | Major | client/contract | Browser-only `/auth/sessions` management is undeclared; the shell cannot list or revoke browser/CLI sessions, and the contract note points to `account show`, which shows no sessions | `contracts/client-surface.json` (`auth.token.list` notes); `crates/quantrule-gateway/src/server/routes.rs:36-37`; `apps/web/src/lib/AccountPanel.svelte:27-34,80-91`; `crates/quantrule-shell/src/command/auth_commands.rs:281-310`; `crates/quantrule-api/src/auth.rs` (`AccountView`) | A lost or stolen browser/CLI session can be revoked only from the browser; an agent cannot. The parity gate cannot see the undeclared route | A / B / C | A | `auth session list` and `auth session revoke` in the contract, shell, and browser; every `/auth/sessions` call maps to a contract route; a parity invocation test | Fixed | [#1486](https://github.com/quant-rule/quant-rule/issues/1486) / [#1487](https://github.com/quant-rule/quant-rule/pull/1487) |
| AUD-2026-12-05-09 | Major | client/security | No global 401 transition after mount; an expired or revoked session leaves the app and cached rows on screen, with only panel-local errors | `apps/web/src/App.svelte:62-84`; `apps/web/src/lib/auth.svelte.ts:43-56,115-118`; `apps/web/src/lib/api.ts:82-94`; `apps/web/src/lib/AccountPanel.svelte:80-90` | On a shared browser, the previous user's rows remain visible after session expiry; the user must reload to reach the login screen | A / B / C | A + B | A route-forced 401 on any panel returns the app to `LoginPanel`, clears the profile scope, and leaves no rows; a unit test drives the transition | Fixed | [#1471](https://github.com/quant-rule/quant-rule/issues/1471) / [#1472](https://github.com/quant-rule/quant-rule/pull/1472) |
| AUD-2026-12-05-10 | Major | contract/errors | The auth/account command error lists omit `internal` and `auth.email_invalid`, and `account.notify` returns `profile.invalid` for a malformed account body | `contracts/client-surface.json` (`auth.*`, `account.*` errors); `crates/quantrule-gateway/src/auth/routes.rs:198-203,380-385`; `crates/quantrule-gateway/src/auth/routes.rs` internal failure sites; `crates/quantrule-governance/src/contract/validate/mod.rs:90-92` | A client branching on the declared contract misses real failures; the wrong domain code for an account body is misleading, and the manual repeats the omission | A / B / C | A | A gateway store failure on each auth command returns a declared code; a malformed `account.notify` body returns a declared account code; a checker compares route failures with declarations | Fixed | [#1486](https://github.com/quant-rule/quant-rule/issues/1486) / [#1487](https://github.com/quant-rule/quant-rule/pull/1487) |
| AUD-2026-12-05-11 | Major | tests/parity | The tests named "every command" exercise none of the ten auth/account commands, and the email consumer/Postgres claim path has no test; comments still say 82 while the contract and assertions say 92 | `apps/web/src/lib/clientParity.test.ts:836-891`; `crates/quantrule-shell/tests/client_parity.rs:362-478`; `crates/quantrule-shell/tests/command_surface.rs:6`; `apps/web/README.md:51`; `crates/quantrule-gateway/src/notify.rs` (no `handle` test); `crates/quantrule-gateway/src/auth/store.rs:626-670` (memory only); `crates/quantrule-runtime/src/adapters/rabbitmq.rs:743-756` (work queues only) | Regressions in auth output, errors, token creation, session revocation, notification preferences, and email delivery pass every claimed test; the coverage claim is false | A / B / C | A + B | Count distinct commands invoked in each parity test; add an invocation for every command and a `notify::handle`/Postgres claim test; a new unimplemented command fails the coverage test | Fixed | [#1486](https://github.com/quant-rule/quant-rule/issues/1486) / [#1487](https://github.com/quant-rule/quant-rule/pull/1487) |
| AUD-2026-12-05-12 | Major | docs/security | The command-surface contract says the shell stores only the default profile, no token, and sends no `Authorization` without a token; in accounts mode it stores `session.json` and `pending-login.json` and sends the stored session | `docs/architecture/command-surface.md:174-196`; `docs/architecture/security.md:55-58`; `crates/quantrule-shell/src/auth_store.rs:18-20,85-109,125-143`; `crates/quantrule-shell/src/session.rs:57-74`; `docs/manual/17-accounts.md:21` | A security reviewer relying on the architecture contract underestimates credential and email persistence on disk; the contract and the manual contradict each other | A / B | A | The contract names the stored session, the pending email file, and the token precedence; the security page qualifies the token-mode paragraph; grep finds no "stores no token" claim | Fixed | [#1488](https://github.com/quant-rule/quant-rule/issues/1488) / [#1489](https://github.com/quant-rule/quant-rule/pull/1489) |
| AUD-2026-12-05-13 | Minor | docs/HTTP | The HTTP contract lists `GET/DELETE /auth/sessions/{id}`; the gateway implements `GET /auth/sessions` and only `DELETE /auth/sessions/{id}` | `docs/architecture/http-api.md:207-209`; `crates/quantrule-gateway/src/server/routes.rs:36-37`; `apps/web/src/lib/AccountPanel.svelte:29` | A client implemented from the contract calls a nonexistent collection read; the actual browser route is undocumented | A / B | A | Compare the HTTP API table with the gateway route table | Fixed | [#1486](https://github.com/quant-rule/quant-rule/issues/1486) / [#1487](https://github.com/quant-rule/quant-rule/pull/1487) |
| AUD-2026-12-05-14 | Minor | docs/release | Living pages still name v1.8.0 as current, previous, or supported: the changelog header, README release chain, support matrix, and registry status | `CHANGELOG.md:16,70-78`; `README.md:21`; `docs/config/2026-11-25/support-and-licence.md:4,18,65`; `docs/config/2026-11-24/registry.md:4`; `docs/config/README.md:29` | Two current tags and support windows appear in living docs; an operator cannot tell that v1.9.3 is supported | A / B | A | `grep` for v1.8.0 in the living release/support pages; `current-release` or a new check scans them | Fixed | [#1488](https://github.com/quant-rule/quant-rule/issues/1488) / [#1489](https://github.com/quant-rule/quant-rule/pull/1489) |
| AUD-2026-12-05-15 | Minor | docs/current status | `client.md` says 82 commands; the architecture status says 16 chapters while the manual has 17; the release narrative skips v1.7.0 | `docs/architecture/client.md:37`; `docs/architecture/README.md:45,59`; `docs/manual/README.md:4`; `docs/releases/README.md:99,147,188` | Readers and agents understate the command surface and manual, and skip a release | A / B | A | Counts match the contract/manual; the release chain includes v1.7.0 | Fixed | [#1488](https://github.com/quant-rule/quant-rule/issues/1488) / [#1489](https://github.com/quant-rule/quant-rule/pull/1489) |
| AUD-2026-12-05-16 | Minor | docs/manual | Two account examples use `auth token create --name`, which the parser rejects, and the manual's `account notify` example omits the `quantrule` prefix; the manual also promises the result email is never sent twice | `docs/manual/17-accounts.md:37,59,65`; `docs/config/2026-12-04/accounts.md:76,84`; `crates/quantrule-shell/src/command/parse/mod.rs:419-441`; `docs/architecture/security.md:108-110` | A user copying the agent-token example gets a usage error; the email guarantee is false after an accepted send | A / B | A | Run the examples; a shell parser test rejects `--name` and accepts the positional; the manual matches the security contract | Fixed | [#1488](https://github.com/quant-rule/quant-rule/issues/1488) / [#1489](https://github.com/quant-rule/quant-rule/pull/1489) |
| AUD-2026-12-05-17 | Minor | gateway/availability | The `last_used_at` refresh is on the session-authentication critical path; a failed write rejects a valid session | `crates/quantrule-gateway/src/adapters/postgres/auth.rs:437-450` | A transient write failure returns 500 for every authenticated request; a read-only or locked database path makes the app unavailable even though the session read succeeded | A / B | A | A store that fails the refresh but returns the session still authorizes; the refresh is best-effort or asynchronous | Fixed | [#1471](https://github.com/quant-rule/quant-rule/issues/1471) / [#1472](https://github.com/quant-rule/quant-rule/pull/1472) |
| AUD-2026-12-05-18 | Minor | gateway/email | A crash after `claim_email` leaves a `pending` row that redelivery cannot re-claim, so a result email is lost | `crates/quantrule-gateway/src/notify.rs:268-295`; `crates/quantrule-gateway/src/adapters/postgres/auth.rs:547-567` | The documented outbox retry does not cover the crash window; a terminal run can lose its result email | A / B | A | A store test with a pending claim older than a lease; the next claim succeeds; a failed send after a claim retries | Fixed | [#1480](https://github.com/quant-rule/quant-rule/issues/1480) / [#1481](https://github.com/quant-rule/quant-rule/pull/1481) |
| AUD-2026-12-05-19 | Minor | shell/session | `auth logout` can revoke the wrong session or leave the stored one: an explicit/environment token wins over the stored session, and `auth.mode_disabled` is not caught | `crates/quantrule-shell/src/command/auth_commands.rs:137-150`; `crates/quantrule-shell/src/session.rs:57-74`; `crates/quantrule-shell/src/auth_store.rs:111-123`; `crates/quantrule-gateway/src/auth/routes.rs:575-587`; `contracts/client-surface.json` (`auth.logout` notes) | A stored CLI session remains live after a logout that deletes its file and revokes the environment token instead; in open mode the file remains. The user believes the session is closed | A / B / C | A / B | A shell fixture with a stored session and an env token proves the stored token is revoked or the command refuses; an open gateway with a stored session removes the file | Fixed | [#1477](https://github.com/quant-rule/quant-rule/issues/1477) / [#1478](https://github.com/quant-rule/quant-rule/pull/1478) |
| AUD-2026-12-05-20 | Minor | client/token expiry | The browser token form has no `expires-days` control, and the shell accepts values above the contract maximum of 365 before the gateway clamps them | `apps/web/src/lib/AccountPanel.svelte:63-73,190-193`; `crates/quantrule-shell/src/command/parse/mod.rs:424-436`; `crates/quantrule-gateway/src/auth/routes.rs:487-490`; `contracts/client-surface.json` (`auth.token.create`) | Browser users cannot create short-lived tokens; shell users can request an expiry the server silently changes | A / B | A | A parser test rejects 366; a browser test creates with a non-default expiry and asserts `expires_at` | Fixed | [#1486](https://github.com/quant-rule/quant-rule/issues/1486) / [#1487](https://github.com/quant-rule/quant-rule/pull/1487) |
| AUD-2026-12-05-21 | Minor | client/state | `AccountPanel` has no request generation guard or rollback: a failed preference PATCH leaves the optimistic checkbox, and a late `load()` can overwrite a newer response | `apps/web/src/lib/AccountPanel.svelte:23-40,51-90` | The UI can show a preference that was never persisted or a stale account view | A / B | A | A failed PATCH reverts the checkbox; a delayed `/account` cannot overwrite the last PATCH | Fixed | [#1486](https://github.com/quant-rule/quant-rule/issues/1486) / [#1487](https://github.com/quant-rule/quant-rule/pull/1487) |
| AUD-2026-12-05-22 | Minor | client/output | The browser `auth status` omits registration and mail readiness; the shell `account show` omits profiles; `auth verify` prints a profile count | `contracts/client-surface.json` (`auth.status`, `account.show`, `auth.verify` outputs); `apps/web/src/lib/AccountPanel.svelte:119-121`; `crates/quantrule-shell/src/command/auth_commands.rs:129-134,295-307` | Declared output-shape parity is incomplete; users must run another command or the browser to see the missing fields | A / B | A | Contract-driven view test; shell output golden; browser assertions for registration/mail and profile rows | Fixed | [#1486](https://github.com/quant-rule/quant-rule/issues/1486) / [#1487](https://github.com/quant-rule/quant-rule/pull/1487) |
| AUD-2026-12-05-23 | Major | evidence/retention | Postgres run erase records only the legacy manifest key; current workers write only `manifest-{term}.json`, and the deferred erase path skips the route's immediate term-key delete, so the term manifest survives and is never swept | `crates/quantrule-evidence-service/src/postgres_erase.rs:144-150`; `crates/quantrule-backtest-service/src/backtest/worker.rs:510-517`; `crates/quantrule-evidence-service/src/routes/runs.rs:636-654`; `crates/quantrule-service-api/src/manifest.rs:114-132`; `docs/architecture/history-retention.md:59` | A successful erase leaves run metadata (id, digest, artifact names/hashes) in object storage; a cancelled or failed attempt can leave several term manifests. The live-byte deletion is unaffected, but the erase receipt is incomplete | A / B / C | A | A disposable-Postgres test creates a run, claims/computes a term, archives, erases, ages the event, runs `sweep_once`, and asserts the term key is absent | Fixed | [#1483](https://github.com/quant-rule/quant-rule/issues/1483) / [#1484](https://github.com/quant-rule/quant-rule/pull/1484) |
| AUD-2026-12-05-24 | Major | operations/email | The `notifications.gateway.g1` queue inherits the work-queue `x-delivery-limit=3` and DLX, so after three failed sends the email dead-letters to a queue with no consumer; the queue is also absent from the HA failover/definitions checks | `crates/quantrule-runtime/src/adapters/rabbitmq.rs:59,629-645`; `crates/quantrule-gateway/src/notify.rs:285-294`; `crates/quantrule-gateway/src/adapters/postgres/auth.rs:547-556`; `deploy/v3/queue-failover.sh:181`; `tools/queue-definitions.sh:4-5,301-304`; `docs/architecture/control-plane.md:71-78` | A transient relay/evidence failure can permanently lose the terminal email; the five-attempt log cap is unreachable; the HA tier can pass while the notification queue is missing or leaderless | A / B / C | A + B + C | A unit test asserts `queue_arguments(Notify)` has its own limit and no DLX; three failed sends then a good relay delivers on the fourth; the HA lists include the queue | Fixed | [#1480](https://github.com/quant-rule/quant-rule/issues/1480) / [#1481](https://github.com/quant-rule/quant-rule/pull/1481) |
| AUD-2026-12-05-25 | Critical | security/auth | Explicit `QR_AUTH_MODE=token` starts unauthenticated when no bearer-token source is configured: `authorize_token` passes every request when `token_source` is absent, and token mode is not loopback-restricted | `crates/quantrule-gateway/src/config.rs:105-125,213-232`; `crates/quantrule-gateway/src/bin/qr_gateway.rs:80-84`; `crates/quantrule-gateway/src/token.rs:68-98`; `crates/quantrule-gateway/src/auth/middleware.rs:46-49` | Every profile, run, dataset, and research record is served without a credential; an operator who selects token mode but omits the secret file can expose a non-loopback gateway | A / B / C | A + B | A config test rejects token mode without a bearer source; a router test with `AuthMode::Token` and `token_source: None` returns 401, not 200; startup fails when the source is absent | Fixed | [#1465](https://github.com/quant-rule/quant-rule/issues/1465) / [#1466](https://github.com/quant-rule/quant-rule/pull/1466) |
| AUD-2026-12-05-26 | Major | accounts/login | Sign-in consumes the one-time code before building profile summaries; a data, evidence, or simulation outage returns 503 and leaves no session, burning the code and link | `crates/quantrule-gateway/src/auth/routes.rs:213-228,259,280-283,589-628`; `crates/quantrule-gateway/src/profile/routes.rs:26-46`; `crates/quantrule-gateway/src/server/http.rs:25-35`; `apps/web/src/lib/auth.svelte.ts:43-55` | A transient dependency outage blocks login and forces a new code after the cooldown; the browser shows the login page while a valid cookie may remain from the previous session | A / B / C | B | A gateway test with a failing data/run/simulation counter returns 200 with a session and profiles; the current path returns 503 after consuming the code | Fixed | [#1471](https://github.com/quant-rule/quant-rule/issues/1471) / [#1472](https://github.com/quant-rule/quant-rule/pull/1472) |
| AUD-2026-12-05-27 | Major | accounts/registration | `QR_REGISTRATION=closed` is enforced only for unknown emails; an unverified `active` user created while open can still request and verify, contrary to "only an already verified user can sign in" | `crates/quantrule-gateway/src/auth/routes.rs:89-95`; `crates/quantrule-gateway/src/auth/model.rs:24-29`; `crates/quantrule-api/src/auth.rs:37-44`; `crates/quantrule-gateway/tests/accounts.rs:504-515` | Addresses pre-seeded while open become accounts after closure, defeating the operator's closure policy; each account gets its own empty profiles, so there is no cross-user data access | A / B / C | A / B | A fixture with an unverified active user under closed: the request returns 202 but sends no mail; the current path sends a code | Fixed | [#1465](https://github.com/quant-rule/quant-rule/issues/1465) / [#1466](https://github.com/quant-rule/quant-rule/pull/1466) |
| AUD-2026-12-05-28 | Minor | docs/privacy | ADR-02 and the manual describe an owner-only result email with a best-effort failure; the code sends only `run_id` and fans out to every submitting profile, with durable retries | `docs/adr/2026-12-04/02-notification-delivery.md:25,31,51-54`; `crates/quantrule-gateway/src/notify.rs:105-126`; `docs/manual/17-accounts.md:63-65`; `CHANGELOG.md` (v1.9.0 per-submitting-profile entry) | The human/auditor reads the wrong privacy and sharing contract; the ADR says sharing is out of scope while the code sends run content to every submitter | A / B / C | A / C | A reviewer confirms the payload and fan-out; the ADR is superseded or carries a dated addendum; the manual and HTTP contract agree | Fixed | [#1480](https://github.com/quant-rule/quant-rule/issues/1480) / [#1481](https://github.com/quant-rule/quant-rule/pull/1481) |
| AUD-2026-12-05-29 | Minor | gateway/origin | `origin_matches` compares raw strings; a valid `QR_PUBLIC_URL` with an explicit default port or uppercase host makes every cookie mutation 401 because browsers canonicalize the `Origin` header | `crates/quantrule-gateway/src/auth/middleware.rs:124-142`; `crates/quantrule-gateway/src/config.rs:247-264`; browser `Origin` serialization | Logout, account PATCH, profile create, and run submit fail for a legitimate configuration; the check fails closed, so there is no bypass | A / B / C | A | A unit test with `https://example.com:443` vs `https://example.com` and an uppercase host; the current check returns false | Fixed | [#1474](https://github.com/quant-rule/quant-rule/issues/1474) / [#1475](https://github.com/quant-rule/quant-rule/pull/1475) |
| AUD-2026-12-05-30 | Minor | accounts/enumeration | A known active address can return 503 `mail.unavailable` when the relay fails while an unknown address under closed registration returns 202, contradicting the "202 whether or not registered" guarantee | `crates/quantrule-gateway/src/auth/routes.rs:94-107,143-158`; `docs/architecture/http-api.md:220` | An account-existence oracle when the mailer fails; timing differs on a slow relay; the documented enumeration guarantee is false | A / B / C | A / B | A fake failing mailer returns 202 for both known and unknown-closed; a delayed-mailer timing test; the current known path returns 503 | Fixed | [#1465](https://github.com/quant-rule/quant-rule/issues/1465) / [#1466](https://github.com/quant-rule/quant-rule/pull/1466) |
| AUD-2026-12-05-31 | Minor | evidence/shared-run | A non-owner shared-run submitter is shown `cancel` even though the server allows only the owner; the detail computes status-only actions after masking the owner | `crates/quantrule-evidence-service/src/actions.rs:45-57`; `crates/quantrule-evidence-service/src/routes/runs.rs:705-710`; `crates/quantrule-evidence-service/src/runs/memory.rs:621-623`; `crates/quantrule-evidence-service/tests/shared_tests.rs:68-72` | A misleading control and a guaranteed 409; the server-side ownership fix is incomplete in the client contract | A / B / C | A | An evidence test where beta views alpha's queued shared run; the detail actions omit cancel; the current list includes it | Fixed | [#1486](https://github.com/quant-rule/quant-rule/issues/1486) / [#1487](https://github.com/quant-rule/quant-rule/pull/1487) |
| AUD-2026-12-05-32 | Info | browser/profile state | `profiles.svelte.ts` lacks the generation guard used by the other scoped stores; a stale `load()` can apply the previous user's profile list after a switch or sign-out, and `clearProfileScope` does not reset profiles | `apps/web/src/lib/profiles.svelte.ts:50-68`; `apps/web/src/lib/profileScope.svelte.ts:37-47`; compare `apps/web/src/lib/runs.svelte.ts:26-42` | Cross-user profile metadata (names/counts) can be shown briefly; the gateway still refuses cross-user records, so it is not a record leak | A / B | A + B | A deferred fetch resolves after sign-out and the items remain cleared; the current code overwrites them | Fixed | [#1486](https://github.com/quant-rule/quant-rule/issues/1486) / [#1487](https://github.com/quant-rule/quant-rule/pull/1487) |
| AUD-2026-12-05-33 | Info | config/variables | `QR_AUTH_PUBLIC_BIND` and `QR_SMTP_ALLOW_PLAINTEXT` are read by the gateway but absent from `KNOWN_VARIABLES`, so every startup warns that it is ignoring variables it actually uses | `crates/quantrule-gateway/src/bin/qr_gateway.rs:72`; `crates/quantrule-gateway/src/auth/mailer.rs:247`; `crates/quantrule-runtime/src/config/variables.rs:41-104,187-199` | False startup warnings hide real unknown-variable defects; no auth bypass | A / B | A | Startup with both variables shows no "ignoring unknown QR_*" warning; the config allowlist matches the gateway reads | Fixed | [#1488](https://github.com/quant-rule/quant-rule/issues/1488) / [#1489](https://github.com/quant-rule/quant-rule/pull/1489) |

## Critical detail

### AUD-2026-12-05-01 — cross-service content-addressed deletion

- **Expected invariant:** An object is deleted only when no live record in any
  service owns it. The architecture says a leaked object is safe and a missing
  shared object is not (`docs/architecture/cross-database-consistency.md:22`).
- **Observed:** The data service stores computed signal bytes at
  `artifacts/{sha256}` (`crates/quantrule-data-service/src/artifacts/routes.rs:126`).
  The evidence service stores run artifacts at the same key
  (`crates/quantrule-service-api/src/manifest.rs:131`). Compose gives every
  server service the one bucket `quantrule` (`compose.yaml:45`). The evidence
  sweep's owner check reads only `runs.artifacts` and `stage.artifacts`
  (`crates/quantrule-evidence-service/src/object_deletions.rs:92-115`). The data
  signal retention's sharing check reads only `catalog.artifacts`
  (`crates/quantrule-data-service/src/artifacts/postgres.rs:374-385`). Neither
  service reads, or can read, the other service's schema
  (`docs/architecture/history-retention.md:86-89` states the same-service rule
  only).
- **Root cause:** The object key is global, but the reference check is local to
  each owning service. A config upload may carry up to 32 arbitrary relative
  files (`crates/quantrule-data-service/src/configs/upload.rs:67-105`); the
  backtest workspace writes every uploaded file into the run bundle
  (`crates/quantrule-backtest-service/src/backtest/workspace.rs:70-77`), and
  `publish_artifacts` stores every bundle file under `artifacts/{sha256}`. A
  user can therefore place the exact bytes of a data signal artifact in a run
  config bundle (for example an extra `signal.json`), and the two services
  share one object. The first erase/collection deletes the shared key for both
  owners.
- **Impact:** A live run or signal can become unreadable after the other
  owner's erase or retention pass. The retention tombstone names the record,
  not the surviving consumer, so the loss is silent until the next read. This
  is data loss, not an orphan.
- **Options:**
  A. Namespace artifact keys per owner service (`data/artifacts/{sha256}`,
  `evidence/artifacts/{sha256}`, and corresponding stage keys) and update the
  writers and readers; retain the old keys as read-only history. This removes
  cross-service collision at the cost of duplicate bytes between services.
  B. Add one shared object-reference registry (a service-owned table or an
  internal reference route) that both services consult before deleting a key,
  with a grace period and a tombstone. This keeps global dedupe but adds a
  cross-service read on every delete and a new failure mode.
  C. Move all artifact deletion to one owner service that refcounts every
  `artifacts/{sha256}` key for both databases. This is the long-term correct
  owner but a larger migration.
- **Recommendation:** A now, B as the durable owner if global dedupe is
  required. C is a later architecture decision.
- **Verification:** Register identical bytes as a data signal artifact and an
  evidence run artifact in one test object store; erase/collect one; assert the
  other still reads. Repeat in the opposite direction. The current
  `retention_objects` and data-artifact tests cover only same-service sharing.
- **Links:** [`data-plane.md`](../../architecture/data-plane.md);
  [`history-retention.md`](../../architecture/history-retention.md);
  [AUD-2026-12-03-01](../2026-12-03/full-application-audit.md#aud-2026-12-03-01--object-deletion-can-remove-live-bytes).

### AUD-2026-12-05-25 — token mode can start with authentication disabled

- **Expected:** `QR_AUTH_MODE=token` refuses to start without a bearer token. If
  the source is absent, every gated request is `401`.
- **Observed:** `AuthConfig::from_env` accepts an explicit `token` mode with
  `bearer_configured=false` (`config.rs:105-125`). `qr_gateway.rs:80-84` asks
  `TokenSource::start` for the source; `with_reader` returns `None` when there is
  no path and no initial value (`token.rs:89-98`). `authorize_token` then passes
  every request (`middleware.rs:46-49`). `validate_auth_bind` restricts only
  open mode (`config.rs:213-232`), so token mode can bind a non-loopback host.
- **Impact:** An operator who selects token mode but omits
  `QR_BEARER_TOKEN_FILE` serves every profile, run, dataset, and research route
  without a credential. The gateway believes it is token-protected; the failure
  is silent. A non-loopback bind exposes the deployment.
- **Options:** A. Reject token mode when `bearer_configured` is false in
  `AuthConfig::from_env`. B. Fail startup when `TokenSource::start` returns
  `None` for token mode. C. Make `authorize_token` return `401`/`500` when no
  source exists. A + B fix the configuration; C is defense in depth.
- **Recommendation:** A + B, with C as the request-gate backstop.
- **Verification:** A config unit test rejects token mode with no file; a router
  test with `AuthMode::Token` and `token_source: None` returns `401`, not `200`;
  a startup test with mode token and no secret exits non-zero.
- **Links:** [`accounts.md`](../../config/2026-12-04/accounts.md).

## Major detail

### AUD-2026-12-05-02 — a failed sign-out leaves the cookie valid

- **Expected:** The login screen means the server session is gone. `logout()`
  matches the shell, which clears local state only on success or an already
  refused session.
- **Observed:** `apps/web/src/lib/auth.svelte.ts:101-112` catches every non-401
  error, sets an error, and then unconditionally sets `session: null`.
  `AccountPanel.svelte:93-97` clears profiles and the scope. The gateway sends
  the clearing `Set-Cookie` only on a successful logout
  (`crates/quantrule-gateway/src/auth/routes.rs:318-343`).
- **Impact:** A transport failure or gateway 5xx shows the login screen while
  the HttpOnly cookie remains valid until the session TTL. A reload restores the
  account. On a shared workstation the next person can recover the session.
- **Options:** A. Clear local state only on 2xx/401; keep the session and show a
  retryable error on other failures. B. Keep the local clear but block the app
  with a "sign-out not confirmed" state and retry. C. Add a server-side
  revoke-on-next-request tombstone.
- **Recommendation:** A.
- **Verification:** Playwright aborts the logout request, clicks sign out,
  reloads, and asserts the session is active; a unit test rejects `callVoid`.

### AUD-2026-12-05-03 — the gateway is framable

- **Expected:** The browser client and the sign-in page are not embeddable by
  another origin. A login-link confirmation is user intent, not a clickjack.
- **Observed:** `crates/quantrule-gateway/src/server/routes.rs:87-107` builds the
  router without a security-header layer; `static_files.rs:44-56` returns only
  content type and cache headers. `LoginPanel.svelte:98-103` renders a
  one-click "Continue with link" after any `#token=` fragment. There is no
  `X-Frame-Options` or `Content-Security-Policy: frame-ancestors` in the tree.
- **Impact:** A malicious page can frame the gateway and set the iframe `src` to
  its own link token. A clickjacked user signs into the attacker's account and
  may enter research data into it; the attacker can read it later. The same
  frame can click authenticated actions.
- **Options:** A. Send `X-Frame-Options: DENY` and
  `Content-Security-Policy: frame-ancestors 'none'` from the gateway on every
  response. B. Require the v3 ingress to add them and document that the gateway
  is not exposed directly; the supported single-host Compose has no ingress.
  C. Add a per-page anti-framing nonce; not a substitute for A.
- **Recommendation:** A. It covers the supported local Compose stack and the
  ingress profile.
- **Verification:** A header test for `/`, `/auth`, and `/api/v1/version`; a
  Playwright test that an iframe is refused.

### AUD-2026-12-05-04 — a PEM bundle is truncated to one certificate

- **Expected:** `QUANTRULE_CA_CERT` names a CA bundle; every certificate in it
  is trusted, as `curl --cacert` and `tools/verify.sh` do.
- **Observed:** `client.rs:66-74` calls `load_ca`; `load_ca:237-242` calls
  `Certificate::from_pem`. The pinned `ureq-3.5.0` documents that this is
  "parse_pem followed by picking the first certificate"
  (`ureq-3.5.0/src/tls/cert.rs:53-58`).
- **Impact:** A bundle with a root and an intermediate, or a rotation overlap,
  silently trusts only the first. A server signed by any later certificate
  fails closed; an operator believes the bundle is fully trusted.
- **Options:** A. Iterate `ureq::tls::parse_pem` and pass every certificate to
  `RootCerts::from`; fail when none are found. B. Reject a multi-certificate file
  with a clear error and document single-certificate support. C. Install the
  private CA in the platform trust store.
- **Recommendation:** A.
- **Verification:** A two-certificate fixture; a handshake against a server
  signed by the second, or a rejection that is explicit rather than silent.

### AUD-2026-12-05-05 — credential temp files are briefly or permanently readable

- **Expected:** A session token is never readable by another local user, and a
  failed write leaves no credential. The manual says mode 600.
- **Observed:** `auth_store.rs:101-108` writes `session.json.tmp` with
  `fs::write` (process umask, commonly 0644), then `set_permissions(0o600)`,
  then renames. `:130-143` does the same for `pending-login.json.tmp`. A failed
  `set_permissions` or `rename` returns without removing the temp; `clear()`
  removes only the final files. The mode calls are `#[cfg(unix)]`; Windows gets
  inherited ACLs. `docs/manual/17-accounts.md:21` promises mode 600 without a
  platform qualification.
- **Impact:** A local user can read a valid bearer token during the write
  window; an interrupted write can leave the token readable indefinitely. On
  Windows the claim is not enforced at all.
- **Options:** A. Create the temp with `OpenOptions::new().write(true).create_new(true).mode(0o600)`
  on Unix, remove it on any subsequent error, and create `QUANTRULE_HOME` as
  0700. B. Use a dependency that creates private temp files (requires approval).
  C. Add Windows ACL/DPAPI handling or document and accept the Windows residual.
- **Recommendation:** A + C. A is the Unix fix; C is the supported-platform
  Windows decision.
- **Verification:** Assert the temp mode immediately after creation; simulate
  chmod/rename failure and assert no temp; `icacls` on a Windows session file.

### AUD-2026-12-05-06 — the security gate table omits accounts

- **Expected:** The remote exposure table names every supported gate, including
  the email-accounts gate that provides user isolation.
- **Observed:** `docs/architecture/security.md:26-31` lists only private network
  and bearer token; `:55-60` describes the browser localStorage token and says
  the shell "stores it in no file"; `:80` says the gateway "requires a bearer
  token" on a LAN or the internet. Section 1 (`:18-22`) correctly says a remote
  deployment uses email accounts and that the legacy token is not a principal.
- **Impact:** An operator following the gate table can deploy the shared token
  for a remote multi-user deployment, losing the user boundary the release
  added. The token-only paragraphs also contradict the accounts storage.
- **Options:** A. Add an accounts row and qualify the token paragraphs as token
  mode; link the accounts config from the table. B. Split section 2 into open,
  token, and accounts subsections. C. Keep section 2 token-only and add an
  explicit accounts recommendation paragraph.
- **Recommendation:** A.
- **Verification:** The gate table names all three modes; the accounts config is
  linked; the token statements are scoped.

### AUD-2026-12-05-07 — the accounts security reviews are outside the release gate

- **Expected:** A Critical/Major finding on a release note dated 2026-12-03 or
  later is `Verified` or a dated human `Won't fix`, and the release gate checks
  every audit record.
- **Observed:** `docs/audits/2026-12-04/accounts-closure-security-review.md`
  uses `D1`–`D6` with `Fixed`/`Accepted residual`; the multi-user review uses
  `SEC-01`–`SEC-09` with `High/Medium/Low` and `Accepted`. Neither has a
  `- Status:` line or `AUD-` IDs. `release_audit` collects only `AUD-` rows and
  matches `Critical`/`Major` (`release_audit.rs:56-68,362+`). The v1.9.3 note
  names only `AUDIT-2026-12-03-full-application` and points residual acceptance
  to #1450 (`docs/releases/2026-12-05/v1.9.3.md:16`).
- **Impact:** A new High/Major security finding can remain `Fixed`/`Accepted`
  and pass the release gate; the release note's audit status does not cover the
  accounts review. The human acceptance is on a GitHub issue comment, not in a
  repository record with the required date and status.
- **Options:** A. Define a security-review record kind with its own format,
  status vocabulary, and index, and make `release-audit` check it. B. Convert
  the reviews to audit documents with `AUD-` IDs and `Verified` or dated human
  `Won't fix` statuses. C. Move them out of `docs/audits` and add a release-note
  security status that the checker validates.
- **Recommendation:** A + B if these are audit findings; A alone if a separate
  security record is intended.
- **Verification:** An `Open`/`Fixed` High finding fails `release-audit`; the
  review statuses use the audit vocabulary; the release note names the review.
- **Links:** [#1450](https://github.com/quant-rule/quant-rule/issues/1450).

### AUD-2026-12-05-08 — browser-only session management is undeclared

- **Expected:** Every capability one client reaches is reachable from the other,
  and every route a client calls is in the contract.
- **Observed:** `AccountPanel.svelte:27-34` calls `GET /auth/sessions`;
  `:80-91` calls `DELETE /auth/sessions/{id}`. The contract note says
  "browser and CLI sessions are on account show"
  (`contracts/client-surface.json`, `auth.token.list`), but `AccountView` has no
  sessions and `account.show` prints no sessions. The shell has no session
  subcommand. The gateway routes exist (`routes.rs:36-37`) but are absent from
  the contract.
- **Impact:** A stolen browser/CLI session can be revoked only from the browser.
  The shell and an agent cannot inspect or revoke it, and the contract
  misdirects them. The parity gate cannot see the undeclared route.
- **Options:** A. Add `auth session list` and `auth session revoke` as
  contract commands, with shell parser/help/dispatch and browser bindings.
  B. Remove the browser session table and the `/auth/sessions` calls, and
  correct the note. C. Keep browser-only behavior with a human-approved waiver
  and a tracked issue; not a completed capability.
- **Recommendation:** A.
- **Verification:** Every `/auth/sessions` call maps to a contract route;
  `qr-governance contract check`; a parity test invokes both client paths.

### AUD-2026-12-05-09 — a later 401 never returns to the login screen

- **Expected:** An expired or revoked session clears the account state and shows
  the login screen, as the initial mount does.
- **Observed:** `App.svelte:62-84` reads `/auth/session` only on mount.
  `auth.svelte.ts:43-56` handles a 401 only in `loadSession`; `clear()` at
  `:115-118` has no callers. `api.ts:82-94` raises `ApiError`; there is no
  global transition. `AccountPanel.svelte:80-90` can revoke the current session
  and then only sets a local error.
- **Impact:** On a shared browser, the previous user's rows and navigation
  remain after expiry or self-revocation; the user must reload. Stale data can
  be read on screen.
- **Options:** A. Add a central 401 handler that clears auth, profile scope, and
  shows the login screen. B. Also revalidate on focus/visibility and periodically.
  C. Hide the self-revoke button only; does not fix expiry.
- **Recommendation:** A + B.
- **Verification:** A route-forced 401 returns to `LoginPanel` and clears rows;
  a unit test drives the transition.

### AUD-2026-12-05-10 — the auth/account error lists are incomplete or wrong

- **Expected:** The contract's `errors` list is the complete set of stable codes
  a command can return.
- **Observed:** The auth/account commands omit `internal` while the handlers
  return it at many sites (`auth/routes.rs:64,70,82,93,100,...`). `auth.verify`
  can return `auth.email_invalid` (`:198-203`) but does not declare it.
  `account.notify` maps a malformed body to `profile.invalid` (`:380-385`), a
  profile-domain code, and does not declare it. `auth.status` declares
  `internal` while most of the new surface does not.
- **Impact:** A client branching on the declared contract misses failures; the
  wrong domain code for an account body is misleading. The manual repeats the
  incomplete lists.
- **Options:** A. Add `internal` where the handler can return it, add
  `auth.email_invalid`, and use a declared account code for the bad body.
  B. Declare `internal` as a universal error in the contract schema and stop
  enumerating it per command. C. Map internal failures to `service.unavailable`;
  semantically weaker.
- **Recommendation:** A + B (A for the domain codes, B for the universal code).
- **Verification:** Compare each auth route's failure sites with its declared
  list; a store-failure test returns a declared code.

### AUD-2026-12-05-11 — the parity tests do not cover the accounts surface

- **Expected:** A test named "every command" invokes every command, or its name
  states the narrower scope.
- **Observed:** `apps/web/src/lib/clientParity.test.ts:836-891` invokes 15
  commands, none auth/account; `crates/quantrule-shell/tests/client_parity.rs:362-478`
  invokes 21, none auth/account. The shell test comment says "full 82-command
  surface" while line 478 asserts 92. `command_surface.rs:6` says 82;
  `apps/web/README.md:51` says 82. `tests/auth.rs` covers only six of the ten
  auth/account commands; no e2e covers token create/list/revoke or preferences.
  `notify::handle` has no test; `auth/store.rs:626-670` exercises only the memory
  store, not the Postgres claim/finish path; the RabbitMQ argument test covers
  only the three work queues, so the notify queue's inherited limit is untested.
- **Impact:** Regressions in the new commands and the email delivery path pass
  every claimed parity test. The suite gives false confidence for the accounts
  surface.
- **Options:** A. Add auth/account fixtures and both-client invocations for all
  ten commands; add a coverage assertion that every contract command has an
  invocation. B. Add targeted cross-client tests and rename the broad tests to
  their true scope. C. Add a governance checker that fails an uninvoked command.
- **Recommendation:** A + B + C.
- **Verification:** Count distinct commands invoked; add a failing invocation
  for an unimplemented command; `bun test` and `cargo test -p quantrule-shell`.

### AUD-2026-12-05-12 — the command-surface contract denies the stored session

- **Expected:** The command-surface contract describes the shell's actual state
  and token precedence in accounts mode.
- **Observed:** `docs/architecture/command-surface.md:174-182` says the shell
  falls back only to `QUANTRULE_TOKEN`/`QUANTRULE_TOKEN_FILE` and "with no
  token, it sends no `Authorization` header"; `:195-196` says it stores only the
  local default profile and "no token". `docs/architecture/security.md:55-58`
  says the shell "stores it in no file." The shell loads
  `session.json` (`auth_store.rs:18-20,85-109`), writes `pending-login.json`
  (`:125-143`), and sends the stored session when no explicit/environment token
  exists (`session.rs:57-74`). The manual correctly says the session is stored
  at `$QUANTRULE_HOME/session.json` (`docs/manual/17-accounts.md:21`).
- **Impact:** A security reviewer relying on the architecture contract
  underestimates credential and email persistence on disk; the contract and the
  manual contradict each other; `auth logout` behavior is misdescribed.
- **Options:** A. Update the contract to name the stored session and the pending
  email file, and scope the token-only paragraph. B. Remove the unqualified
  storage sentence and point to the manual and `help`.
- **Recommendation:** A.
- **Verification:** The contract, security page, and manual agree; grep finds no
  "stores no token"/"stores it in no file" claim.

### AUD-2026-12-05-23 — a run erase leaves its term manifest

- **Expected:** An erase records every object key the run owns, as the stage TTL
  does (`StageManifest::keys`). The 2026-12-03 fix made run manifests
  term-scoped so a stale attempt cannot overwrite the live one.
- **Observed:** `postgres_erase.rs:144-150` records only
  `RunManifest::key(&run_id)` (the legacy `manifest.json`) and blob keys. Current
  workers write only `RunManifest::term_key(&run_id, term)`
  (`backtest/worker.rs:510-517`). The route deletes both keys only on the
  non-deferred path (`routes/runs.rs:636-654`); a Postgres erase sets
  `deferred_objects` and leaves the term key to the sweep, but the event does
  not name it. The sweep's classifier supports term manifests
  (`object_deletions.rs:55-89`), so the omission is in the event, not the sweep.
- **Impact:** A successful erase leaves the run's current and prior-attempt
  manifests in object storage. They carry the run id, digest, and artifact
  names, sizes, and hashes; they are metadata, not live artifact bytes. The
  receipt understates what remains.
- **Options:** A. Add `RunManifest::keys(run_id, lease_term)` (legacy plus terms
  1..=term), select the row's lease term in the erase transaction, and record
  every key. B. Record only the current term key. C. Delete the term key in the
  route after the commit; the deferred sweep still needs the event.
- **Recommendation:** A.
- **Verification:** A disposable-Postgres test creates a run, claims/computes a
  term, archives, erases, ages the event, runs `sweep_once`, and asserts the
  term key is absent. The existing `retention_objects` tests use only the base
  key.

### AUD-2026-12-05-26 — sign-in burns the code before profile counts succeed

- **Expected:** A successful code verification creates the session even when a
  dependency used only for display counts is unavailable.
- **Observed:** `verify_login` consumes the login at
  `auth/routes.rs:213-228`; it builds profile summaries at `:259` and creates the
  session only at `:280-283`. `profiles_for_user` (`:589-628`) calls `summary`
  (`profile/routes.rs:26-46`), which calls dataset, run, and simulation counts;
  any service failure is mapped to `503` (`server/http.rs:25-35`). The code and
  link are single-use, so a 503 leaves no retry.
- **Impact:** A transient data/evidence/simulation outage blocks sign-in and
  burns the one-time credential. The browser shows the login page while a
  previous session cookie may still be valid.
- **Options:** A. Create the session before the summaries and make the counts
  best-effort. B. Return a light profile reference (id/name) in
  `VerifyLoginResponse`, keeping counts for `/account` and `/profiles`. C. Retry
  the counts; still blocks the login. B is the clean boundary; A is the smaller
  change.
- **Recommendation:** B, or A if the response shape must stay unchanged.
- **Verification:** A gateway test with a `DataClient`/counter returning
  `ClientError::Unreachable`; a successful verify returns a session and profiles;
  the current path returns 503 and no session.

### AUD-2026-12-05-27 — closed registration admits an unverified active user

- **Expected:** `QR_REGISTRATION=closed` means only an already verified user can
  sign in (`crates/quantrule-api/src/auth.rs:37-44`).
- **Observed:** `allowed` treats any `status == "active"` user as eligible
  (`auth/routes.rs:89-95`); `is_active` checks only the status
  (`auth/model.rs:24-29`). A user created while registration was open remains
  active with `email_verified_at = None`; after closure, the request and verify
  paths still send and accept a code. The only closed-mode test uses an unknown
  address (`gateway/tests/accounts.rs:504-515`).
- **Impact:** Addresses pre-seeded while open become accounts after closure,
  defeating the operator's admission policy. The new account has its own empty
  profiles, so there is no cross-user data access.
- **Options:** A. Require `email_verified_at.is_some()` for an existing user
  under closed registration. B. Create users as pending and exclude pending
  under closed. C. Document closed as unknown-email-only (a contract change).
- **Recommendation:** A or B.
- **Verification:** A fixture with an unverified active user under closed: the
  request returns 202 but sends no mail; the current path sends a code.

### AUD-2026-12-05-24 — a notification email dies after three failed deliveries

- **Expected:** The notification queue has its own retry policy, and a terminal
  email is retried up to the five-attempt email-log cap; a dead-letter
  notification is visible to an operator.
- **Observed:** `queue_arguments` applies `x-delivery-limit=3` and the DLX to
  every non-dead-letter queue, including `Notify`
  (`adapters/rabbitmq.rs:629-645`; `DELIVERY_LIMIT=3` at `:59`).
  `notify.rs:285-294` returns an error and expects the queue to redeliver; the
  email log allows attempts below five (`adapters/postgres/auth.rs:547-556`).
  After three failed deliveries RabbitMQ dead-letters the message to
  `quantrule.runs.dlx` / `runs.dead-letter`, which has no consumer. The
  control-plane document says only the three work queues declare the limit
  (`control-plane.md:73-78`), and the HA failover/definitions checks omit
  `notifications.gateway` (`queue-failover.sh:181`;
  `queue-definitions.sh:301-304`).
- **Impact:** A transient relay or evidence failure loses the terminal email
  after three attempts; the five-attempt cap is unreachable; the HA tier passes
  while the notification queue is missing or leaderless.
- **Options:** A. Exclude `Notify` from the work-queue limit/DLX (new queue
  generation) and use the email log as the cap. B. Give `Notify` its own limit
  above five and add a dead-letter consumer/replay. C. Add the queue to both HA
  checks or derive the list from `QueueKind::ALL`. A + B fix delivery; C fixes
  HA visibility.
- **Recommendation:** A + B + C. If the topology cannot change, B is the
  minimum.
- **Verification:** A unit test on `queue_arguments(Notify)` (the current test
  only checks the three work queues); a composed test with three failed sends
  then a good relay delivers on the fourth/fifth; the HA lists include the
  queue.

## Minor detail

### AUD-2026-12-05-13 — the HTTP session route is misstated

`docs/architecture/http-api.md:207-209` lists `GET/DELETE /auth/sessions/{id}`.
The gateway has `GET /auth/sessions` and `DELETE /auth/sessions/{id}`
(`routes.rs:36-37`); the browser list calls the collection read
(`AccountPanel.svelte:29`). Correct the table and, if desired, generate it from
the router. Verification: compare the table with the route table.

### AUD-2026-12-05-14 — living release status is stale

The changelog header still says "The current tag is `v1.8.0`"
(`CHANGELOG.md:16`); the v1.9.0 section has an unheaded bullet list and a second
`### Fixed` (`:70-78`); `README.md:21` calls v1.8.0 "the previous release"
while v1.9.2 is; the support contract and the registry status say "Current for
v1.8.0" (`support-and-licence.md:4,18,65`; `registry.md:4`) while the config
index says support is current for v1.9.3 (`docs/config/README.md:29`).
Update the living status lines; keep historical notes historical.

### AUD-2026-12-05-15 — current counts and release order drift

`docs/architecture/client.md:37` says 82 commands; the contract and both clients
have 92. `docs/architecture/README.md:45` says the manual was 16 chapters while
`:59` and `docs/manual/README.md:4` say 17. `docs/releases/README.md:99` jumps
from v1.8.0 to v1.6.3; the same document's map and section 5 include v1.7.0.
Update the counts and the chain, or point to the authoritative map.

### AUD-2026-12-05-16 — account examples and the email guarantee

`docs/manual/17-accounts.md:37` and `docs/config/2026-12-04/accounts.md:84` use
`auth token create --name`, which the parser rejects; the positional is
`auth token create <name>` (`parse/mod.rs:419-441`). The manual's
`account notify` example at `:59` omits the `quantrule` prefix. `:65` says the
same email is not sent twice; the security contract and v1.9.0 note say a retry
after an accepted send can duplicate one email. Correct the examples and the
guarantee.

### AUD-2026-12-05-17 — `last_used_at` is on the auth critical path

`crates/quantrule-gateway/src/adapters/postgres/auth.rs:437-450` returns an error
when the best-effort `last_used_at` update fails, so a valid session is rejected
with `500`. Make the refresh best-effort (log and continue) or asynchronous.
Verification: a store that fails the update but returns the session still
authorizes.

### AUD-2026-12-05-18 — a pending email claim is not retried

`notify.rs:268-295` claims the email, sends, and finishes. `claim_email` only
reclaims a `failed` row (`adapters/postgres/auth.rs:547-567`). A crash after the
claim leaves `pending` forever; the redelivered queue message cannot claim it and
the result email is lost. Add a claim lease/expiry or treat a stale `pending` as
retryable. Verification: a stale pending row is claimable on the next pass.

### AUD-2026-12-05-19 — `auth logout` can target the wrong session

`Session::new` selects `--token`, then the environment, then the stored session
(`session.rs:57-74`). `auth_logout` uses that client and then deletes the stored
session file (`auth_commands.rs:137-150`, `auth_store.rs:111-123`). With both an
environment token and a stored session, it revokes the environment token and
deletes the file, leaving the stored CLI session live. In open mode the handler
returns `auth.mode_disabled` (`auth/routes.rs:575-587`), which is not caught, so
the file remains. Revoke the stored session explicitly when one exists, and
clear it on every refusal; or log out both and report each. Verification: a
shell fixture with a stored session and an env token; the stored token is
revoked or the command refuses; an open gateway with a stored session removes
the file.

### AUD-2026-12-05-20 — token expiry is not exposed or bounded at the client

The browser form sends only the name (`AccountPanel.svelte:63-73,190-193`); the
contract has `--expires-days`. The shell parser accepts any `u32` above zero
(`parse/mod.rs:424-436`); the contract maximum is 365 and the gateway clamps to
its configured TTL (`auth/routes.rs:487-490`). Add the form field, enforce
1..=365 in the parser, and keep the gateway clamp as defense.

### AUD-2026-12-05-21 — account actions are not request-ordered

`AccountPanel.svelte:23-40` has no generation guard; a late `load()` can
overwrite a newer PATCH. `:51-60` leaves the optimistic checkbox after a failed
PATCH; `:63-90` does not clear a prior error or token on success. Add a
generation/abort per action, revert on failure, and disable controls in flight.
Verification: a failed PATCH reverts; a delayed load cannot overwrite the last
PATCH.

### AUD-2026-12-05-22 — declared auth output is not fully rendered

The browser `AccountPanel` shows only the mode (`:119-121`); the `auth.status`
contract includes registration and mail readiness. The shell `account show`
prints email, user, and preferences but no profiles
(`auth_commands.rs:295-307`), while the contract includes profiles. The shell
`auth verify` prints a profile count (`:129-134`), not the profiles. Render the
declared fields or narrow the contract with human approval.

### AUD-2026-12-05-28 — the ADR describes an owner-only email model

`docs/adr/2026-12-04/02-notification-delivery.md:25,31,51-54` says the payload
carries `profile_id` and status, a send failure is recorded and logged, and the
first version emails the first submitting profile only, with sharing out of
scope. `notify.rs:105-126` publishes `run_id` only and fans out to every
submitter; the v1.9.0 changelog records per-submitting-profile emails and
retries. The manual says the terminal run sends one email to the owner
(`docs/manual/17-accounts.md:63-65`). Supersede or add a dated addendum to ADR-02
and reconcile the manual and HTTP contract; do not leave an accepted ADR
describing the opposite privacy model.

### AUD-2026-12-05-29 — the origin check is not canonical

`auth/middleware.rs:124-142` compares `Origin` to `QR_PUBLIC_URL` as raw strings.
`config.rs:247-264` stores the URL after only trimming a trailing slash; a valid
`https://example.com:443` or an uppercase host is accepted. Browsers serialize
`Origin` as `https://example.com` and lowercase the host, so every cookie
mutation (logout, account PATCH, profile create, run submit) returns
`401 auth.invalid` for that configuration. Parse and canonicalize both origins,
or reject the non-canonical form at startup with a clear error. Verification: a
unit test with the default port and an uppercase host.

### AUD-2026-12-05-30 — a mail failure reveals whether an address is known

`auth/routes.rs:94-107` returns `202` for an unknown address under closed
registration before it touches the mailer; a known active address continues to
the mailer and maps a send failure to `503 mail.unavailable` (`:143-158`). The
HTTP contract says a valid format answers `202` whether or not the email is
registered (`docs/architecture/http-api.md:220`). Return `202` for both and
enqueue/retry the send, or send asynchronously and equalize the response.
Verification: a fake failing mailer returns 202 for both; a delayed-mailer
timing test.

### AUD-2026-12-05-31 — a non-owner shared-run submitter sees `cancel`

`crates/quantrule-evidence-service/src/actions.rs:45-57` computes actions from
status alone; `routes/runs.rs:705-710` computes them after masking the owner.
The server correctly refuses a non-owner cancel (`runs/memory.rs:621-623`), so
the control is a guaranteed 409. Compute actions with `owner == caller` and omit
cancel for non-owners, or return a specific `run.owner_only` code. Verification:
an evidence test where beta views alpha's queued shared run; the detail actions
must not include cancel.

## Info detail

### AUD-2026-12-05-32 — the profile list lacks a generation guard

`apps/web/src/lib/profiles.svelte.ts:50-68` applies any `load()` response,
unlike the generation-guarded scoped stores (`runs.svelte.ts:26-42`), and
`profileScope.svelte.ts:37-47` does not reset profiles. A late response from the
previous user can briefly show profile names and counts after a switch or
sign-out. The gateway still refuses cross-user records, so this is metadata
only. Add a generation counter or clear profiles through the scope boundary.
Verification: a deferred fetch resolves after sign-out and the items remain
cleared.

### AUD-2026-12-05-33 — two used variables are absent from the allowlist

`qr_gateway.rs:72` reads `QR_AUTH_PUBLIC_BIND`; `auth/mailer.rs:247` reads
`QR_SMTP_ALLOW_PLAINTEXT`; neither is in `KNOWN_VARIABLES`
(`config/variables.rs:41-104`), so `check_unknown_variables` warns that it is
ignoring them (`:187-199`). Add both to the allowlist or move them into the
parsed auth config. Verification: startup with both variables shows no
"ignoring unknown QR_*" warning.

## Remediation

The Planner grouped the 33 findings into nine work packages. The plan is
[`full-application-audit-remediation.md`](../../execution-plans/2026-12-05/full-application-audit-remediation.md),
`Status: Proposed`. Fix issues and pull requests are created only after the
human approves the plan; the table below is the traceability skeleton.

| Work package | Findings | Issue | PR | Plan verification | Status |
|---|---|---|---|---|---|
| WP1 — cross-service artifact ownership | `-01` | #1468 | #1469 | V01, V02 | Fixed |
| WP2 — auth mode and admission | `-25`, `-27`, `-30` | #1465 | #1466 | V03–V05 | Fixed |
| WP3 — sign-in and session convergence | `-26`, `-09`, `-17` | #1471 | #1472 | V06–V08 | Fixed |
| WP4 — browser security and credential files | `-02`, `-03`, `-05`, `-29` | #1474 | #1475 | V09–V12 | Fixed |
| WP5 — shell CA and logout | `-04`, `-19` | #1477 | #1478 | V13, V14 | Fixed |
| WP6 — notification delivery | `-24`, `-18`, `-28` | #1480 | #1481 | V15–V17 | Fixed |
| WP7 — run erase term manifest | `-23` | #1483 | #1484 | V18 | Fixed |
| WP8 — session parity, contract, client state | `-08`, `-10`, `-11`, `-13`, `-20`, `-21`, `-22`, `-31`, `-32` | #1486 | #1487 | V19–V27 | Fixed |
| WP9 — records, living docs, config variables | `-06`, `-07`, `-12`, `-14`, `-15`, `-16`, `-33` | #1488 | #1489 | V28–V34 | Fixed |

## What was checked and found aligned

| Surface | Evidence | Result |
|---|---|---|
| Baseline and worktrees | `git status`, `git rev-parse`, `git worktree list` | clean; one worktree; `a8c67da4` |
| Full gate | `tools/gate.sh` | `gate passed: full` |
| Tests | 206 `test result:` lines | 3,902 passed, 0 failed, 49 ignored |
| Governance | `qr-governance check --all` | `governance check ok` |
| Contract | `qr-governance contract check` | 92 commands, 118 views, 46 errors |
| Command counts | contract, shell `help`, README, manual, architecture | 92 each |
| Views | contract and `conformance.test.ts` | 118 |
| Registry | `indicators.json`, `validation.json` | 49 indicators, 150 active events, 199 claims |
| Workspace | `Cargo.toml` and README table | 19 crates, 19 rows |
| Services | Dockerfile, Compose, architecture | seven `qr-*` binaries; ten long-running containers |
| Prior audits | 2026-12-03, 2026-12-04 | 31 and 10 findings `Verified` |
| Prior fixes | stage term key, citation lock, release tombstones, latched exit, risk cap, registry formulas | present |

## Limitations

- The audit is a read-only static pass plus the full workspace gate. The browser
  suite, composed tier, HA lab, live SMTP, live Postgres, and Windows host were
  not run. The cross-service deletion finding is proven by code paths; its
  regression test requires a shared object store and both service stores.
- The area passes were separate agent sessions, but the orchestrator re-read
  every included finding; this is not an independent human review. No claim of
  exhaustive coverage is made.
- The security reviews on #1450 were read as a GitHub issue comment; the
  repository record does not carry the dated human acceptance in the audit
  format. External image assets, SBOM/CVE contents, and live release assets were
  not verified.
- The audit does not restate the findings of the 2026-12-03 or 2026-12-04 audits.
  A finding here is a new defect or a new cross-service consequence, not a
  reversal of a prior `Verified` finding.

## Related records

- [Audit Workflow](../../workflows/audit-workflow.md)
- [Audit format](../README.md)
- [Remediation plan](../../execution-plans/2026-12-05/full-application-audit-remediation.md)
- [AI transparency log](../../ai-transparency-log/2026-12-05/full-application-audit.md)
- 2026-12-03: [full-application audit](../2026-12-03/full-application-audit.md)
- 2026-12-04: [docs/code alignment audit](../2026-12-04/docs-code-alignment-audit.md),
  [accounts closure security review](../2026-12-04/accounts-closure-security-review.md),
  [multi-user accounts security review](../2026-12-04/multi-user-accounts-security-review.md)
- Current release: [`v1.9.3`](../../releases/2026-12-05/v1.9.3.md)
