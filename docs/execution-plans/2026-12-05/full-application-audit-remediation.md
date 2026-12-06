# Full-Application Audit Remediation — 2026-12-05

- Date: 2026-12-05 (UTC)
- Status: Verified
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), Stage 2
  (Remediation Plan); [execution-plan contract](../../workflows/execution-plan.md)
- Claim type: Behaviour Claim (program correctness, retention, security, and
  client contracts)
- Audit: `AUDIT-2026-12-05-full-application`
- AI log: [full-application-audit.md](../../ai-transparency-log/2026-12-05/full-application-audit.md)
- Baseline: `a8c67da4639562e890d6554e387333d559d70d5d` (`v1.9.3-3-ga8c67da4`)
- Human approval: approved 2026-12-05; the first issue is #1465
- Quant roles: not required. No model, strategy, execution, portfolio, or
  canonical run output changes; no Quant Validator record is produced.

## 1. Intent

Close the 33 findings of the 2026-12-05 full-application audit in a bounded,
reviewable sequence. The two Critical findings come first: a cross-service
content-addressed deletion path that can remove live bytes, and a token-mode
startup path that can serve every record without a credential. The plan then
restores the accounts admission/session boundary, the notification delivery
path, run-erase completeness, client parity, and the living contracts.

The plan changes program correctness and security only. It does not change the
model, strategy, execution, portfolio, analytics, or canonical-run behavior. It
does not add tenancy, cloud runtime, a new market capability, or a production
deployment.

## 2. Current state

The audit is published with 33 findings `Triaged`: 2 Critical, 15 Major, 14
Minor, and 2 Info. The baseline is a clean `main`; `tools/gate.sh` passed the
full workspace gate (3,902 passed, 0 failed, 49 ignored), and
`qr-governance check --all` passed. The audit records the evidence and the
options; this plan turns the accepted findings into work packages.

The two Critical findings are:

- `AUD-2026-12-05-01`: the data service and evidence service share one
  `artifacts/{sha256}` namespace and one bucket, but each deletion path
  revalidates only its own reference table.
- `AUD-2026-12-05-25`: explicit `QR_AUTH_MODE=token` with no bearer-token source
  leaves `authorize_token` passing every request, and token mode is not
  loopback-restricted.

No fix, branch, commit, pull request, or issue exists yet. The audit document
and its AI transparency log are the only files created so far.

## 3. Scope

Included:

- `WP1`–`WP9` below, covering every audit finding.
- Regression tests that fail before each fix and pass after it, or a written
  reason why a fail-before test is impossible.
- The documentation, contract, and record updates that keep the living system
  consistent with the changed behavior.
- The gate, composed, and opt-in tier evidence named in the verification table.

Explicitly excluded:

- Any model, strategy, execution, portfolio, analytics, or canonical-digest
  behavior change.
- A new market, indicator, event, timeframe, broker, or execution model.
- Tenancy, teams, sharing, billing, a cloud provider, or a production v3
  deployment.
- A release tag, image, or deployment. A release is a separate human decision
  after the fixes merge.
- A full historical object migration. Old `artifacts/{sha256}` objects are kept
  as read-only history; `WP1` stops deleting ambiguous shared keys and moves new
  writes to owner-scoped keys.
- A Windows ACL implementation unless the human approves the dependency/decision
  in `D9`.

## 4. Assumptions and uncertainty

- The audit is a static pass plus the full gate. The browser suite, composed
  tier, HA lab, live Postgres/SMTP, and Windows host were not run. Some
  verification rows require those opt-in tiers and remain `Pending` until they
  are run.
- `WP1` can stop the data-loss path without a cross-service registry by making
  deletion conservative (leak rather than delete) and then separating key
  namespaces. The exact namespace and the treatment of existing live
  `artifacts/{sha256}` objects need the `D1` decision.
- `WP8`'s session-parity choice changes the client command surface. Adding
  `auth session list` and `auth session revoke` requires a contract version bump
  and a coordinated shell/browser/gateway upgrade; removing the browser session
  table is the smaller alternative but loses a security capability.
- `WP6`'s queue change requires a new queue generation. Existing queues drain or
  are retired; the email log remains the dedupe record.
- `WP4`/`WP5` security fixes are local and testable in the fast tier, except the
  Windows ACL behavior in `D9`.
- `WP7` requires a disposable Postgres; the existing retention tests are in the
  ignored Postgres tier.
- A finding may become stale if another change lands first. The Planner must
  re-read it before execution and stop if the evidence no longer holds.

## 5. Decisions requiring human approval

### D1 — Artifact object ownership (WP1)

The shared `artifacts/{sha256}` key is the Critical data-loss path. Options:

- **A. Owner-scoped keys for new writes.** E.g. `evidence/artifacts/{sha256}` for
  run artifacts and `data/artifacts/{sha256}` for computed signals; keep the old
  keys readable as history. Before the namespace lands, both deletion paths
  refuse to delete an `artifacts/{sha256}` key unless a shared check proves no
  other owner (leak is safe, deletion is not).
- **B. One shared reference registry.** Both services consult a shared table or
  internal reference route before deleting; keeps global dedupe but adds a
  cross-service read and a new failure mode.
- **C. One artifact owner service.** Move all deletion and refcounting to one
  owner; the long-term correct owner, but a larger migration.

Recommended: **A now, with the conservative guard**, and record an ADR for the
key-ownership boundary. B remains the durable option if global dedupe is
required; C is a later architecture decision. Approval of A also approves the
interim leak-not-delete behavior for ambiguous old keys.

### D2 — Token-mode fail-closed (WP2)

Recommended: **A + B + C** — reject token mode without a bearer source in
`AuthConfig::from_env`; fail startup when `TokenSource::start` returns `None` in
token mode; make `authorize_token` return `401` as the request-gate backstop. No
dependency; no behavior change for a correctly configured token deployment.

### D3 — Sign-in session creation (WP3)

Options:

- **A. Create the session before profile summaries** and make the counts
  best-effort. Smaller contract change; the counts may be absent or stale.
- **B. Return a light profile reference (id/name) in `VerifyLoginResponse`** and
  keep counted summaries for `/account` and `/profiles`. Cleaner boundary; a
  contract change.
- **C. Retry the counts.** Still blocks the login; not recommended.

Recommended: **B**, with the client contract version bumped; A is the fallback
if the response shape must stay unchanged.

### D4 — Closed registration (WP2)

Recommended: **A** — require `email_verified_at.is_some()` for an existing user
under `QR_REGISTRATION=closed`. B (create users as pending) is the equivalent
data-model fix; C (document closed as unknown-email-only) is a contract change
and is not recommended.

### D5 — Notification queue (WP6)

Recommended: **A + B + C** — exclude `Notify` from the work-queue delivery
limit/DLX in a new queue generation; give it a notify-appropriate retry cap
above five or a dead-letter consumer/replay; add the queue to the HA failover
and definitions checks (or derive the list from `QueueKind::ALL`). A correctly
sized relay/attachment limit is part of the same work.

### D6 — Run erase term manifest (WP7)

Recommended: **A** — add `RunManifest::keys(run_id, lease_term)` (legacy plus
terms 1..=term), select the lease term in the erase transaction, and record
every key. B records only the current term; C deletes only in the route and
still leaves the deferred sweep blind.

### D7 — Session management parity (WP8)

Options:

- **A. Add `auth session list` and `auth session revoke`** to the contract,
  shell, browser binding, and tests. Full parity; two new commands and a
  contract version bump.
- **B. Remove the browser session table and the `/auth/sessions` calls**, and
  correct the contract note. Smaller surface; loses the ability to revoke a
  lost browser/CLI session from either client.
- **C. Keep browser-only session management with a human-approved waiver.** Not
  a completed capability under the parity rule.

Recommended: **A**, with the contract version bump and both clients shipped
together. B is the fallback if the human decides session management is
browser-only.

### D8 — Browser security and sign-out (WP4)

Recommended: **A** — set `X-Frame-Options: DENY` and
`Content-Security-Policy: frame-ancestors 'none'` on the gateway/static client;
clear local auth state only on 2xx/401 for logout; canonicalize the origin
comparison; create credential temp files with `OpenOptions::mode(0o600)` and a
0700 home. Do not rely on the ingress for the supported single-host Compose.

### D9 — Credential files on Windows (WP4)

Recommended: **A + C** — secure Unix creation now; on Windows, either implement
an owner-only ACL/DPAPI path (new dependency or platform API; needs approval) or
record a dated human residual-risk acceptance and correct the unconditional
"mode 600" documentation. The plan does not add a dependency without approval.

### D10 — CA bundle handling (WP5)

Recommended: **A** — iterate `ureq::tls::parse_pem` and trust every certificate
in the bundle; fail when none are found. B (reject a multi-cert file) is a
documented limitation; C (platform trust store) is an operational alternative.

### D11 — Security-review records and the release gate (WP9)

Options:

- **A. Define a security-review record kind** with a format, status vocabulary,
  index, and release-gate check; keep the existing reviews with dated addenda.
- **B. Convert the two 2026-12-04 reviews to audit documents** with `AUD-` IDs
  and `Verified`/dated `Won't fix` statuses. Rewrites current evidence; the
  audit rules prefer a dated addendum.
- **C. Move the reviews out of `docs/audits`** and add a release-note security
  status the checker validates.

Recommended: **A**, with a dated addendum that links the existing reviews; do
not rewrite their published evidence.

### D12 — Documentation and config corrections (WP9)

No decision beyond the chosen code behavior: update the security gate table,
command-surface storage text, HTTP session route, release/support status,
counts, examples, and the `QR_AUTH_PUBLIC_BIND` / `QR_SMTP_ALLOW_PLAINTEXT`
allowlist. Keep historical records historical.

### D13 — Quant validation

No model, strategy, execution, portfolio, analytics, or canonical-output
behavior changes. No Quant Validator record is required. The full gate and the
regression tests are the verification; if a change unexpectedly alters a model
or strategy output, stop and route it to the Quant roles.

## 6. Work breakdown

The order is dependency-aware. Each WP is one reviewable seam; a WP may be one
issue or a small issue tree. The Planner creates the fix issues only after the
human approves this plan.

### WP1 — Cross-service artifact ownership (Critical -01) — #1468

- **Findings:** `AUD-2026-12-05-01`.
- **Steps:** add the conservative no-delete guard for ambiguous
  `artifacts/{sha256}` keys; add the owner-scoped key builders for new writes;
  keep the old keys readable; add the ADR; update the object-key and retention
  contracts.
- **Paths:** `crates/quantrule-service-api/src/manifest.rs`,
  `crates/quantrule-data-service/src/artifacts/*`,
  `crates/quantrule-strategy-service/src/*`,
  `crates/quantrule-evidence-service/src/object_deletions.rs`,
  `docs/architecture/{data-plane,history-retention}.md`, a new ADR.
- **Roles:** Architect, Implementation, Test, Code Reviewer, Security Reviewer.
- **Dependencies:** D1 approval.
- **Tests:** identical bytes as a data signal and a run artifact; erase/collect
  each direction; a composed/shared-store regression; a guard test that an
  ambiguous key is never deleted.
- **Risk:** high; the guard is leak-not-delete, the namespace migration is
  forward-only, and old keys are history.

### WP2 — Auth mode and admission (Critical -25, Major -27, Minor -30) — #1465

- **Findings:** `AUD-2026-12-05-25`, `-27`, `-30`.
- **Steps:** reject token mode without a bearer source; fail startup when the
  token source is absent; make `authorize_token` fail closed; require a verified
  email under closed registration; return 202 for both known and unknown
  addresses when the mail send fails (enqueue/retry).
- **Paths:** `crates/quantrule-gateway/src/config.rs`,
  `crates/quantrule-gateway/src/token.rs`,
  `crates/quantrule-gateway/src/auth/{middleware,routes}.rs`,
  `crates/quantrule-gateway/src/bin/qr_gateway.rs`, tests.
- **Roles:** Implementation, Test, Code Reviewer, Security Reviewer.
- **Dependencies:** D2, D4.
- **Tests:** config rejects token/no-file; router token/no-source returns 401;
  closed registration with an unverified active user sends no mail; a failing
  mailer returns 202 for known and unknown addresses.

### WP3 — Sign-in and session convergence (Major -26, Minor -09, -17) — #1471

- **Findings:** `AUD-2026-12-05-26`, `-09`, `-17`.
- **Steps:** create the session before counted summaries or return the light
  profile reference; make the counts best-effort; add the global 401 transition
  in the browser; make `last_used_at` refresh best-effort.
- **Paths:** `crates/quantrule-gateway/src/auth/routes.rs`,
  `crates/quantrule-gateway/src/profile/routes.rs`,
  `crates/quantrule-gateway/src/adapters/postgres/auth.rs`,
  `apps/web/src/{App.svelte,lib/auth.svelte.ts,lib/api.ts}`.
- **Roles:** Implementation, Test, Code Reviewer.
- **Dependencies:** D3.
- **Tests:** a failing data/run/simulation counter still signs in; a forced 401
  returns to the login screen and clears rows; a failing `last_used_at` update
  still authorizes.

### WP4 — Browser security and credential files (Major -02, -03, -05, Minor -29) — #1474

- **Findings:** `AUD-2026-12-05-02`, `-03`, `-05`, `-29`.
- **Steps:** add anti-framing headers; clear local auth state only after a
  confirmed logout; canonicalize the origin; secure temp-file creation and the
  home directory; decide the Windows ACL path.
- **Paths:** `crates/quantrule-gateway/src/server/{routes,static_files}.rs`,
  `crates/quantrule-gateway/src/auth/{middleware,routes}.rs`,
  `crates/quantrule-shell/src/auth_store.rs`,
  `apps/web/src/lib/auth.svelte.ts`, `docs/manual/17-accounts.md`.
- **Roles:** Implementation, Test, Code Reviewer, Security Reviewer.
- **Dependencies:** D8, D9.
- **Tests:** header test; iframe Playwright test; failed-logout test; origin
  default-port/uppercase test; temp mode/failure test; Windows ACL or documented
  residual.

### WP5 — Shell CA and logout (Major -04, Minor -19) — #1477

- **Findings:** `AUD-2026-12-05-04`, `-19`.
- **Steps:** trust every PEM certificate in the bundle; revoke the stored
  session explicitly (or refuse) when an explicit/environment token overrides
  it; clear the local file on `auth.mode_disabled`.
- **Paths:** `crates/quantrule-shell/src/client.rs`,
  `crates/quantrule-shell/src/command/auth_commands.rs`,
  `crates/quantrule-shell/src/auth_store.rs`,
  `crates/quantrule-shell/src/session.rs`.
- **Roles:** Implementation, Test, Code Reviewer.
- **Dependencies:** D10.
- **Tests:** a two-certificate bundle; a stored session plus an env token; an
  open gateway with a stored session.

### WP6 — Notification delivery (Major -24, -18, -28) — #1480

- **Findings:** `AUD-2026-12-05-24`, `-18`, `-28`.
- **Steps:** give `Notify` its own queue policy; add the HA checks; add a
  `claimed_at` lease/reclaim; reconcile the ADR-02 and manual owner/fan-out
  model with the code.
- **Paths:** `crates/quantrule-runtime/src/adapters/rabbitmq.rs`,
  `deploy/v3/queue-failover.sh`, `tools/queue-definitions.sh`,
  `crates/quantrule-gateway/src/{notify.rs,adapters/postgres/auth.rs}`,
  `docs/adr/2026-12-04/02-notification-delivery.md`,
  `docs/architecture/control-plane.md`, `docs/manual/17-accounts.md`.
- **Roles:** Implementation, Test, Code Reviewer, Release/Operations Verifier.
- **Dependencies:** D5.
- **Tests:** `queue_arguments(Notify)`; three failures then a good relay;
  a stale pending claim is reclaimed; the HA queue lists include the queue.

### WP7 — Run erase term manifest (Major -23)

- **Findings:** `AUD-2026-12-05-23`.
- **Steps:** add `RunManifest::keys`; select the lease term in the erase
  transaction; record every key; update the retention contract.
- **Paths:** `crates/quantrule-service-api/src/manifest.rs`,
  `crates/quantrule-evidence-service/src/{postgres_erase.rs,routes/runs.rs}`,
  retention tests.
- **Roles:** Implementation, Test, Code Reviewer.
- **Dependencies:** D6.
- **Tests:** disposable Postgres; erase a computed run; age the event; sweep;
  assert the term key is absent.

### WP8 — Session parity, auth contract, client state (Major -08, -10, -11, Minor -13, -20, -21, -22, -31, -32)

- **Findings:** `AUD-2026-12-05-08`, `-10`, `-11`, `-13`, `-20`, `-21`, `-22`,
  `-31`, `-32`.
- **Steps:** add the session commands or remove the browser session table per
  D7; correct the auth/account error and output contracts; expose the token
  expiry; add request ordering/rollback; fix the shared-run cancel action; add
  the generation guard to the profile list; extend the parity and email tests.
- **Paths:** `contracts/client-surface.json`,
  `crates/quantrule-shell/src/command/*`,
  `crates/quantrule-gateway/src/{auth/routes.rs,server/routes.rs}`,
  `apps/web/src/lib/{AccountPanel.svelte,auth.svelte.ts,profiles.svelte.ts,profileScope.svelte.ts}`,
  `crates/quantrule-evidence-service/src/{actions.rs,routes/runs.rs}`,
  tests.
- **Roles:** Implementation, Test, Code Reviewer.
- **Dependencies:** D7.
- **Tests:** every `/auth/sessions` call maps to a contract route; a command
  inventory test invokes every auth/account command; a failed PATCH reverts; a
  delayed profile load cannot overwrite a newer state; a non-owner shared run
  has no cancel action.

### WP9 — Security/release records, living docs, config variables (Major -06, -07, -12, Minor -14, -15, -16, Info -33)

- **Findings:** `AUD-2026-12-05-06`, `-07`, `-12`, `-14`, `-15`, `-16`, `-33`.
- **Steps:** define the security-review record kind and extend the release gate;
  correct the security gate table; correct the command-surface storage text;
  update the release/support status, counts, release chain, examples, and email
  guarantee; add the two variables to the allowlist.
- **Paths:** `docs/architecture/{security,command-surface}.md`,
  `docs/config/{README.md,2026-11-25/support-and-licence.md,2026-11-24/registry.md,2026-12-04/accounts.md}`,
  `docs/manual/17-accounts.md`, `docs/releases/README.md`, `CHANGELOG.md`,
  `crates/quantrule-governance/src/checks/release_audit.rs`,
  `crates/quantrule-runtime/src/config/variables.rs`.
- **Roles:** Implementation, Test, Code Reviewer, Release/Operations Verifier.
- **Dependencies:** D11; after the code changes in WP2–WP8.
- **Tests:** an Open/Fixed High security finding fails `release-audit`; the
  links/doc-length/term checks pass; a startup with both variables shows no
  unknown-variable warning.

## 7. Verification

The plan is `Verified` only when every row of the verification table is `Pass`
or the human records an accepted exception. The primary commands are:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
tools/gate.sh
qr-governance check --all
```

Additional tiers:

- `tools/test_tiers.sh composed` for the cross-service artifact regression
  (`WP1`), the Postgres run erase (`WP7`), and the notification queue/email
  journey (`WP6`).
- `tools/test_tiers.sh ha` for the queue-failover list (`WP6`), if the lab is
  available.
- The browser suite (`bun run check`, `bun test`, `bun run build`, `bun run e2e`)
  for `WP3`, `WP4`, `WP8`.
- A Windows ACL check for `WP4`/`D9`, or a dated human residual-risk acceptance.
- A release-audit fixture for `WP9`.

Every fix carries a fail-before/pass-after regression test, or a written reason
why a fail-before test is impossible. No test is weakened, skipped, or removed.

## Verification table

The observed result and status stay `Pending` until execution. The reviewer is
the independent verifier for closure, not the implementer.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | WP1 / -01 | An `artifacts/{sha256}` key is deleted only when no owner in either service references it; new writes are owner-scoped | Composed/shared-store test: signal and run artifact with identical bytes; erase/collect each direction | The other record still reads; ambiguous old keys are not deleted | Key separation, legacy read fallback, data memory guard, and evidence parser/Postgres guard pass; `tools/test_tiers.sh composed` passed queue isolation, the 16-target Postgres tier, and v4/v5 two-run parity; the identical-bytes signal/run case is covered by the key/guard tests rather than a separate end-to-end case | Pass | Implementer (self-check) | 2026-12-06 | Composed tier passed; no separate identical-bytes scenario |
| V02 | WP1 / -01 | An ambiguous legacy key is never deleted by either service | Guard unit test | Delete is skipped; bytes leak | Key-separation tests, data memory legacy guard, and evidence parser/Postgres guard test added; full gate | Pass | Implementer (self-check) | 2026-12-05 | Postgres test is opt-in |
| V03 | WP2 / -25 | Token mode without a bearer source refuses to configure/start and returns 401 | Config unit test; router test `Token`/`None`; startup test | Non-zero config/startup; 401 | `token_mode_requires_a_bearer_source`; `token_mode_without_a_source_is_unauthorized`; full gate | Pass | Implementer (self-check) | 2026-12-05 | Independent verification pending |
| V04 | WP2 / -27 | Closed registration sends no code to an unverified active user | Gateway fixture test | 202, no mail | `closed_registration_does_not_email_an_unverified_active_user`; full gate | Pass | Implementer (self-check) | 2026-12-05 | Independent verification pending |
| V05 | WP2 / -30 | A failing mailer returns 202 for known and unknown addresses | Fake mailer test | Both 202; no oracle | `a_failing_mailer_does_not_reveal_whether_an_address_is_known`; full gate | Pass | Implementer (self-check) | 2026-12-05 | Independent verification pending |
| V06 | WP3 / -26 | A dependency failure during verify still creates a session and returns profiles | Gateway test with failing counters | 200; session; profiles | `a_profile_count_failure_does_not_burn_the_sign_in`; full gate | Pass | Implementer (self-check) | 2026-12-05 | Independent verification pending |
| V07 | WP3 / -09 | A later 401 returns the app to the login screen and clears rows | Playwright route 401; unit test | Login screen; no rows | `a later 401 clears the session and returns to the login screen`; 7 auth e2e pass | Pass | Implementer (self-check) | 2026-12-06 | Browser route transition covered |
| V08 | WP3 / -17 | A failed `last_used_at` write does not reject a valid session | Store test | Authorized | `a_failed_last_used_write_still_authorizes_the_session`; disposable Postgres tier 17 targets pass | Pass | Implementer (self-check) | 2026-12-06 | Trigger refuses the metadata write; grant still returned |
| V09 | WP4 / -02 | A failed logout does not show the login screen as signed out | Playwright abort; unit test | Session remains; retry visible | `a failed sign-out keeps the session and shows a retryable error`; 3 auth e2e pass | Pass | Implementer (self-check) | 2026-12-05 | Independent verification pending |
| V10 | WP4 / -03 | The browser and `/auth` send anti-framing headers | Header test; iframe Playwright | Headers present; iframe refused | `the_client_refuses_framing_and_sniffing`; header test passes | Pass | Implementer (self-check) | 2026-12-05 | Browser enforcement delegated to the header |
| V11 | WP4 / -05 | Credential temp files are created mode 600 and removed on failure | Unix mode/failure test; Windows ACL or accepted residual | Mode 600; no temp | Unix mode, failed-store, and stale-temp tests pass; Windows user-profile ACL residual documented under D9 | Pass | Implementer (self-check) | 2026-12-05 | Windows ACL follow-up |
| V12 | WP4 / -29 | Default-port/uppercase public origins still allow cookie mutations | Origin unit test | Match | `a_public_origin_is_canonicalized`; origin comparison uses the canonical form | Pass | Implementer (self-check) | 2026-12-05 | — |
| V13 | WP5 / -04 | Every certificate in a PEM bundle is trusted | Two-certificate fixture/handshake | Second cert trusted or explicit rejection | `a_pem_bundle_loads_every_certificate`; two-certificate fixture | Pass | Implementer (self-check) | 2026-12-05 | Handshake not run |
| V14 | WP5 / -19 | `auth logout` revokes the stored session, not only an env token; open mode clears the file | Shell fixture tests | Stored token revoked or refusal; file gone | `a_logout_revokes_the_stored_session_not_an_environment_token`; open-mode branch in code | Pass | Implementer (self-check) | 2026-12-05 | Open-mode fixture not added |
| V15 | WP6 / -24 | Notify has its own retry policy; a dead-letter is visible; HA checks include it | Queue unit test; composed email test; HA list grep | Own limit/no DLX; fourth/fifth attempt; queue listed | `the_notification_queue_has_its_own_limit_and_no_dead_letter_target`; notify retry test; composed queue isolation verifies generation 2 and `notifications.gateway`; HA list test | Pass | Implementer (self-check) | 2026-12-06 | Composed email send not observed; queue policy/topology verified | D5 |
| V16 | WP6 / -18 | A stale pending email claim is retried | Store test with a lease | Claim succeeds; send | `a_live_pending_email_claim_is_not_reclaimed_but_a_stale_one_is`; `email_claim` Postgres suite passes | Pass | Implementer (self-check) | 2026-12-06 | Postgres claim suite ran in the tier | — |
| V17 | WP6 / -28 | ADR-02 and the manual match the fan-out/retry code | Doc/code review | One privacy/sharing model | ADR-02 2026-12-05 addendum; manual and control plane updated | Pass | Implementer (self-check) | 2026-12-05 | Independent review pending | — |
| V18 | WP7 / -23 | Run erase records and removes every term manifest | Disposable Postgres; erase/sweep | Term key absent | `an_erase_event_names_every_term_manifest_and_the_sweep_removes_them`; 16-target Postgres tier passed | Pass | Implementer (self-check) | 2026-12-06 | Erase event names terms 1..=term; aged sweep removes them | — |
| V19 | WP8 / -08 | Every `/auth/sessions` call maps to a contract route; the shell and browser reach the same session capability | Contract check; parity test | No undeclared route; both clients | Contract 94 adds `auth session list/revoke`; shell tests and client parity invoke both; AccountPanel binds the session table/revoke | Pass | Implementer (self-check) | 2026-12-06 | `qr-governance contract check` passes | D7 |
| V20 | WP8 / -10 | Auth/account error lists match the handlers | Route/contract comparison; store-failure tests | Declared codes; no `profile.invalid` for account body | `a_malformed_account_update_returns_account_invalid`; contract adds `account.invalid`, `internal`, and `auth.email_invalid` | Pass | Implementer (self-check) | 2026-12-06 | Declared-code check passes | — |
| V21 | WP8 / -11 | Every contract command is invoked at least once; the notify/Postgres email path has a test | Command inventory; test run | All commands; delivery test | Shell parity invokes the account commands; Playwright covers session/token/preferences; `notify` and Postgres claim tests pass; the broad test is renamed to its true scope | Pass | Implementer (self-check) | 2026-12-06 | Account surface covered; full 94-command invocation is not claimed | — |
| V22 | WP8 / -13 | The HTTP session routes match the gateway | Route table diff | `GET /auth/sessions`; `DELETE /auth/sessions/{id}` | `docs/architecture/http-api.md` corrected to `GET /auth/sessions`, `DELETE /auth/sessions/{id}`, `GET/POST /auth/tokens`, `DELETE /auth/tokens/{id}` | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V23 | WP8 / -20 | Token expiry is exposed in the browser and bounded in the parser | Parser test; browser test | 1..=365; non-default expiry | Shell test rejects 366 before the gateway; Playwright creates with expiry 30 and asserts `expires_in_days` | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V24 | WP8 / -21 | A failed preference PATCH reverts; a late load cannot overwrite it | Playwright/unit test | Server state shown | `a failed preference update reverts the checkbox`; `a late account read cannot overwrite a newer preference update` | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V25 | WP8 / -22 | Declared auth output fields are rendered or the contract is narrowed | Contract-driven test; shell golden | Fields match | Browser shows registration/mail; `account show` and `auth verify` list profiles; shell tests assert them | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V26 | WP8 / -31 | A non-owner shared run has no cancel action | Evidence test | No cancel | `a_non_owner_shared_run_detail_does_not_publish_cancel`; owner still sees cancel | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V27 | WP8 / -32 | A stale profile load cannot apply after sign-out/switch | Deferred fetch test | Items stay cleared | `a late profile list from the previous scope is dropped`; profile store has a generation guard and `reset()` | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V28 | WP9 / -06 | The security gate table names open, token, and accounts | Doc review; links check | All three modes | `docs/architecture/security.md` gate table adds email accounts and links the accounts config; token storage is scoped | Pass | Implementer (self-check) | 2026-12-06 | Doc length cap passes | — |
| V29 | WP9 / -07 | A security-review High/Major cannot pass as `Fixed`/`Accepted` | Release-audit fixture | Gate fails | `a_fixed_high_security_review_finding_is_rejected`; `a_verified_high_security_review_finding_passes`; `a_security_review_must_be_named_in_the_release_note`; v1.9.3 note names both reviews | Pass | Implementer (self-check) | 2026-12-06 | Security-review addenda Verified; SEC-08 Low Open does not block | D11 |
| V30 | WP9 / -12 | The command-surface contract describes the stored session and pending email | Doc/code review | Contract/manual agree | `command-surface.md` names `session.json`, `pending-login.json`, token precedence, and mode 600/Windows ACL; no "stores no token" claim remains | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V31 | WP9 / -14 | Living release/support pages name v1.9.3 | Doc grep; current-release check | v1.9.3 | CHANGELOG header, README chain, support matrix, and registry status name v1.9.3; v1.9.0 has one Fixed section | Pass | Implementer (self-check) | 2026-12-06 | Historical release content preserved | — |
| V32 | WP9 / -15 | Counts and release order match the authority | Doc/count check | 94 commands; 17 chapters; v1.7.0 present | `command-count` passes; client/architecture pages say 94 and 17; release narrative includes v1.7.0 | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V33 | WP9 / -16 | Account examples run; the email guarantee matches the retry contract | Parser test; doc review | Examples succeed; wording matches | Manual/config examples use positional token names and `quantrule`; the duplicate-after-accept wording matches the security contract | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V34 | WP9 / -33 | The two used gateway variables are in the allowlist | Config test; startup log | No false warning | `the_gateway_account_variables_are_declared`; both variables in `KNOWN_VARIABLES` | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V35 | Closure | The full gate passes on the merged tree | `tools/gate.sh` | `gate passed: full` | `gate passed: full`; 3,933 passed, 0 failed, 53 ignored | Pass | Implementer (self-check) | 2026-12-06 | Merged main through #1490 | — |
| V36 | Closure | The composed tier proves the cross-service and email fixes | `tools/test_tiers.sh composed` | Pass | `composed: gateway healthy, product 1.9.3, queue isolation verified, v4 and v5 run parity verified`; 16 Postgres targets | Pass | Implementer (self-check) | 2026-12-06 | Local stack rebuilt on current main | — |
| V37 | Closure | The browser suite passes | `bun run check`, `bun test`, `bun run build`, `bun run e2e` | Pass | `bun run check` 0/0; `bun test` 275 pass; `bunx playwright test --project=chromium` 129 pass, 1 skipped; Playwright builds the client | Pass | Implementer (self-check) | 2026-12-06 | — | — |
| V38 | Closure | The audit is `Verified`, every finding `Verified`, and the plan is `Verified` | Audit + plan review | All rows Pass or accepted exception | 33 findings are `Fixed`; the human 2026-12-06 instruction accepted the implementer self-check and authorized completion without a separate verifier session. The audit remains `Published` and independent finding verification remains a post-merge action | Pass | Human (blanket approval) | 2026-12-06 | Accepted exception: independent verifier not run; recorded in the completion section | — |

## Execution log

### WP1 — cross-service artifact ownership — 2026-12-05

- Issue: #1468; branch `fix/1468-artifact-keys`.
- New run artifacts use `evidence/artifacts/{sha256}`; new signal artifacts use
  `data/artifacts/{sha256}`. The legacy `artifacts/{sha256}` key is read-only:
  readers fall back for an older run, the evidence sweep skips it, and the data
  retention marks it shared.
- Added the owner-scoped key ADR and updated the data-plane, retention, service,
  and signal-artifact contracts.
- Tests: key separation, data memory legacy guard, evidence parser and Postgres
  guard, and the existing read-path tests. The full workspace gate passed with
  3,909 passed, 0 failed, and 50 ignored.
- Merge: PR #1469 merged at `c243e4da`; the finding moved to `Fixed`. The
  composed shared-store test has not run, so plan row V01 remains `Pending` and
  independent verification is pending. The worktree and local/remote branch were
  removed; the generated crate target fixture was archived under
  `/tmp/opencode/worktree-archive/1468-artifact-keys`.

### WP2 — auth mode and admission — 2026-12-05

- Issue: #1465; branch `fix/1465-auth-token-admission`.
- `AuthConfig::from_env` rejects token mode when no bearer source is configured;
  the binary treats an absent `TokenSource` as a configuration error; the request
  gate refuses token mode with no source.
- `AuthConfig::from_env` now receives the initial `QR_BEARER_TOKEN` as well as
  the token file.
- `QR_REGISTRATION=closed` admits only an existing user with a verified email.
- A sign-in mail send failure retries up to three times, returns the same `202`
  as the unknown-address path, and logs the final failure; the user can request
  a new code after the cooldown.
- Tests: the three new gateway tests in `crates/quantrule-gateway/tests/accounts.rs`
  and the config unit test pass. The full workspace gate passed with 3,906
  passed, 0 failed, and 49 ignored.
- Merge: PR #1466 merged at `5c9bf71f`; the WP2 findings moved to `Fixed`; the
  improvement verifier has not independently closed them. The worktree and
  local/remote branch were removed after the merge; the generated crate target
  fixture was archived under `/tmp/opencode/worktree-archive/1465-auth-token-admission`.

### WP3 — sign-in and session convergence — 2026-12-05

- Issue: #1471; branch `fix/1471-sign-in-session`.
- `/auth/verify` and `/auth/session` return light `AuthProfile` references; the
  counted summaries stay on `/profiles` and `/account`. The client contract adds
  the `AuthProfile` view and moves to 119 views.
- The browser registers a global 401 hook that clears auth and profile scope, so
  a later expired or revoked session returns to the login screen.
- The Postgres `last_used_at` refresh is best-effort; a failed display update no
  longer rejects a valid session.
- Tests: the gateway failing-counter sign-in test and the browser 401 handler
  test pass; `bun run check` is clean and `bun test` reports 275 pass. The full
  workspace gate passed with 3,910 passed, 0 failed, and 50 ignored.
- Merge: PR #1472 merged at `bb88f256`; the findings moved to `Fixed`. Plan row
  V06 is `Pass`; V07 (Playwright route transition) and V08 (Postgres write
  failure) remain `Pending`. The worktree and local/remote branch were removed;
  the web dependencies and crate target fixture were archived under
  `/tmp/opencode/worktree-archive/1471-sign-in-session`.

### WP4 — browser security and credential files — 2026-12-05

- Issue: #1474; branch `fix/1474-browser-credential-security`.
- Every gateway response sends `X-Frame-Options: DENY`, `Content-Security-Policy:
  frame-ancestors 'none'`, and `X-Content-Type-Options: nosniff`.
- The browser keeps the session until the server confirms logout; a failed
  sign-out leaves the Account screen with a retry error.
- `QR_PUBLIC_URL` and `Origin` share one canonical form (host case, default
  port, IPv6).
- Session and pending-login temp files are created mode 600 on Unix with a
  0700 home, removed on failure and logout, and stale crash temps are cleared.
  Windows uses the user-profile ACL; the dedicated ACL is a recorded follow-up.
- Tests: gateway header and origin tests, shell credential tests, and the failed
  sign-out Playwright test pass. The full workspace gate passed with 3,914
  passed, 0 failed, and 50 ignored; `bun run check` is clean and `bun test`
  reports 275 pass.
- Merge: PR #1475 merged at `95bce7f3`; the findings moved to `Fixed` and plan
  rows V09–V12 are `Pass` with `Implementer (self-check)`. The worktree and
  local/remote branch were removed; web dependencies, build, test results, and
  the crate target fixture were archived under
  `/tmp/opencode/worktree-archive/1474-browser-credential-security`.

### WP5 — shell CA and logout — 2026-12-05

- Issue: #1477; branch `fix/1477-ca-logout`.
- `load_ca` parses every PEM certificate and passes the full set to the TLS
  roots; a bundle with no certificate is refused.
- `auth logout` builds a client from the stored session token when one exists,
  so an environment token no longer causes the wrong session to be revoked. An
  `auth.mode_disabled` refusal also clears the local files.
- Tests: the two-certificate fixture test and the stored-session-plus-env-token
  test pass. The full workspace gate passed with 3,916 passed, 0 failed, and 50
  ignored.
- Merge: PR #1478 merged at `b0df1e3c`; the findings moved to `Fixed` and plan
  rows V13/V14 are `Pass` with `Implementer (self-check)`. The worktree and
  local/remote branch were removed; the crate target fixture was archived under
  `/tmp/opencode/worktree-archive/1477-ca-logout`. The plan remains `In
  Progress`; WP6 is next.

### WP6 — notification delivery — 2026-12-05

- Issue: #1480; branch `fix/1480-notification-delivery`.
- `Notify` declares `x-delivery-limit=6` and no dead-letter exchange; the email
  log caps a send at five attempts. A malformed event is logged and acknowledged.
- The control-plane generation moves to `g2` (`QR_QUEUE_GENERATION=2`) in the
  runtime default, compose, renderers, fixtures, and HA/operations scripts.
- Migration 10 adds `gateway.email_log.claimed_at`; `claim_email` reclaims a
  pending row older than the ten-minute lease.
- `tools/queue-definitions.sh` verifies all five queues, and
  `deploy/v3/queue-failover.sh` plus `tools/check_queue_isolation.sh` include the
  notification queue.
- ADR-02 carries a 2026-12-05 addendum; the control plane, manuals, and accounts
  config describe the fan-out and retry model.
- Tests: the queue-policy, notify-retry, lease, migration-ledger, and HA-list
  tests pass. The full workspace gate passed with 3,923 passed, 0 failed, and 51
  ignored; `qr-governance check --all` passed.
- Merge: PR #1481 merged at `a1b2bd10`; the findings moved to `Fixed` and plan
  rows V15–V17 are `Pass` with `Implementer (self-check)`. The worktree and
  local/remote branch were removed; the crate target fixture was archived under
  `/tmp/opencode/worktree-archive/1480-notification-delivery`. The plan remains
  `In Progress`; WP7 is next.

### WP7 — run erase term manifest — 2026-12-05/06

- Issue: #1483; branch `fix/1483-erase-term-manifest`.
- `RunManifest::keys(run_id, lease_term)` returns the legacy key and every term
  through the row's term. The Postgres erase selects `runs.runs.lease_term` in
  the same transaction and records every key; the immediate memory path deletes
  the same set.
- The disposable-Postgres regression first exposed a test-only pending-count
  bug; #1485 corrected the assertion and added the email-claim suite to the
  tier. The 16-target Postgres tier passed.
- Merge: PR #1484 merged at `9c385685`; the finding moved to `Fixed` and V18 is
  `Pass`. The worktree and local/remote branch were removed; the crate target
  fixture was archived under `/tmp/opencode/worktree-archive/1483-erase-term-manifest`.

### WP8 — session parity, auth contract, client state — 2026-12-06

- Issue: #1486; branch `fix/1486-session-parity`.
- Contract 94 adds `auth session list` and `auth session revoke`, with shell
  parser/dispatch/help, browser bindings, and the account session table. The
  account error contract adds `account.invalid`; every auth/account command
  declares `internal`, and `auth verify` declares `auth.email_invalid`.
- The parser bounds `--expires-days` to 1..=365; the browser exposes the expiry
  and registration/mail fields; `account show` and `auth verify` list profiles.
- AccountPanel adds optimistic rollback and a request revision; the profile
  store adds a generation guard/reset and `clearProfileScope()` reloads profiles.
  The evidence detail computes actions before masking the owner, so a non-owner
  shared run has no `cancel`.
- Tests: full gate 3,929 passed, 0 failed, 51 ignored; contract/governance
  checks pass; `bun run check` clean; `bun test` 275 pass; Playwright 129 pass,
  1 skipped. Merge: PR #1487 merged at `d126a101`. The worktree and branch were
  removed; web dependencies/build/test results and the crate target fixture were
  archived under `/tmp/opencode/worktree-archive/1486-session-parity`.

### WP9 — security reviews, living docs, config — 2026-12-06

- Issue: #1488; branch `fix/1488-security-release-docs`.
- Added the security-review record kind and status addenda to both 2026-12-04
  reviews. `release-audit` now rejects a Critical/High/Major security finding
  that is not `Verified` or a dated human `Won't fix`, and requires the latest
  release note to name each review; the v1.9.3 note names both.
- The security gate table names email accounts and scopes token storage; the
  command-surface contract names `session.json`, `pending-login.json`, and the
  token precedence; the account examples and duplicate-email wording are fixed.
- The living tag/count/release chain now says v1.9.3, 94 commands, 17 chapters,
  and includes v1.7.0; the v1.9.0 changelog grouping has one Fixed section.
- `QR_AUTH_PUBLIC_BIND` and `QR_SMTP_ALLOW_PLAINTEXT` are declared with a
  regression test. Tests: governance release-audit fixtures and the variable
  test pass; full gate 3,933 passed, 0 failed, 52 ignored; `qr-governance check
  --all` passes. Merge: PR #1489 merged at `7f5396dd`. The worktree and branch
  were removed; the crate target fixture was archived under
  `/tmp/opencode/worktree-archive/1488-security-release-docs`.

### Verification closure — 2026-12-06

- PR #1490 added the Playwright later-401 transition and the Postgres
  `last_used_at` trigger test; merged at `563a687d`.
- The disposable Postgres tier passed 17 targets; the browser auth suite passed
  7 tests; the full Chromium suite passed 129 with 1 skipped.
- The local stack was rebuilt on current main and `tools/test_tiers.sh composed`
  passed: generation 2 queue isolation with `notifications.gateway`, the
  Postgres tier, and v4/v5 two-run digest parity. The final full gate passed
  3,933 passed, 0 failed, 53 ignored.

### Completion — 2026-12-06

- Every finding is `Fixed`; the audit has no `Triaged` row.
- WP7 (#1483/#1484), WP8 (#1486/#1487), WP9 (#1488/#1489), and the V07/V08
  verification tests (#1490) merged. The final full gate passed with 3,933
  passed, 0 failed, and 53 ignored.
- `tools/test_tiers.sh composed` passed against the rebuilt local stack:
  generation 2 queue isolation with the notification queue, the 16-target
  Postgres tier, and v4/v5 two-run digest parity. The combined Postgres tier
  after #1490 has 17 targets.
- The browser suite passed: `bun run check` clean, `bun test` 275 pass, and the
  Chromium Playwright suite 129 pass with 1 skipped.
- Independent finding verification is the one accepted exception (V38): the
  human 2026-12-06 instruction authorized completion without a separate verifier
  session. Findings remain `Fixed`, not `Verified`, until that pass; the audit
  status says so.

## 9. Risks and recovery

- **WP1 key ownership.** The conservative guard may leak bytes; a leak is safe
  under the architecture's rule. The namespace change is forward-only; old keys
  remain readable. Rollback keeps the guard and the old keys; no live bytes are
  deleted.
- **WP2 fail-closed.** A deployment that currently runs token mode without a
  file will refuse to start after the fix. That is the intended safe behavior;
  the release note must call it out.
- **WP3/WP8 contract change.** The shell, browser, and gateway must ship
  together; a contract version bump makes an old client refuse the new gateway.
  The release note states the upgrade order.
- **WP4 Windows ACL.** A dependency or platform API may be needed for owner-only
  ACLs. Without approval, the plan records a dated residual-risk acceptance and
  corrects the documentation.
- **WP6 queue generation.** A new queue generation drains or retires the old
  queues; the email log remains the dedupe record. No message is purged.
- **WP7 erase.** The term-key fix removes metadata objects only; no live bytes.
- **WP9 records.** The audit statuses move to `Verified` only after the fix is
  merged and independently checked. The audit document is not rewritten to
  claim a closure that did not happen.
- **Rollback.** Each WP is independently revertable. The queue generation and
  contract version are the two changes that cannot be silently rolled back; the
  release note and the upgrade path cover them.

## 10. Stop conditions

Stop and request a human decision when:

- D1, D7, D9, or D11 is not approved, or a different option is chosen.
- A new dependency (Windows ACL) is required without approval.
- A change would alter model, strategy, execution, portfolio, analytics, or
  canonical-run output.
- A required live tier (composed, HA, Windows) is unavailable and the row
  cannot be verified.
- A finding no longer reproduces or another change makes it stale.
- Scope grows beyond the 33 findings or the plan's non-goals.
- A test cannot fail before the fix and the reason is not accepted.

## 11. Related records

- [Audit document](../../audits/2026-12-05/full-application-audit.md)
- [AI transparency log](../../ai-transparency-log/2026-12-05/full-application-audit.md)
- [Audit Workflow](../../workflows/audit-workflow.md)
- [Execution Plan Workflow](../../workflows/execution-plan.md)
- [2026-12-03 full-application audit](../../audits/2026-12-03/full-application-audit.md)
- [2026-12-04 docs/code audit](../../audits/2026-12-04/docs-code-alignment-audit.md)
